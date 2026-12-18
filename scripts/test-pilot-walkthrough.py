#!/usr/bin/env python3
"""Test the cross-stage checks of scripts/pilot-walkthrough.py on synthetic output. Offline; needs neither Scan nor Web."""

import copy
import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("pw", Path(__file__).with_name("pilot-walkthrough.py"))
pw = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pw)

GOOD = {"requests": [{"method": "POST", "path": "/v1/x", "status": 201}, {"method": "POST", "path": "/v1/retests", "status": 409},
                     {"method": "POST", "path": "/v1/retests", "status": 201}],
        "relation": {"relation": "digest_changed", "prior_matches": True, "agrees_with_report": True,
                     "findings": {"still_reported": [], "no_longer_reported": ["f1"], "new": []}},
        "unassessed_first": ["a", "b", "c", "d"], "fixes": ["closed"], "retests": ["passed"]}


class Checks(unittest.TestCase):
    def test_good_output_passes(self):
        self.assertEqual(pw.check_web(GOOD), [])

    def test_each_break_is_reported(self):
        def broken(f):
            d = copy.deepcopy(GOOD)
            f(d)
            return pw.check_web(d)
        self.assertTrue(broken(lambda d: d["requests"].pop(1)))                                  # the honest refusal is missing
        self.assertTrue(broken(lambda d: d["requests"].append({"method": "GET", "path": "/", "status": 500})))
        self.assertTrue(broken(lambda d: d["relation"].update(relation="digest_unchanged")))
        self.assertTrue(broken(lambda d: d["relation"]["findings"].update(still_reported=["f1"])))
        self.assertTrue(broken(lambda d: d.update(unassessed_first=["a"])))                      # unassessed items must carry through
        self.assertTrue(broken(lambda d: d.update(retests=["failed"])))
        self.assertTrue(broken(lambda d: d.update(requests=[])))

    def test_missing_inputs_are_a_usage_error(self):
        self.assertEqual(pw.main(["--scan-bin", "/nonexistent/a", "--web-checkout", "/nonexistent/b"]), 2)


if __name__ == "__main__":
    unittest.main()
