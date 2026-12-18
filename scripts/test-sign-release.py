#!/usr/bin/env python3
"""Signing and verification with throwaway keys; no maintainer key is used."""

import hashlib
import json
from pathlib import Path
import shutil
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
        self.revision = "a" * 40
        self.lock = "b" * 64
        self.build(self.release)
        self.key = self.make_key("maintainer")
        self.signers = self.signer_file("signers", "release@example.invalid", self.key)

    def build(self, directory, revision=None, lock=None, name="tool", **source):
        """A synthetic release: archive, SBOM, provenance and sidecars, all consistent and unsigned."""
        directory.mkdir()
        archive, sbom = f"{name}.tar.gz", f"{name}.sbom.cdx.json"
        (directory / archive).write_text(f"synthetic archive {revision or self.revision}\n")
        (directory / sbom).write_text("synthetic sbom\n")
        digest = lambda n: hashlib.sha256((directory / n).read_bytes()).hexdigest()
        record = {
            "format": "tokenscope-build-provenance/1", "level": "generated, unsigned", "attestation": None,
            "subjects": [{"name": archive, "sha256": digest(archive)}, {"name": sbom, "sha256": digest(sbom)}],
            "source": {"git_revision": revision or self.revision, "tracked_files_modified": "false",
                       "cargo_lock_sha256": lock or self.lock, "cargo_lock_matches_manifest": True,
                       "components": {"framework": "f" * 40, "scan": "5" * 40, "web": "e" * 40}, **source},
        }
        (directory / f"{name}.provenance.json").write_text(json.dumps(record, indent=2, sort_keys=True))
        for n in (archive, sbom, f"{name}.provenance.json"):
            (directory / f"{n}.sha256").write_text(f"{digest(n)}  {n}\n")

    def rewrite(self, mutate, directory=None):
        directory = directory or self.release
        path = directory / "tool.provenance.json"
        record = json.loads(path.read_text())
        mutate(record)
        path.write_text(json.dumps(record, indent=2, sort_keys=True))
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        (directory / "tool.provenance.json.sha256").write_text(f"{digest}  tool.provenance.json\n")

    def make_key(self, name):
        path = self.root / name
        subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", str(path)], check=True)
        return path

    def signer_file(self, name, principal, key):
        path = self.root / name
        path.write_text(f"{principal} {Path(str(key) + '.pub').read_text()}")
        return path

    def check(self, signers=None, *extra):
        return run("verify", self.release, "--signers", signers or self.signers, *extra)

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


class Identity(Signing):
    """A release that is correctly signed and listed can still be the wrong release."""

    def test_a_consistent_release_passes_with_matching_expectations(self):
        self.sign()
        done = self.check(None, "--expect-revision", self.revision, "--expect-lock-sha256", self.lock)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("identity", done.stdout)

    def test_a_tampered_or_replaced_signature_is_refused(self):
        self.sign()
        sig = self.release / "release.sha256.sig"
        good = sig.read_bytes()
        damaged = bytearray(good)
        damaged[len(damaged) // 2] ^= 1
        sig.write_bytes(bytes(damaged))
        self.assertNotEqual(self.check().returncode, 0)
        sig.write_bytes(good[: len(good) // 2])
        self.assertNotEqual(self.check().returncode, 0)
        sig.write_bytes(b"")
        self.assertNotEqual(self.check().returncode, 0)
        sig.unlink()
        self.assertNotEqual(self.check().returncode, 0)

    def test_a_manifest_taken_from_another_release_is_refused(self):
        other = self.root / "other"
        self.build(other, revision="c" * 40)
        self.assertEqual(run("sign", other, "--key", self.key).returncode, 0)
        self.sign()
        for name in ("release.sha256", "release.sha256.sig"):
            (self.release / name).write_bytes((other / name).read_bytes())
        done = self.check()
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("missing, extra or changed", done.stderr)

    def test_a_signed_but_wrong_release_is_caught_by_what_the_verifier_expects(self):
        replacement = self.root / "replacement"
        self.build(replacement, revision="c" * 40, lock="d" * 64)
        self.assertEqual(run("sign", replacement, "--key", self.key).returncode, 0)
        shutil.rmtree(self.release)
        shutil.copytree(replacement, self.release)
        self.assertEqual(self.check().returncode, 0)
        self.assertNotEqual(self.check(None, "--expect-revision", self.revision).returncode, 0)
        self.assertNotEqual(self.check(None, "--expect-lock-sha256", self.lock).returncode, 0)
        wrong = "0" * 64
        self.assertNotEqual(self.check(None, "--expect-archive-sha256", wrong).returncode, 0)
        right = hashlib.sha256((self.release / "tool.tar.gz").read_bytes()).hexdigest()
        self.assertEqual(self.check(None, "--expect-archive-sha256", right).returncode, 0)

    def refused_after_signing(self, mutate, needle):
        self.rewrite(mutate)
        self.sign()
        done = self.check()
        self.assertNotEqual(done.returncode, 0)
        self.assertIn(needle, done.stderr)

    def test_provenance_that_names_the_wrong_artifact_is_refused(self):
        def swap(record):
            record["subjects"][0]["name"] = "another.tar.gz"
        self.refused_after_signing(swap, "not this release's archive")

    def test_provenance_with_a_wrong_digest_is_refused(self):
        def wrong(record):
            record["subjects"][0]["sha256"] = "0" * 64
        self.refused_after_signing(wrong, "does not match the digest")

    def test_provenance_from_a_modified_tree_or_with_no_revision_is_refused(self):
        def dirty(record):
            record["source"]["tracked_files_modified"] = "true"
        self.refused_after_signing(dirty, "modified tree")

    def test_a_sidecar_checksum_that_disagrees_is_refused(self):
        (self.release / "tool.tar.gz.sha256").write_text(f"{'0' * 64}  tool.tar.gz\n")
        self.sign()
        done = self.check()
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("sidecar", done.stderr)

    def test_a_release_with_no_provenance_or_an_unknown_format_is_refused(self):
        def unknown(record):
            record["format"] = "something-else"
        self.refused_after_signing(unknown, "unknown provenance format")

    def test_a_release_with_no_provenance_is_refused(self):
        for name in ("tool.provenance.json", "tool.provenance.json.sha256"):
            (self.release / name).unlink()
        self.sign()
        done = self.check()
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("no provenance", done.stderr)

    def test_stale_provenance_is_caught_against_a_checkout(self):
        repo = self.root / "repo"
        (repo / "integration").mkdir(parents=True)
        (repo / "Cargo.lock").write_text("# synthetic\n")
        lock = hashlib.sha256((repo / "Cargo.lock").read_bytes()).hexdigest()
        (repo / "integration/components.toml").write_text(
            f'[framework]\nrev = "{"f" * 40}"\n[scan]\nrev = "{"5" * 40}"\n[web]\nrev = "{"e" * 40}"\n')
        self.rewrite(lambda record: record["source"].update(cargo_lock_sha256=lock))
        self.sign()
        self.assertEqual(self.check(None, "--repo", repo).returncode, 0, self.check(None, "--repo", repo).stderr)
        (repo / "integration/components.toml").write_text(
            f'[framework]\nrev = "{"1" * 40}"\n[scan]\nrev = "{"5" * 40}"\n[web]\nrev = "{"e" * 40}"\n')
        done = self.check(None, "--repo", repo)
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("stale", done.stderr)
        (repo / "Cargo.lock").write_text("# changed\n")
        self.assertNotEqual(self.check(None, "--repo", repo).returncode, 0)


if __name__ == "__main__":
    unittest.main()
