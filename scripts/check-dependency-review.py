#!/usr/bin/env python3
"""Check that the dependency review in docs/dependency-review.md is current. Reads files; changes none. Standard library only.

    check-dependency-review.py [--strict] [--today YYYY-MM-DD]

Always fails when: the newest dated entry in the "Periodic review" table is more than 90 days old, the table has no dated entry, or
the exception expiry date written in the document differs from the one enforced in scripts/audit.py.
Warns (and fails with --strict) when Cargo.lock has changed since the lock digest recorded in the newest entry that names one: the
policy asks for a review at every lock change and before a release, so run it with --strict before a release.
The check proves a review was *recorded*; it cannot prove the review was good.
"""

import datetime
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CADENCE_DAYS = 90


def entries(text):
    section = text.split("### Periodic review", 1)[1].split("\n### ", 1)[0]
    found = []
    for line in section.splitlines():
        match = re.match(r"\|\s*(\d{4}-\d{2}-\d{2})\s*\|(.*)\|[^|]*\|\s*$", line)
        if match:
            digest = re.search(r"lock digest `([0-9a-f]{8})…[0-9a-f]{4}`", match.group(2))
            found.append((datetime.date.fromisoformat(match.group(1)), digest.group(1) if digest else None))
    return found


def documented_expiry(text):
    match = re.search(r"\|\s*Exception expiry\s*\|\s*(\d{4}-\d{2}-\d{2})", text)
    return datetime.date.fromisoformat(match.group(1)) if match else None


def enforced_expiry(source):
    match = re.search(r"EXPIRES\s*=\s*datetime\.date\((\d+),\s*(\d+),\s*(\d+)\)", source)
    return datetime.date(*map(int, match.groups())) if match else None


def check(text, audit_source, lock_prefix, today, strict):
    problems, warnings = [], []
    found = entries(text)
    if not found:
        return ["the periodic review table has no dated entry"], []
    newest = max(d for d, _ in found)
    age = (today - newest).days
    if age > CADENCE_DAYS:
        problems.append(f"the newest review is {age} days old (dated {newest}); the cadence is {CADENCE_DAYS} days")
    doc, code = documented_expiry(text), enforced_expiry(audit_source)
    if doc is None or code is None or doc != code:
        problems.append(f"the exception expiry in the document ({doc}) differs from scripts/audit.py ({code})")
    elif today >= code:
        problems.append(f"the exceptions expired on {code}; the audit now runs without them, so a review is required")
    # The newest digest-bearing entry. On equal dates the last one in document order wins, not the larger digest string.
    recorded = None
    best = None
    for when, digest in found:
        if digest and (best is None or when >= best):
            best, recorded = when, digest
    if recorded is None:
        warnings.append("no review entry records a lock digest")
    elif lock_prefix != recorded:
        warnings.append(f"Cargo.lock changed since the last recorded review (digest {recorded}…, now {lock_prefix}…): record a review")
    return problems + (warnings if strict else []), [] if strict else warnings


def main(argv):
    strict = "--strict" in argv
    today = datetime.date.fromisoformat(argv[argv.index("--today") + 1]) if "--today" in argv else datetime.datetime.now(datetime.timezone.utc).date()
    text = (ROOT / "docs/dependency-review.md").read_text()
    lock = tomllib.loads((ROOT / "integration/components.toml").read_text())["product"]["cargo_lock_sha256"]
    problems, warnings = check(text, (ROOT / "scripts/audit.py").read_text(), lock[:8], today, strict)
    for w in warnings:
        print(f"::warning::{w}")
    for p in problems:
        print(f"  - {p}")
    print("dependency review: " + ("not current" if problems else "current" + (" (with warnings)" if warnings else "")))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
