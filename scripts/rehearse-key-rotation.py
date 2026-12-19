#!/usr/bin/env python3
"""Rehearse release-signing key rotation and revocation with throwaway keys. Needs ssh-keygen. Standard library.

    python3 scripts/rehearse-key-rotation.py

Creates two disposable Ed25519 keys in a temporary directory and a small synthetic release directory (not a release), then walks the
procedure in docs/release-signer-onboarding.md with scripts/sign-release.py and checks each outcome:

  1  key A is the only listed signer; a release signed by A verifies
  2  overlap: key B is added to the signers; A's release and a release signed by B both verify
  3  rotation: A is removed from the signers; B's release verifies and A's release is refused
  4  revocation: B is put on the revocation list while still listed; B's release is refused
  5  tamper: a changed file in a correctly signed release is refused
  6  an empty signers list verifies nothing

Everything is deleted afterwards and the repository's own signers and revocation files are never read or changed. This rehearses the
tooling, not a key ceremony: no production key exists, and a development key is not a release signer. Exit 0 all outcomes as expected.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

SIGN = Path(__file__).resolve().parent / "sign-release.py"


def run(*args):
    p = subprocess.run([sys.executable, "-B", str(SIGN), *args], capture_output=True, text=True)
    return p.returncode, (p.stdout + p.stderr).strip()


def keygen(path):
    subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "rehearsal", "-f", str(path)], check=True)
    return Path(str(path) + ".pub").read_text().strip()


def release(directory, key, text):
    directory.mkdir()
    (directory / "tokenscope-synthetic.tar.gz").write_text(text)
    code, out = run("sign", str(directory), "--key", str(key))
    assert code == 0, out


def main():
    problems = []

    def expect(label, got, want_ok):
        # The synthetic release has no provenance record, so the later identity check is expected to stop it; what is rehearsed is
        # the signature and file-list stage, which prints "verified: signed by ..." only when both pass.
        signature_ok = "verified: signed by" in got[1]
        ok = signature_ok == want_ok
        print(f"{'ok  ' if ok else 'FAIL'} {label}: signature {'accepted' if signature_ok else 'refused'}" + ("" if ok else f" ({got[1][-120:]})"))
        if not ok:
            problems.append(label)

    with tempfile.TemporaryDirectory() as t:
        t = Path(t)
        pub_a, pub_b = keygen(t / "a"), keygen(t / "b")
        signers, revoked = t / "signers", t / "revoked"
        revoked.write_text("# none\n")
        line = lambda who, pub: f"{who}@rehearsal.invalid {pub}\n"
        release(t / "rel-a", t / "a", "synthetic release signed by A")
        release(t / "rel-b", t / "b", "synthetic release signed by B")
        v = lambda d: run("verify", str(d), "--signers", str(signers), "--revoked", str(revoked))

        signers.write_text(line("a", pub_a))
        expect("1 only A listed: A's release", v(t / "rel-a"), True)
        expect("1 only A listed: B's release", v(t / "rel-b"), False)
        signers.write_text(line("a", pub_a) + line("b", pub_b))
        expect("2 overlap: A's release", v(t / "rel-a"), True)
        expect("2 overlap: B's release", v(t / "rel-b"), True)
        signers.write_text(line("b", pub_b))
        expect("3 A rotated out: B's release", v(t / "rel-b"), True)
        expect("3 A rotated out: A's release", v(t / "rel-a"), False)
        signers.write_text(line("a", pub_a) + line("b", pub_b))
        revoked.write_text("# lost key\n" + pub_b.rsplit(" ", 1)[0] + "\n")
        expect("4 B revoked while still listed: B's release", v(t / "rel-b"), False)
        expect("4 B revoked: A's release still verifies", v(t / "rel-a"), True)
        revoked.write_text("# none\n")
        (t / "rel-a" / "tokenscope-synthetic.tar.gz").write_text("changed after signing")
        expect("5 tampered file in A's release", v(t / "rel-a"), False)
        signers.write_text("# empty\n")
        expect("6 empty signers list", v(t / "rel-b"), False)
    print("rehearsal passed: every outcome was as the procedure says" if not problems else f"rehearsal FAILED: {problems}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
