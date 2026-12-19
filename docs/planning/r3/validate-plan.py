#!/usr/bin/env python3
"""Offline integrity check for R3 P01. Never reads a checkout outside the bundle."""
import argparse
import csv
import io
import json
import re
from collections import Counter
from pathlib import Path

REPOS = "FSMWI"
NAMES = dict(zip(REPOS, ("Framework", "Scan", "Master", "Web", "Private integration")))
PHASES = [12, 14, 11, 11, 13, 10, 11]
DOMAINS = ["execution-contract", "execution-contract", "solana-security-coverage",
           "execution-contract", "solana-security-coverage", "security-packs",
           "intelligence-and-monitoring", "intelligence-and-monitoring", "local-verification"]


def require(test, message):
    if not test:
        raise ValueError(message)


def distinct(items):
    out = {}
    for key, value in items:
        require(key not in out, f"duplicate JSON key {key}")
        out[key] = value
    return out


def csv_text(rows):
    output = io.StringIO()
    writer = csv.DictWriter(output, rows[0].keys(), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return output.getvalue()


def join(values):
    return ", ".join(values) or "—"


def table(head, rows):
    def line(row):
        return "| " + " | ".join(str(v).replace("|", "\\|") for v in row) + " |\n"
    return line(head) + line(["---"] * len(head)) + "".join(line(row) for row in rows)


def group(t):
    return int(t["milestone"][-1])


def priority(i, t):
    if group(t) == 1:
        return 0
    return 1 if re.match(r"^[ADBC][236]|^S06$|^F25$|^F17$|^T", i) else 2


def schedule(tasks, rank, width):
    waves, done = [], set()
    while len(done) < len(tasks):
        ready = [i for i, t in tasks.items() if i not in done and set(t["predecessors"]) <= done]
        ready.sort(key=lambda i: (priority(i, tasks[i]), -rank[i], i))
        batch, held = [], set()
        for i in ready:
            locks = set(tasks[i]["locks"])
            if len(batch) < width and not locks & held:
                batch.append(i)
                held.update(locks)
        require(batch, "stalled dispatch")
        writes = set()
        for i in batch:
            t = tasks[i]
            require(set(t["predecessors"]) <= done, f"early {i}")
            for path in t["write"] + t["guide"]:
                key = (t["repo"], path)
                require(key not in writes, f"concurrent write {key}")
                writes.add(key)
        done.update(batch)
        waves.append(dict(batch=len(waves)+1, ready=ready, slots=batch+[None]*(width-len(batch)),
                          locks=sorted(held), duration=max(tasks[i]["weight"] for i in batch)))
    require(Counter(i for w in waves for i in w["slots"] if i) == Counter(tasks.keys()),
            "duplicate or missing scheduled task")
    return waves


def longest(tasks, order, succ, repo=None):
    paths = {}
    for i in reversed(order):
        if repo and tasks[i]["repo"] != repo:
            continue
        size, tail = max((paths[j] for j in succ[i] if j in paths),
                         key=lambda x: x[0], default=(0, []))
        paths[i] = (size+tasks[i]["weight"], [i]+tail)
    return max(paths.values(), key=lambda x: x[0]), {i: p[0] for i, p in paths.items()}


def kind(u, v, tasks):
    if tasks[u]["freeze"]:
        return "FREEZE"
    if v in ("I02", "M08", "M07"):
        return "VERIFY"
    if v.startswith(("A", "D")):
        return "ADOPT"
    return "PRODUCE"


def projections(data):
    tasks = distinct((t["id"], t) for t in data["tasks"])
    gates = data["gates"]
    parents = {f"R3-P{p}-{j:02}" for p, size in enumerate(PHASES, 1)
               for j in range(1, size+1)}
    require(parents == set(data["parents"]), "parent inventory")
    child, obligations, edges, ext, freezes = {}, {}, [], [], {}
    succ = {i: [] for i in tasks}
    pred = {i: t["predecessors"] for i, t in tasks.items()}
    milestones = sorted({t["milestone"] for t in tasks.values()})
    for i, t in tasks.items():
        require(t["repo"] in REPOS and t["milestone"].startswith(t["repo"]+"-M0"),
                f"milestone {i}")
        require(t["gate"] in gates and t["gate"][:3] == "G0"+str(group(t)), f"gate {i}")
        require(all(t[k] for k in ("title","step","expect","commands","guide","read","write",
                "owner","receipt","branch","tier","external","requirements","integrator")), f"packet {i}")
        require(t["state"] == "planned" and t["weight"] in [1,2,3], f"planning state {i}")
        for key, part in t["requirements"].items():
            bucket = obligations if key.startswith("R3-X-") else child
            require(key not in bucket and part, f"duplicate or empty {key}")
            bucket[key] = i
        for f in t["freeze"]:
            require(f not in freezes and "contracts/r3/"+f+".json" in t["write"], f"freeze {f}")
            freezes[f] = dict(owner=i, schema="contracts/r3/"+f+".json",
                              fixtures="fixtures/r3/"+f, sha256=None, approved=False)
        require(len(set(pred[i])) == len(pred[i]), f"duplicate dependency {i}")
        for u in pred[i]:
            require(u in tasks, f"dangling {u}")
            succ[u].append(i)
            edges.append(dict(source=u, target=i, type=kind(u,i,tasks),
                              cross=tasks[u]["repo"] != t["repo"],
                              reason=f'{tasks[u]["title"]} supplies the input for {t["title"]}'))
        ext.extend(dict(source=x, target=i, type="EXTERNAL") for x in t["external"])
    for p in parents:
        keys = sorted(k for k in child if k.startswith(p+"."))
        require(len(keys)>=2 and keys == [f"{p}.{j:02}" for j in range(1,len(keys)+1)], p)
    require({k.split(".")[0] for k in child} == parents, "orphan child")
    order, ancestors = [], {}
    while len(order) < len(tasks):
        eligible = [i for i in tasks if i not in ancestors and set(pred[i]) <= ancestors.keys()]
        require(eligible, "cycle")
        for i in eligible:
            ancestors[i] = {i}.union(*(ancestors[u] for u in pred[i]))
            order.append(i)
    require(ancestors["M08"] == tasks.keys(), "orphan task")
    require(set(freezes)==set("EXEC-1 PROGRESS-1 OPS-1 RECEIPT-1 TARGET-1 PROPERTY-1 CAMPAIGN-1 TOKEN-1 PACK-1 INTEL-1 MONITOR-2".split()), "contract inventory")
    for field in ["receipt", "worktree", "branch"]:
        require(len({t[field] for t in tasks.values()})==len(tasks), "duplicate "+field)
    for i, t in tasks.items():
        require(t["id"]==i and t["repo"] == {"A":"S","B":"M","C":"W","D":"M","P":"F","T":"F"}.get(i[0], i[0]), "wrong owner "+i)
        require(not set(t["write"]) & set(t["serialized"]), "ambiguous writes "+i)
        if i.startswith("A"):
            require("scan" in t["locks"], "missing Scan pin lock")
        if i.startswith("D"):
            require({"master","browser"} <= set(t["locks"]), "missing composition locks")
        if t["repo"]=="W":
            require("browser" in t["locks"], "missing browser lock")
    require(data["source_sha256"]=="cbca8c425ef97d2ef1ee9710f23e4fdb4e3400958d66058287e34381eda38ab9", "wrong mandate revision")
    contracts = {i: sorted(f for f, obj in freezes.items() if obj["owner"] in ancestors[i])
                 for i in tasks}
    for i,t in tasks.items():
        require(i in ancestors[gates[t["gate"]]["closure"]], "unconsumed producer "+i)
    for gate, meta in gates.items():
        closing = meta["closure"]
        needed = {"F01","F02","F03","M01","M02","I01",meta["web"],meta["terminal"],meta["scan"]}
        require(needed <= ancestors[closing], f"missing consumer {gate}")
        if gate != "G09":
            require({"F01","F02","F03","S01"} <= ancestors[meta["scan"]], "adoption before producer")
            require(meta["scan"] in pred[closing], "unbound adoption "+gate)
            for i,t in tasks.items():
                if t["repo"] in "FS" and t["gate"]==gate:
                    require(i in ancestors[meta["scan"]], "producer outside adoption "+i)
            require({"M01","F01"} <= ancestors[meta["web"]] & ancestors[meta["terminal"]], "UI freeze")
        if "." in gate:
            n = gate[-2:]
            require({"T"+n,"P"+n,"F24"} <= ancestors["A6."+n], "pack handoff")
    cp,rank = longest(tasks, order, succ)
    waves = {n: schedule(tasks, rank, n) for n in (2,3,8)}
    when = {i: {n: next(w["batch"] for w in values if i in w["slots"])
                for n,values in waves.items()} for i in tasks}
    cross = [e for e in edges if e["cross"]]
    local = {r: longest(tasks,order,succ,r)[0] for r in REPOS}
    require((len(tasks),len(child),len(obligations),len(milestones),len(gates),
             len(edges),len(cross),cp[0]) == (129,560,46,35,21,287,81,25), "P01 totals")
    require([len(x) for x in waves.values()] == [67,48,33], "P01 schedule drift")
    require([sum(k.startswith("R3-P"+str(j)) for k in child) for j in range(1,8)]
            == [71,87,43,54,198,47,60], "phase drift")
    files = {}
    graph = dict(revision=data["revision"], topological=order, predecessors=pred, successors=succ,
                 edges=edges, external=ext, freezes=freezes, contracts=contracts,
                 locks={i:t["locks"] for i,t in tasks.items()}, critical=cp, local_critical=local,
                 schedules=waves, milestones={m:[i for i,t in tasks.items() if t["milestone"]==m]
                                              for m in milestones},
                 gates={k:dict(v, tasks=[i for i,t in tasks.items() if t["gate"]==k],
                               adopted={r:None for r in REPOS}) for k,v in gates.items()})
    files["dependencies.json"] = json.dumps(graph, indent=2, ensure_ascii=False)+"\n"
    reqrows, acceptance = [], []
    def record(key, level, owner, gate, test, proof, consumers):
        acceptance.append(dict(id=key,level=level,owner=owner,gate=gate,required=test,
                               evidence_path=proof,consumers=consumers,status="planned",
                               local_receipt="",producer_receipts="",consumer_receipts="",
                               adoption_tuple="",approval="",accepted_at="",defects=""))
    def consumers(t):
        g = gates[t["gate"]]
        return join([g["scan"],g["terminal"],g["web"],g["closure"]])
    for key, i in sorted({**child, **obligations}.items()):
        t = tasks[i]
        part = t["requirements"][key]
        parent = key.split(".")[0] if key in child else ""
        state = "new"
        if i in "F01 F02 F03 F07 F08 F09 F10 F11 F13 F14 F15 F16 F17 F18 F19 F20 F21 F23 F26 F27 S01 S02 S03 S04 S05 S08 S11 S12 M02 M03 M05 M07 W01 W02 I01 I02".split():
            state = "incomplete"
        if part == "fast":
            state = "demonstrated"
        scope = "all product consumers via "+consumers(t) if group(t)<9 and t["repo"]!="I" else "restricted review, no new UI"
        reqrows.append(dict(id=key,parent=parent,phase=parent[3:5] if parent else "integration",
                            facet=part,baseline=state,evidence=t["repo"]+"@B0 "+join(t["read"][:2]),
                            task=i,gate=t["gate"],surfaces=scope,acceptance=t["expect"],
                            limit="Only declared capabilities and observed evidence. Record unsupported reason per profile."))
        record(key,"child" if parent else "integration",i,t["gate"],part+" · "+t["expect"],t["receipt"],consumers(t))
    for p in sorted(parents):
        ids = sorted({i for k,i in child.items() if k.startswith(p+".")})
        record(p,"parent",join(ids),join(sorted({tasks[i]["gate"] for i in ids})),
               "All child receipts and linked gates accepted","child records","union of child consumers")
    files["requirements.csv"] = csv_text(reqrows)
    def packet(i):
        return f'worker-packets/{tasks[i]["milestone"]}/{i}.md'
    ux = []
    for i,t in tasks.items():
        g = gates[t["gate"]]
        record(i,"task",t["owner"],t["gate"],join(t["commands"]),t["receipt"],consumers(t))
        live = g["metrics"] if group(t)<9 else "Release governance only. No live product controls."
        if i=="I01":
            live = "Private receipt validation only. D1 consumes the sanitized result."
        governance = group(t) == 9 or t["repo"] == "I"
        terminal, browser = ("N/A", "N/A") if governance else (g["terminal"],g["web"])
        ux.append([i,t["gate"],t["guide"][0],terminal,browser,live,"planned"])
        surface = f'Synchronize the user path through {consumers(t)}. {live.rstrip(".")}. Update machine evidence and reproduce the same limitation on each applicable surface.'
        docs = f'Document setup, versions, flags, one validated example, scope limits, migration, progress, errors and an evidence link in {join(t["guide"])}. Supply README section “R3 / {g["label"]}”, help and change note in the same merge slot.'
        if governance:
            surface = "No new user controls. Validate the referenced receipts and disclose only a sanitized status. Preserve the candidate tree."
            docs = "Record inputs, verification procedure, limitations, review status and safe evidence pointer in "+join(t["guide"])+". Keep raw evidence restricted."
        locks = "Reserve "+join(t["locks"])+". " if t["locks"] else ""
        freeze = "Freeze "+join(t["freeze"])+". " if t["freeze"] else ""
        checks = "For each facet below, retain the observed value, expected relation, negative control and evidence link. No implicit passes."
        if t["weight"]==3:
            checks += " Review separately after the contract and control pair, after the bounded implementation, then after real integration and resource tests."
        batch = join(f'{n}w {v}' for n,v in when[i].items())
        upstream = "\n".join(f'- {u} ({kind(u,i,tasks)}) · {tasks[u]["title"]} · {tasks[u]["receipt"]}' for u in pred[i])
        predoc = join(contracts[i])
        doc = f"""# {i} · {t["title"]}

{t["milestone"]} · {t["gate"]} · v1 · planned · {batch} · {t["tier"]} · {t["days"][0]}–{t["days"][1]} worker-days

**Owner** {t["owner"]} in {NAMES[t["repo"]]}. **Merge and shared files** {t["integrator"]}.
After approval use `{t["worktree"]}` on `{t["branch"]}` from reconciled main. {locks}Use a private per-task target directory, temporary state and loopback allocation. Overlap only with disjoint writes in the scheduled wave.

## Inputs

[Baseline](../../baseline.md) and [external conditions](../../risk-and-approvals.md) · {join(t["external"])}. Consume current-roadmap deliverables before taking residual scope. Never implement an open assignment twice.

{upstream or "No task predecessor. Baseline and external conditions still apply."}

[Contract register](../../architecture.md) · {predoc}. {freeze}Read the linked [domain specification](../../{DOMAINS[group(t)-1]}.md) and [transport rules](../../telemetry-and-ux.md). Pin actual contract hashes from producer receipts. A fixture enables preparation only.

## Work and acceptance

{checks}

{chr(10).join("- "+k+" · "+v for k,v in t["requirements"].items())}

1. Read {join(t["read"])}. Capture existing positive behavior and a failing control within written scope.
2. {t["step"]}.
3. Exercise the owned fixture and unsupported case. {t["expect"]}.
4. {surface} Composed test — {g["flow"].rstrip(".")}.
5. {docs}

Exclusive outputs including proposed files · {join(t["write"])}

Integrator-only edits as affected · {join(t["serialized"])}. Submit fragments to the single writer and recheck the integrated tree before handoff.

## Local verification

```sh
{chr(10).join(t["commands"])}
```

[Verification policy](../../local-verification.md) defines prerequisites and new test targets. Attach `{t["receipt"]}` with actual command output, tree, pins and artifact digests. Reject changed inputs, missing evidence, leaked data or incomplete required behavior. Hand off to {join(succ[i]) if succ[i] else "the release owner"}. Record local completion separately. Composed acceptance waits for {g["closure"]} with actual adopted consumers.
"""
        files[packet(i)] = doc
    files["docs-ui-matrix.md"] = ("# Feature and consumer obligations\n\nEach row inherits the README, change note, validated guide, report limitations and acceptance evidence in its packet. CLI/TUI and Web columns name the companion tasks. The gate owner verifies actual integration. Private verification and candidate review use scoped records only.\n\n"+
        table(["Task","Gate","Guide","Terminal","Web","Report and live evidence","Status"],ux))
    msrows = []
    for r in REPOS:
        ids = [i for i,t in tasks.items() if t["repo"]==r]
        days = [sum(tasks[i]["days"][d] for i in ids) for d in (0,1)]
        lines = [f'# {NAMES[r]} · {len(ids)} tasks',
                 f'Local critical path · {" → ".join(local[r][1])} ({local[r][0]} units). Estimated effort {days[0]}–{days[1]} worker-days excluding external waits.',
                 'First conditional queue · '+join(i for i in ids if not pred[i])+
                 '. All others wait for their listed predecessors. No work is running. See [global waves](../parallel-schedule.md) for independent assignments and idle slots.',
                 'Only the repository integrator edits shared files in serial after parallel modules are ready. Exact packet paths and resource locks govern overlap. Local completion requires all task checks, documentation, reviewed merge tree and handoff receipts. Composed acceptance additionally requires the named gates at immutable adopted revisions.']
        for m, members in graph["milestones"].items():
            if m[0]!=r:
                continue
            before = sorted({u for i in members for u in pred[i]}-set(members))
            after = sorted({u for i in members for u in succ[i]}-set(members))
            gs = sorted({tasks[i]["gate"] for i in members})
            label = gates["G"+m[-2:]]["label"]
            state = "conditional root" if any(not pred[i] for i in members) else "blocked"
            msrows.append([m,label,state,join(members),join(before),join(gs),
                           join(str(v) for v in sorted({when[i][3] for i in members})),join(after)])
            record(m,"milestone",NAMES[r],join(gs),"Close "+join(members),"task receipts",join(after))
            lines.extend([f'## {m} · {label}',f'Inputs {join(before)}. Hand off to {join(after)}. Required gates {join(gs)}. Adopted revisions pending.',
                          table(["Packet","Output","Predecessors","Locks","2/3/8 worker batches","Test","Days"],
                          [[f'[{i}](../{packet(i)})',tasks[i]["title"],join(pred[i]),join(tasks[i]["locks"]),
                            "/".join(str(x) for x in when[i].values()),tasks[i]["tier"],"–".join(map(str,tasks[i]["days"]))] for i in members])])
        files["repo-plans/"+r+".md"] = "\n\n".join(lines)
    files["milestones.md"] = "# Repository × milestone matrix\n\nNumbering denotes product slices, with parallel local queues. Each input applies only to the tasks naming it. All actual receipts and adoptions pending. Follow repository packets for owners, boundaries, requirement IDs and outputs.\n\n"+table(["Milestone","Scope","Queue","Tasks","Incoming","Gates","3w batches","Unlocks"],msrows)
    gsrows = []
    for key,meta in sorted(graph["gates"].items()):
        ids = meta["tasks"]
        gsrows.append([key,join(ids),meta["scan"],meta["terminal"],meta["web"],meta["closure"],meta["flow"]])
        record(key,"gate",meta["closure"],key,meta["flow"],"tuple and consumer receipts",join(ids))
    files["acceptance-register.csv"] = csv_text(acceptance)
    files["cross-repo-gates.md"] = """# Composition and handoffs

[Milestone and batch matrix](milestones.md) · [Typed graph](dependencies.json) · [Contracts](architecture.md)

Every producer supplies its immutable tree, contract fixture version and receipt. The Scan owner aligns one Framework revision in its lock. Master adopts the exact tuple, separately verifies the Web bundle, then proves real inputs, controls, evidence, errors and limitations on all applicable consumers. Each pack closes independently. G09 uses all predecessor tuples and the independent I02 receipt. All actual revisions remain empty in the acceptance register until verified.

"""+table(["Gate","Local tasks","Scan","Terminal","Web","Acceptance","Required demonstration"],gsrows)+"\n## Cross-repository edges\n\n"+table(["Source","Consumer","Type","Required output"],[[e["source"],e["target"],e["type"],tasks[e["source"]]["title"]] for e in cross])
    files["task-dag.md"] = "# Hard prerequisites by destination\n\n"+ "\n".join(
        f'## {m}\n\n```mermaid\nflowchart LR\n'+"\n".join(
          '    '+u.replace(".","_")+'["'+u+'"] -->|'+kind(u,i,tasks)+'| '+i.replace(".","_")+'["'+i+'"]'
          for i in members for u in pred[i])+"\n```\n" for m,members in graph["milestones"].items() if any(pred[i] for i in members))
    out = ["# Parallel execution", "Hard critical path · "+" → ".join(cp[1])+f" ({cp[0]} weighted units).",
           "All slots are conditional on handoffs and authorization. Columns assign workers left to right. Each wave starts after its predecessors pass. Dash means idle. The graph contains the full ready queue before each batch. Earlier completion permits independent ready work if no locks or shared edits overlap. Each packet supplies the relevant base, owner, branch, checks, outputs and exact handoff.",
           "Prioritize slice 1, then adoption and consumers in 2/3/6, S06, F25, F17 and pack integrations, then other eligible tasks. Within a priority choose longest weighted successor path then task ID. Weights 1/2/3 represent 2–4, 5–9 and 10–18 worker-days respectively. These are relative planning estimates. Runtime compatibility, proof availability, model precision and platform capacity dominate uncertainty.",
           "Scan and Master pin writers are exclusive within their own repository. One terminal, one fixed browser port 41900, one validator ledger slot, one isolated LiteSVM build slot and one private verification slot. Each worker owns a separate checkout, target directory, fixture copy and scratch volume. Obtain loopback ports from the OS, verify process ownership on cleanup and reduce concurrency when CPU, RAM or disk is insufficient. Shared register, schema, manifest, README, release and module registration edits occur in serial integration slots, followed by exact-tree checks."]
    stats = []
    for n, batches in waves.items():
        stats.append([n,len(batches),sum(w["duration"] for w in batches),len(batches)*n-len(tasks)])
        out.append(f"## {n} workers\n\n"+table(["Wave"]+[f"W{j+1}" for j in range(n)]+["Locks","Newly unblocked next"],
            [[w["batch"]]+[f'[{i}]({packet(i)})' if i else "—" for i in w["slots"]]+[join(w["locks"]),
              join(sorted(set(batches[k+1]["ready"])-set(w["ready"]))) if k+1<len(batches) else "—"] for k,w in enumerate(batches)]))
    files["parallel-schedule.md"]="\n\n".join(out)
    files["first-dispatch.md"] = """# First conditional dispatch

No implementation is authorized by this bundle. Require X01 and X02, recorded handoffs and clean isolated worktrees on closing main. No current-roadmap branch is available for reuse. If a handoff is missing, leave that slot blocked and use another independent ready root.

"""+table(["Wave","Worker 1","Worker 2","Worker 3"],
         [[w["batch"]]+[f'[{i}]({packet(i)})' for i in w["slots"]] for w in waves[3][:5]])+"\n"+ "\n".join(
        f'## {i} · {tasks[i]["owner"]}\n\nUse `{tasks[i]["branch"]}` in `{tasks[i]["worktree"]}`. {tasks[i]["step"]}. {tasks[i]["expect"]}. Deliver {join(tasks[i]["freeze"])} plus `{tasks[i]["receipt"]}`. Release {join(succ[i])} only on approved freeze.\n' for i in waves[3][0]["slots"])
    files["validation-report.md"] = f"""# P01 planning validation

From the planning worktree root run `python3 docs/planning/r3/validate-plan.py --root docs/planning/r3 --workers 2 3 8 --strict`. Standard library only. Checks use bundle data only.

{len(parents)} parents, {len(child)} children, {len(obligations)} integration obligations, {len(tasks)} tasks, {len(milestones)} milestones, {len(gates)} gates, {len(edges)} hard edges, {len(cross)} cross-repository edges, {len(ext)} external conditions and {len(acceptance)} planned acceptance records. No cycles, missing edges, uncovered children, unscheduled tasks, orphan producers, duplicate packet assignments or concurrent exclusive-write and resource conflicts. No unresolved structural planning errors.

Critical path · {" → ".join(cp[1])} ({cp[0]} units before resource constraints).

"""+table(["Workers","Batches","Weighted duration","Idle slots"],stats)+"\nThis checks plan integrity and projection agreement. Runtime behavior, future hashes, authorization, capacity and actual acceptance remain unverified. No product execution is involved.\n"
    return {p: s.rstrip()+"\n" for p,s in files.items()}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--workers", nargs="+", type=int, default=[2,3,8])
    parser.add_argument("--strict", action="store_true")
    args = parser.parse_args()
    root = args.root
    require(args.workers == [2,3,8], "P01 covers 2, 3 and 8 workers")
    data = json.loads((root/"tasks.json").read_text(), object_pairs_hook=distinct)
    expected = projections(data)
    for name, body in expected.items():
        require((root/name).read_text() == body, "projection drift "+name)
    if args.strict:
        names = set(expected) | {"tasks.json","validate-plan.py","INDEX.md","baseline.md","architecture.md",
             "decisions.md","risk-and-approvals.md","research-references.md","reconciliation.md",
             "telemetry-and-ux.md",*(s+".md" for s in DOMAINS)}
        for name in names:
            require((root/name).is_file() and (root/name).stat().st_size>0, name)
            if name.endswith(".md"):
                for href in re.findall(r"\]\(([^ )]+)\)", (root/name).read_text()):
                    if href.startswith(("http:", "https:", "#", "../.."+"/../")):
                        continue
                    dest=((root/name).parent/href.split("#")[0]).resolve()
                    if dest.is_relative_to(root.resolve()):
                        require(dest.is_file(), f"missing link {name} {href}")
        require({str(p.relative_to(root)) for p in (root/"worker-packets").rglob("*.md")} ==
                {s for s in expected if s.startswith("worker-packets/")}, "packet drift")
        conditions=(root/"baseline.md").read_text()+(root/"risk-and-approvals.md").read_text()
        for t in data["tasks"]:
            for key in t["external"]:
                require("| "+key+" |" in conditions, "unknown external input "+key)
    print("PASS ·",len(expected),"projections checked")
    print(expected["validation-report.md"])


if __name__ == "__main__":
    main()
