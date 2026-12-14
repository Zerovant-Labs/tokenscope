#!/usr/bin/env python3
"""Check the confidentiality boundaries of the evaluation exporter."""

import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch


spec = importlib.util.spec_from_file_location(
    "evaluation", Path(__file__).with_name("package-evaluation.py"))
evaluation = importlib.util.module_from_spec(spec)
spec.loader.exec_module(evaluation)


class ExportBoundaries(unittest.TestCase):
    def test_unapproved_component_is_rejected_before_export_or_fetch(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "integration").mkdir()
            (root / "integration/components.toml").write_text(
                '[framework]\nrev = "unapproved-private-revision"\n')
            (root / "integration/evaluation-sources.toml").write_text(
                'policy_version = 1\n[framework]\nrev = "approved-public-revision"\n')
            with patch.object(evaluation, "ROOT", root), \
                    patch.object(evaluation.subprocess, "run") as run:
                with self.assertRaisesRegex(ValueError, "not approved for public export"):
                    evaluation.package(root / "out")
                # Only local metadata verification can run before approval.
                self.assertEqual(run.call_count, 1)
                self.assertFalse((root / "out").exists())

    def test_export_reads_reviewed_files_and_excludes_untracked_material(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp) / "repo"
            root.mkdir()
            def git(*args):
                return subprocess.check_output(["git", *args], cwd=root)
            git("init", "--quiet")
            (root / "LICENSE").write_text("reviewed license\n")
            git("add", "LICENSE")
            git("-c", "user.name=Exporter test", "-c", "user.email=test@example.invalid",
                "commit", "--quiet", "-m", "public fixture")
            revision = git("rev-parse", "HEAD").decode().strip()
            (root / "LICENSE").write_text("uncommitted edit\n")
            (root / "private-local-file").write_text("untracked material\n")
            destination = Path(temp) / "export"
            evaluation.export_tree(root, revision, destination, ("LICENSE",))
            self.assertEqual((destination / "LICENSE").read_text(), "reviewed license\n")
            self.assertEqual([p.name for p in destination.iterdir()], ["LICENSE"])


if __name__ == "__main__":
    unittest.main()
