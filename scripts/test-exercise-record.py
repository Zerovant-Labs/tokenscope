#!/usr/bin/env python3
"""Test scripts/check-exercise-record.py on synthetic records."""
import importlib.util
from pathlib import Path

spec = importlib.util.spec_from_file_location("rec", Path(__file__).with_name("check-exercise-record.py"))
rec = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rec)

HEAD = "# x\n\n## Recorded outcome\n\n"
GOOD = """- Date: 2026-12-20
- Participants: response owner (alone)
- Injects run: 1, 2, 3
- Corrections made: clarified the saturation runbook
- Not exercised: hosted service, backup responder
"""


def state(body):
    return rec.check(HEAD + body)


assert state("None. Not held.")[0] == "not held"
assert state(GOOD)[0] == "held", state(GOOD)
assert state(GOOD.replace("- Corrections made: clarified the saturation runbook\n", ""))[0] == "invalid"
assert state(GOOD.replace("2026-12-20", "20 Dec"))[0] == "invalid"
claim = GOOD + "An independent review confirmed it.\n"
assert state(claim)[0] == "invalid"
ok = claim.replace("(alone)", "and an independent observer")
assert state(ok)[0] == "held", state(ok)
assert state(GOOD + "token: abcdefghijklmnop\n")[0] == "invalid"
assert state(GOOD + "Bearer abcdefghijklmnopqrstuv\n")[0] == "invalid"
assert state(GOOD + "contact a@b.example\n")[0] == "invalid"
assert state(GOOD.replace("response owner (alone)", "response owner, alone. No independent human observer or backup responder took part."))[0] == "held"
assert state(GOOD + "Not an independent review.\n")[0] == "held"
assert state(GOOD + "No gaps. An independent review confirmed it.\n")[0] == "invalid"
assert state(GOOD.replace("hosted service, backup responder", "an independent observer, hosted service"))[0] == "held"
assert state(GOOD.replace("response owner (alone)", "<<fill: roles>>"))[0] == "invalid"
assert state("REHEARSAL by automation: x\n" + GOOD)[0] == "invalid"
assert rec.check("# no section")[0] == "invalid"
assert rec.check((rec.DEFAULT).read_text())[0] in ("not held", "held")
assert state(GOOD + "It tested the tooling more than independent judgment.\n")[0] == "held"
assert rec.check(GOOD, whole=True)[0] == "held"
assert rec.check("- Date: <<fill>>\n", whole=True)[0] == "invalid"
print("exercise record tests passed")
