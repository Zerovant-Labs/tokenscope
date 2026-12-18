#!/usr/bin/env python3
"""Check the recorded outcome of the O20 incident exercise (docs/operations/incident-exercise.md).

It decides nothing about whether the exercise was good. It refuses a record that is incomplete,
that would publish a secret-looking value, or that claims independent participation without
naming an independent observer by role. "None. Not held." is valid and reports the exercise as not held.

    python3 scripts/check-exercise-record.py [path]     exit 0 valid (held or not held), 1 invalid

With a path other than the plan, the whole file is read as the record (for a draft from
scripts/incident-exercise.py).
"""

import re
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "docs" / "operations" / "incident-exercise.md"
REQUIRED = ["Date", "Participants", "Injects run", "Corrections made", "Not exercised"]
SECRETS = [
    (r"(?i)bearer\s+[A-Za-z0-9._~+/=-]{12,}", "a bearer token"),
    (r"(?i)(token|secret|api[_-]?key|password)\s*[:=]\s*\S{8,}", "a credential assignment"),
    (r"https?://[^\s)]*[?&](api[-_]?key|token|key)=", "a URL carrying a key"),
    (r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "a private key"),
    (r"\b[A-Za-z0-9+/_-]{40,}\b", "a long opaque string"),
    (r"[\w.+-]+@[\w-]+\.[\w.-]+", "an email address"),
]


def recorded_outcome(text):
    match = re.search(r"^## Recorded outcome\s*\n(.*)\Z", text, re.S | re.M)
    return match.group(1).strip() if match else None


def check(text, whole=False):
    """Return (state, problems): state is 'not held', 'held' or 'invalid'."""
    body = text.strip() if whole else recorded_outcome(text)
    if body is None:
        return "invalid", ["no 'Recorded outcome' section"]
    if re.fullmatch(r"None\.\s*Not held\.?", body):
        return "not held", []
    problems = []
    if "<<fill" in body:
        problems.append("unfilled placeholder")
    if re.search(r"(?i)rehearsal by automation", body):
        problems.append("an automated rehearsal is not an exercise")
    for field in REQUIRED:
        if not re.search(rf"(?im)^\s*[-*]?\s*\**{re.escape(field)}\**\s*[:|]\s*\S", body):
            problems.append(f"missing or empty field: {field}")
    date = re.search(r"(?im)^\s*[-*]?\s*\**Date\**\s*[:|]\s*(\S+)", body)
    if date and not re.fullmatch(r"\d{4}-\d{2}-\d{2}", date.group(1).strip("*")):
        problems.append("Date must be YYYY-MM-DD")
    # What was NOT exercised may name an independent observer without claiming one took part.
    claim_text = re.sub(r"(?im)^\s*[-*]?\s*\**Not exercised\**\s*[:|].*$", "", body)
    # A denial ("no independent observer took part") is not a claim of independence.
    claim_text = re.sub(r"(?i)\b(no|not|without|none|nor|neither|never)\b[^.;\n]{0,80}?independent[^.;\n]*", "", claim_text)
    if re.search(r"(?i)independent\s+(review|reviewer|observer|verification|assessment|audit|human|party|participant|participation|responder)", claim_text):
        part = re.search(r"(?im)^\s*[-*]?\s*\**Participants\**\s*[:|]\s*(.+)$", body)
        if not part or not re.search(r"(?i)independent observer", part.group(1)):
            problems.append("claims independence but Participants does not list an independent observer by role")
    for pattern, what in SECRETS:
        if re.search(pattern, body):
            problems.append(f"contains what looks like {what}; redact it")
    return ("invalid" if problems else "held"), problems


def main(argv):
    path = Path(argv[1]) if len(argv) > 1 else DEFAULT
    state, problems = check(path.read_text(), whole=path.resolve() != DEFAULT.resolve())
    print(f"exercise record: {state}")
    for problem in problems:
        print("  -", problem)
    return 1 if state == "invalid" else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
