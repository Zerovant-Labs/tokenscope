#!/usr/bin/env python3
"""qualify-install.py against synthetic archives with a stub binary. No real release is involved."""

import hashlib
import io
import json
import platform
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("qualify-install.py")
SUPPORTED = (platform.system().lower(), {"amd64": "x86_64", "aarch64": "arm64"}.get(platform.machine().lower(), platform.machine().lower())) in {("linux", "x86_64"), ("darwin", "arm64")}
STUB = """#!/bin/sh
case "$1" in
  --version) echo "tokenscope 0.2.0";;
  doctor) echo "doctor: environment OK";;
  run) case "$3" in
    demo-escrow-vulnerable) echo "executed 14 | pass 4 | invariant violations VIOL | setup errors 0"; echo "artifacts: out/cp_0123abcd"; exit 1;;
    *) echo "executed 14 | pass 14 | invariant violations 0 | setup errors 0"; exit 0;; esac;;
  report) echo "INV-ACCT-001 INV-SOLV-001";;
esac
"""


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Qualify(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def make(self, viol="8", doctor=True, tamper=False):
        files = {"tokenscope": STUB.replace("VIOL", viol).replace('doctor: environment OK', 'doctor: environment OK' if doctor else 'doctor: broken').encode(),
                 "LICENSE": b"synthetic\n", "programs/p.so": b"elf\n"}
        sums = "".join(f"{sha(d)}  {n}\n" for n, d in files.items()).encode()
        if tamper:
            files["LICENSE"] = b"changed after the list was made\n"
        path = self.root / "tokenscope-test.tar.gz"
        with tarfile.open(path, "w:gz") as tar:
            for name, data in {**files, "SHA256SUMS": sums}.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                info.mode = 0o755 if name == "tokenscope" else 0o644
                tar.addfile(info, io.BytesIO(data))
        digest = sha(path.read_bytes())
        prov = self.root / "tokenscope-test.provenance.json"
        prov.write_text(json.dumps({"level": "generated, unsigned", "attestation": None,
                                    "subjects": [{"name": path.name, "sha256": digest}],
                                    "source": {"git_revision": "a" * 40, "cargo_lock_sha256": "b" * 64}}))
        return path, digest, prov

    def run_tool(self, path, digest, prov, role="independent-human", *extra):
        out = self.root / "draft.md"
        done = subprocess.run([sys.executable, str(SCRIPT), "--archive", str(path), "--archive-sha256", digest, "--provenance", str(prov),
                               "--expect-revision", "a" * 40, "--expect-lock-sha256", "b" * 64, "--version", "0.2.0",
                               "--verifier-role", role, "--out", str(out), *extra], capture_output=True, text=True)
        return done, out.read_text() if out.exists() else ""

    @unittest.skipUnless(SUPPORTED, "qualification runs only on Linux x86-64 and macOS arm64")
    def test_a_consistent_archive_passes_and_the_draft_is_unattributed(self):
        done, text = self.run_tool(*self.make())
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn("UNATTRIBUTED DRAFT. Not a receipt.", text)
        self.assertIn("independent-human", text)
        self.assertIn("did not build the files", text)

    @unittest.skipUnless(SUPPORTED, "supported platforms only")
    def test_an_agent_or_maintainer_run_never_reads_as_qualifying(self):
        for role in ("agent", "maintainer"):
            done, text = self.run_tool(*self.make(), role)
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn("does not satisfy R19 or V11 under any result", text)

    def test_wrong_digest_revision_and_lock_are_refused(self):
        path, digest, prov = self.make()
        done, _ = self.run_tool(path, "0" * 64, prov)
        self.assertEqual(done.returncode, 1)
        self.assertIn("FAIL] 2 archive SHA-256", done.stdout)
        out = self.root / "d2.md"
        wrong = subprocess.run([sys.executable, str(SCRIPT), "--archive", str(path), "--archive-sha256", digest, "--provenance", str(prov),
                                "--expect-revision", "c" * 40, "--verifier-role", "agent", "--out", str(out)], capture_output=True, text=True)
        self.assertEqual(wrong.returncode, 1)
        self.assertIn("FAIL] 1 source revision", wrong.stdout)

    @unittest.skipUnless(SUPPORTED, "supported platforms only")
    def test_a_file_changed_after_the_checksum_list_is_refused(self):
        done, _ = self.run_tool(*self.make(tamper=True))
        self.assertEqual(done.returncode, 1)
        self.assertIn("FAIL] 3 SHA256SUMS inside the archive", done.stdout)

    @unittest.skipUnless(SUPPORTED, "supported platforms only")
    def test_a_failed_doctor_or_wrong_violation_count_is_refused(self):
        done, _ = self.run_tool(*self.make(doctor=False))
        self.assertEqual(done.returncode, 1)
        self.assertIn("FAIL] 5 doctor", done.stdout)
        done, _ = self.run_tool(*self.make(viol="7"))
        self.assertEqual(done.returncode, 1)
        self.assertIn("FAIL] 6 vulnerable control", done.stdout)

    def test_a_missing_provenance_cannot_pass(self):
        path, digest, _ = self.make()
        out = self.root / "d3.md"
        done = subprocess.run([sys.executable, str(SCRIPT), "--archive", str(path), "--archive-sha256", digest,
                               "--verifier-role", "agent", "--out", str(out)], capture_output=True, text=True)
        self.assertEqual(done.returncode, 1)
        self.assertIn("no --provenance file", done.stdout)


if __name__ == "__main__":
    unittest.main()
