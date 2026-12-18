#!/usr/bin/env python3
"""check-dependency-review.py on synthetic documents."""

import datetime
import importlib.util
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("review", HERE / "check-dependency-review.py")
review = importlib.util.module_from_spec(spec)
spec.loader.exec_module(review)
D = datetime.date

DOC = """# x
### Periodic review

| Review | Basis | Next |
| --- | --- | --- |
| 2026-12-17 | An audit. Reused; the lock is unchanged. | By 2027-03-15 |
| 2026-12-18 | Lock change review, lock digest `8aee926a…186f`. The audit passed. | By 2027-03-15 |

### Exceptions

| Exception expiry | 2027-03-15. The guard stops applying both |
"""
AUDIT = "EXPIRES = datetime.date(2027, 3, 15)\n"


class Review(unittest.TestCase):
    def run_check(self, doc=DOC, audit=AUDIT, lock="8aee926a", today=D(2026, 12, 20), strict=False):
        return review.check(doc, audit, lock, today, strict)

    def test_a_recent_review_matching_the_lock_is_current(self):
        self.assertEqual(self.run_check(), ([], []))

    def test_the_ninety_day_cadence_is_enforced_on_its_own(self):
        far_doc, far_code = DOC.replace("2027-03-15", "2028-01-01"), "EXPIRES = datetime.date(2028, 1, 1)\n"
        newest = D(2026, 12, 18)
        on_time = newest + datetime.timedelta(days=90)
        self.assertEqual(self.run_check(doc=far_doc, audit=far_code, today=on_time)[0], [])
        problems, _ = self.run_check(doc=far_doc, audit=far_code, today=on_time + datetime.timedelta(days=1))
        self.assertEqual(len(problems), 1)
        self.assertIn("91 days old", problems[0])

    def test_a_changed_lock_warns_and_fails_only_when_strict(self):
        problems, warnings = self.run_check(lock="9500a912")
        self.assertEqual(problems, [])
        self.assertTrue(any("changed since" in w for w in warnings), warnings)
        problems, warnings = self.run_check(lock="9500a912", strict=True)
        self.assertTrue(any("changed since" in p for p in problems), problems)
        self.assertEqual(warnings, [])

    def test_a_document_and_code_that_disagree_on_expiry_fail(self):
        problems, _ = self.run_check(audit="EXPIRES = datetime.date(2027, 6, 1)\n")
        self.assertTrue(any("differs from scripts/audit.py" in p for p in problems), problems)

    def test_after_the_expiry_a_review_is_required(self):
        problems, _ = self.run_check(today=D(2027, 3, 15))
        self.assertTrue(any("expired" in p for p in problems), problems)

    def test_no_dated_entry_fails(self):
        problems, _ = self.run_check(doc="### Periodic review\n\nnothing here\n")
        self.assertTrue(any("no dated entry" in p for p in problems), problems)

    def test_the_real_document_parses_and_matches_the_enforced_expiry(self):
        text = (HERE.parent / "docs/dependency-review.md").read_text()
        self.assertTrue(review.entries(text))
        self.assertEqual(review.documented_expiry(text), review.enforced_expiry((HERE / "audit.py").read_text()))


class SameDay(unittest.TestCase):
    def test_equal_dates_use_the_last_digest_in_document_order(self):
        doc = DOC.replace("| 2026-12-18 | Lock change review, lock digest `8aee926a…186f`. The audit passed. | By 2027-03-15 |",
                          "| 2026-12-18 | First review, lock digest `ffffffff…0000`. | By 2027-03-15 |\n"
                          "| 2026-12-18 | Second review, lock digest `9500a912…6543`. | By 2027-03-15 |")
        problems, warnings = review.check(doc, AUDIT, "9500a912", D(2026, 12, 19), True)
        self.assertEqual((problems, warnings), ([], []))
        problems, _ = review.check(doc, AUDIT, "ffffffff", D(2026, 12, 19), True)
        self.assertTrue(any("changed since" in p for p in problems))

    def test_a_later_entry_without_a_digest_does_not_hide_the_digest(self):
        doc = DOC + "\n"
        doc = doc.replace("| 2026-12-18 |", "| 2026-12-19 | Reused; no lock change. | x |\n| 2026-12-18 |")
        self.assertEqual(review.check(doc, AUDIT, "8aee926a", D(2026, 12, 20), True), ([], []))


if __name__ == "__main__":
    unittest.main()
