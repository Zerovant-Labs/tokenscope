#!/usr/bin/env python3
"""assemble-review-package.py in a throwaway repository with synthetic files. Nothing confidential is involved."""

import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
REAL = HERE.parent


def run(cmd, cwd=None):
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)


class Assemble(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.repo = self.root / "repo"
        (self.repo / "scripts").mkdir(parents=True)
        (self.repo / "docs/security").mkdir(parents=True)
        for name in ("assemble-review-package.py", "check-evidence-bundle.py"):
            shutil.copy(HERE / name, self.repo / "scripts" / name)
        listing = (REAL / "docs/security/o23-review-package.md").read_text()
        (self.repo / "docs/security/o23-review-package.md").write_text(listing)
        section = listing.split("## Files in the package", 1)[1].split("\n## ", 1)[0]
        self.names = sorted(set(re.findall(r"`([A-Za-z0-9_./-]+\.(?:md|toml|json|yaml|py))`", section)))
        for name in self.names:
            path = self.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(f"synthetic {name}\n")
        for step in (["init", "-q"], ["add", "-A"], ["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "x"]):
            self.assertEqual(run(["git", *step], self.repo).returncode, 0)
        self.drafts = self.root / "drafts"
        self.drafts.mkdir()
        (self.drafts / "terms.md").write_text("synthetic draft\n")

    def assemble(self, out, *extra):
        return run([sys.executable, str(self.repo / "scripts/assemble-review-package.py"), str(out), *extra])

    def test_a_package_is_complete_pinned_and_verifiable(self):
        out = self.root / "pkg"
        done = self.assemble(out, "--drafts", self.drafts)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertTrue((out / "drafts/terms.md").is_file())
        self.assertIn("is not legal advice", (out / "README.md").read_text())
        for name in self.names:
            self.assertTrue((out / "repository" / name).is_file(), name)
        verify = run([sys.executable, str(HERE / "check-evidence-bundle.py"), "verify", str(out)])
        self.assertEqual(verify.returncode, 0, verify.stdout)
        (out / "drafts/terms.md").write_text("altered")
        self.assertEqual(run([sys.executable, str(HERE / "check-evidence-bundle.py"), "verify", str(out)]).returncode, 1)

    def test_a_package_inside_the_repository_is_refused(self):
        done = self.assemble(self.repo / "pkg")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("outside the repository", done.stderr)

    def test_drafts_from_inside_the_repository_are_refused(self):
        inside = self.repo / "drafts"
        inside.mkdir()
        done = self.assemble(self.root / "pkg", "--drafts", inside)
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("never read from inside", done.stderr)

    def test_a_dirty_tree_and_a_used_directory_are_refused(self):
        (self.repo / self.names[0]).write_text("edited but not committed\n")
        done = self.assemble(self.root / "pkg")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("uncommitted", done.stderr)
        (self.repo / self.names[0]).write_text(f"synthetic {self.names[0]}\n")
        used = self.root / "used"
        used.mkdir()
        (used / "f").write_text("x")
        self.assertIn("not empty", self.assemble(used).stderr)

    def test_the_package_holds_the_committed_bytes_not_the_working_copy(self):
        out = self.root / "pkg"
        self.assertEqual(self.assemble(out).returncode, 0)
        self.assertEqual((out / "repository" / self.names[0]).read_text(), f"synthetic {self.names[0]}\n")


if __name__ == "__main__":
    unittest.main()
