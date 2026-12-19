#!/usr/bin/env python3
"""Test scripts/c07-inventory.py against this checkout: it finds the known dependencies and reader-facing links and changes nothing."""

import importlib.util
import subprocess
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("inv", Path(__file__).with_name("c07-inventory.py"))
inv = importlib.util.module_from_spec(spec)
spec.loader.exec_module(inv)


class Inventory(unittest.TestCase):
    def test_finds_cargo_dependencies_links_and_snapshot(self):
        before = subprocess.run(["git", "status", "--porcelain"], cwd=inv.ROOT, capture_output=True, text=True).stdout
        got = inv.inventory()
        self.assertEqual({d["repository"] for d in got["cargo_git_dependencies"]}, {"tokenscope-framework", "tokenscope-scan"})
        self.assertIn("reader-facing", {e["audience"] for e in got["links"]})
        self.assertIn("/releases/download/v0.2.0/", got["public_snapshot_url"])
        self.assertEqual(before, subprocess.run(["git", "status", "--porcelain"], cwd=inv.ROOT, capture_output=True, text=True).stdout)


if __name__ == "__main__":
    unittest.main()
