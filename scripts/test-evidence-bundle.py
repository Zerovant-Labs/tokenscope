#!/usr/bin/env python3
"""Evidence bundle tooling on synthetic files."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("check-evidence-bundle.py")
REV_A, REV_B = "a" * 40, "b" * 40


def run(*args):
    done = subprocess.run([sys.executable, str(SCRIPT), *map(str, args)], capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


class Bundle(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def bundle(self, name, revision, files):
        directory = self.root / name
        directory.mkdir()
        for rel, text in files.items():
            (directory / rel).parent.mkdir(parents=True, exist_ok=True)
            (directory / rel).write_text(text)
        self.assertEqual(run("create", directory, "--revision", revision)[0], 0)
        return directory

    def test_a_fresh_bundle_verifies_and_is_not_listed_twice(self):
        d = self.bundle("one", REV_A, {"report.json": "r", "trace/a.txt": "t"})
        self.assertEqual(run("verify", d)[0], 0)
        self.assertNotEqual(run("create", d, "--revision", REV_A)[0], 0)

    def test_changed_extra_and_missing_files_are_refused(self):
        d = self.bundle("one", REV_A, {"report.json": "r", "a.txt": "a"})
        (d / "report.json").write_text("changed")
        code, out = run("verify", d)
        self.assertEqual(code, 1)
        self.assertIn("changed: report.json", out)
        (d / "report.json").write_text("r")
        (d / "new.txt").write_text("x")
        self.assertIn("extra: new.txt", run("verify", d)[1])
        (d / "new.txt").unlink()
        (d / "a.txt").unlink()
        self.assertIn("missing: a.txt", run("verify", d)[1])

    def test_a_revision_must_be_a_full_commit_and_a_symlink_is_refused(self):
        d = self.root / "x"
        d.mkdir()
        (d / "f").write_text("f")
        self.assertNotEqual(run("create", d, "--revision", "abc123")[0], 0)
        (d / "link").symlink_to(d / "f")
        self.assertNotEqual(run("create", d, "--revision", REV_A)[0], 0)

    def test_compare_never_turns_absence_into_a_fix(self):
        before = self.bundle("before", REV_A, {"finding.txt": "violated", "same.txt": "s", "gone.txt": "g"})
        after = self.bundle("after", REV_B, {"finding.txt": "held", "same.txt": "s", "new.txt": "n"})
        code, out = run("compare", before, after)
        self.assertEqual(code, 0)
        self.assertIn("changed: finding.txt", out)
        self.assertIn("unchanged: same.txt", out)
        self.assertIn("not compared (only before the change; absence is not a fix): gone.txt", out)
        self.assertIn("added (no earlier evidence to compare): new.txt", out)
        self.assertIn("A person judges", out)
        self.assertNotIn("fixed:", out)

    def test_compare_refuses_an_unverified_bundle_and_notes_the_same_revision(self):
        before = self.bundle("before", REV_A, {"f": "1"})
        after = self.bundle("after", REV_A, {"f": "1"})
        self.assertIn("same revision", run("compare", before, after)[1])
        (after / "f").write_text("tampered")
        code, out = run("compare", before, after)
        self.assertEqual(code, 1)
        self.assertIn("both bundles must verify first", out)

    def test_the_manifest_digest_changes_with_the_evidence(self):
        a = self.bundle("a", REV_A, {"f": "1"})
        b = self.bundle("b", REV_A, {"f": "2"})
        self.assertNotEqual(run("digest", a)[1], run("digest", b)[1])
        self.assertRegex(run("digest", a)[1].strip(), r"^[0-9a-f]{64}$")


if __name__ == "__main__":
    unittest.main()
