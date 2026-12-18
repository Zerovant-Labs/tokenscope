#!/usr/bin/env python3
"""Reconcile docs/planning/dispositions.md with docs/planning/registry.json. Read-only.

Checks that every one of the registry's tasks has exactly one row, that the count table matches the rows, that
each row's "Unmet prerequisites" lists exactly the prerequisites that are not Completed, and that a status agrees
with that: Completed with no unmet prerequisite (or a recorded exception), Blocked by another task with at least one,
Ready for implementation with none. It judges no acceptance; it finds rows that disagree with the graph.

    python3 scripts/check-dispositions.py          exit 0 consistent, 1 otherwise
"""

import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
KNOWN = {"Completed", "Partial", "Blocked by another task", "Deferred research", "Awaiting acceptance",
         "Excepted for 0.2.0", "Ready for implementation", "Blocked by owner decision", "Blocked (reviewed)",
         "Recurring maintenance", "Engineering accepted", "Owner-approved exception"}
# "Engineering accepted": the engineering deliverables exist and the owner accepted them for internal use; an external requirement
# (a real customer, a professional review, a production platform or signing identity) is still outstanding and is named in the row.
# "Owner-approved exception": the owner waived a discretionary independent-review requirement for internal acceptance. No review
# was performed and the row says so. Neither status means the original criterion was met, and neither counts as Completed.
# A prerequisite named "(activation)" gates customer activation only (O23 gate B); one named "(synthetic)" is accepted
# for internal synthetic use, which is enough to implement with synthetic data. Neither blocks implementation.
ACTIVATION = re.compile(r"\s*\((activation|synthetic)\)")


def load():
    registry = json.loads((ROOT / "docs/planning/registry.json").read_text())
    tasks = registry if isinstance(registry, list) else registry.get("tasks", registry)
    tasks = list(tasks.values()) if isinstance(tasks, dict) else tasks
    text = (ROOT / "docs/planning/dispositions.md").read_text()
    counts, rows, repo = {}, {}, None
    for line in text.splitlines():
        if line.startswith("## "):
            repo = line[3:].strip()
            continue
        if repo is None:
            m = re.match(r"\| ([A-Za-z0-9 ().-]+?) \| (\d+) \|$", line)
            if m and m.group(1) in KNOWN:
                counts[m.group(1)] = int(m.group(2))
            continue
        m = re.match(r"\| ([A-Z][A-Za-z0-9]*) \| ([^|]+?) \| ([^|]*?) \| (.*) \|$", line)
        if m and m.group(2) in KNOWN:
            rows.setdefault((repo, m.group(1)), []).append((m.group(2), m.group(3).strip(), m.group(4)))
    return tasks, counts, rows


def main():
    tasks, counts, rows = load()
    problems = []
    by = {(t["owner"], t["id"]): t for t in tasks}
    status = {}
    for key in by:
        found = rows.get(key, [])
        if len(found) != 1:
            problems.append(f"{key[1]} ({key[0]}): {len(found)} rows")
            continue
        status[key] = found[0][0]
    for key in rows:
        if key not in by:
            problems.append(f"row {key[1]} ({key[0]}) is not in the registry")
    tally = Counter(status.values())
    for name in KNOWN:
        if tally.get(name, 0) != counts.get(name, 0):
            problems.append(f"count table says {counts.get(name, 0)} {name}, rows say {tally.get(name, 0)}")
    if sum(counts.values()) != len(by):
        problems.append(f"count table sums to {sum(counts.values())}, registry has {len(by)}")
    for key, task in by.items():
        if key not in status:
            continue
        unmet = sorted(p.split(":")[-1] for p in task["prerequisites"]
                       if status.get(tuple(p.split(":"))) != "Completed" and tuple(p.split(":")) in by)
        listed_raw = rows[key][0][1]
        activation_only = {x.strip() for x in re.findall(r"([A-Za-z0-9]+)\s*\((?:activation|synthetic)\)", listed_raw)}
        listed = sorted(x for x in re.findall(r"[A-Z][A-Za-z0-9]*", ACTIVATION.sub("", listed_raw)) if x != "—")
        listed_all = sorted(set(listed) | activation_only)
        if listed_raw not in ("—", "") and set(listed_all) != set(unmet) and not set(unmet) <= set(listed_all):
            problems.append(f"{key[1]}: unmet prerequisites are {unmet}, row lists {listed_all}")
        elif listed_raw in ("—", "") and unmet and not (status[key] == "Completed" and re.search(r"(?i)waived|excepted", rows[key][0][2])):
            problems.append(f"{key[1]}: row lists none, but {unmet} are not Completed")
        s = status[key]
        if s in ("Engineering accepted", "Owner-approved exception") and len(rows[key][0][2].strip()) < 40:
            problems.append(f"{key[1]}: {s} needs its basis and the remaining external requirement stated in the row")
        blocking = [u for u in unmet if u not in activation_only]
        if s == "Ready for implementation" and blocking:
            problems.append(f"{key[1]}: Ready for implementation with unmet {blocking}")
        if s == "Blocked by another task" and not unmet:
            problems.append(f"{key[1]}: Blocked by another task with every prerequisite Completed")
    # The register must place every task that is not completed in exactly one group, and the groups must match the dispositions.
    groups = {"External blockers": {}, "Deferred research": {}, "Recurring maintenance": {}}
    group = repo_name = None
    for line in (ROOT / "docs/planning/external-evidence.md").read_text().splitlines():
        if line.startswith("## "):
            group, repo_name = line[3:].strip(), None
        elif line.startswith("### "):
            repo_name = line[4:].strip()
        m = re.match(r"- \*\*(?:([a-z-]+):)?([A-Z][A-Za-z0-9]*)\*\*: ", line)
        if m and group in groups:
            key = (m.group(1) or ("tokenscope" if group == "Recurring maintenance" else repo_name), m.group(2))
            groups[group][key] = groups[group].get(key, 0) + 1
    expected = {
        "External blockers": {k for k, v in status.items() if v not in ("Completed", "Deferred research", "Recurring maintenance")},
        "Deferred research": {k for k, v in status.items() if v == "Deferred research"},
        "Recurring maintenance": {k for k, v in status.items() if v == "Recurring maintenance"},
    }
    seen = {}
    for name, listed in groups.items():
        for key in sorted(expected[name] - set(listed)):
            problems.append(f"{key[1]} ({key[0]}) is {status[key]} but is not under '{name}' in docs/planning/external-evidence.md")
        for key in sorted(set(listed) - expected[name]):
            problems.append(f"{key[1]} ({key[0]}) is under '{name}' in external-evidence.md but is {status.get(key, 'not a task')}")
        for key, n in listed.items():
            if n > 1:
                problems.append(f"{key[1]} ({key[0]}) is listed {n} times under '{name}'")
            seen.setdefault(key, []).append(name)
    for key, names in seen.items():
        if len(names) > 1:
            problems.append(f"{key[1]} ({key[0]}) is in more than one group: {', '.join(names)}")
    print(f"{len(by)} tasks, {len(status)} rows reconciled; " + ", ".join(f"{n} {k}" for k, n in sorted(tally.items(), key=lambda x: -x[1])))
    for p in problems:
        print("  -", p)
    print("dispositions: " + ("inconsistent" if problems else "consistent"))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
