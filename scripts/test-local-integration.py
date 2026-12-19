#!/usr/bin/env python3
"""Tests for local-integration.py: the generated configuration, and refusals of a wrong directory."""
import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("li", Path(__file__).with_name("local-integration.py"))
li = importlib.util.module_from_spec(spec)
spec.loader.exec_module(li)


class Tests(unittest.TestCase):
    def test_config_patches_every_framework_crate_and_scan(self):
        text = li.config(Path("/fw"), Path("/scan"))
        for crate in li.FRAMEWORK_CRATES:
            self.assertIn(f'tokenscope-{crate} = {{ path = "/fw/crates/tokenscope-{crate}" }}', text)
        self.assertIn('tokenscope-scan = { path = "/scan/crates/tokenscope-scan" }', text)
        self.assertNotIn("tokenscope-scan", li.config(Path("/fw"), None))

    def test_a_directory_that_is_not_the_component_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                li.describe(Path(d), "tokenscope-core", "Framework")

    def test_a_checkout_reports_its_revision_and_dirtiness(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "crates" / "tokenscope-core").mkdir(parents=True)
            run = lambda *a: subprocess.run(["git", "-C", d, *a], check=True, capture_output=True)
            run("init", "-q")
            (root / "f").write_text("x")
            run("add", ".")
            run("-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "c")
            _, rev, dirty = li.describe(root, "tokenscope-core", "Framework")
            self.assertEqual(len(rev), 40)
            self.assertFalse(dirty)
            (root / "f").write_text("y")
            self.assertTrue(li.describe(root, "tokenscope-core", "Framework")[2])


if __name__ == "__main__":
    unittest.main()
