#!/usr/bin/env python3
"""Signing and verification with throwaway keys; no maintainer key is used."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("sign-release.py")


def run(*args):
    return subprocess.run([sys.executable, str(SCRIPT), *map(str, args)], capture_output=True, text=True)


class Signing(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.release = self.root / "release"
        self.release.mkdir()
        for name in ("tool.tar.gz", "tool.sbom.cdx.json", "tool.provenance.json"):
            (self.release / name).write_text(f"synthetic {name}\n")
        self.key = self.make_key("maintainer")
        self.signers = self.signer_file("signers", "release@example.invalid", self.key)

    def make_key(self, name):
        path = self.root / name
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", str(path)], check=True)
        return path

    def signer_file(self, name, principal, key):
        path = self.root / name
        path.write_text(f"{principal} {Path(str(key) + '.pub').read_text()}")
        return path

    def check(self, signers=None):
        return run("verify", self.release, "--signers", signers or self.signers)

    def sign(self):
        self.assertEqual(run("sign", self.release, "--key", self.key).returncode, 0)

    def test_a_signed_release_verifies_and_is_not_signed_twice(self):
        self.sign()
        self.assertEqual(self.check().returncode, 0, self.check().stderr)
        self.assertNotEqual(run("sign", self.release, "--key", self.key).returncode, 0)

    def test_changed_extra_and_missing_files_are_refused(self):
        self.sign()
        (self.release / "tool.provenance.json").write_text("changed\n")
        self.assertNotEqual(self.check().returncode, 0)
        (self.release / "tool.provenance.json").write_text("synthetic tool.provenance.json\n")
        (self.release / "extra").write_text("x")
        self.assertNotEqual(self.check().returncode, 0)
        (self.release / "extra").unlink()
        (self.release / "tool.sbom.cdx.json").unlink()
        self.assertNotEqual(self.check().returncode, 0)

    def test_an_unlisted_key_and_an_empty_signer_list_are_refused(self):
        self.sign()
        other = self.signer_file("other", "release@example.invalid", self.make_key("stranger"))
        self.assertNotEqual(self.check(other).returncode, 0)
        empty = self.root / "empty"
        empty.write_text("# none\n")
        self.assertNotEqual(self.check(empty).returncode, 0)


if __name__ == "__main__":
    unittest.main()
