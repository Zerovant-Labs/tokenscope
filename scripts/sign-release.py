#!/usr/bin/env python3
"""Sign and verify a release directory with a maintainer's SSH key (R15).

    sign-release.py sign <directory> --key <private key or agent public key>
    sign-release.py verify <directory> [--signers <allowed signers file>]

`sign` writes `release.sha256`, covering every other file in the directory, so archives, SBOMs and
provenance are all bound, and signs it (`release.sha256.sig`). `verify` checks the signature against
the maintainers listed in `integration/release-signers` and then every file, and refuses a missing,
extra or changed one. Signing happens offline and publishes nothing to any log. A signature says a
listed maintainer approved these bytes; it is not a build attestation.
"""

import argparse
import hashlib
from pathlib import Path
import subprocess
import sys

NAMESPACE = "tokenscope-release"
MANIFEST = "release.sha256"
SIGNATURE = MANIFEST + ".sig"
SIGNERS = Path(__file__).resolve().parents[1] / "integration/release-signers"


def listing(directory):
    lines = []
    for path in sorted(directory.iterdir()):
        if path.name in (MANIFEST, SIGNATURE):
            continue
        if path.is_symlink() or not path.is_file():
            sys.exit(f"not a regular file: {path.name}")
        lines.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n")
    if not lines:
        sys.exit("nothing to sign")
    return "".join(lines).encode()


def sign(directory, key):
    manifest = directory / MANIFEST
    if manifest.exists() or (directory / SIGNATURE).exists():
        sys.exit("already signed; a published release is never re-signed")
    manifest.write_bytes(listing(directory))
    done = subprocess.run(["ssh-keygen", "-q", "-Y", "sign", "-f", str(key), "-n", NAMESPACE, str(manifest)])
    if done.returncode or not (directory / SIGNATURE).exists():
        manifest.unlink()
        sys.exit("signing failed; nothing was signed")


def verify(directory, signers):
    entries = [line for line in signers.read_text().splitlines() if line.strip() and not line.startswith("#")]
    if not entries:
        sys.exit(f"no maintainer key is listed in {signers}; nothing can be verified")
    manifest = (directory / MANIFEST).read_bytes()
    for principal in (line.split()[0] for line in entries):
        done = subprocess.run(
            ["ssh-keygen", "-Y", "verify", "-f", str(signers), "-I", principal, "-n", NAMESPACE,
             "-s", str(directory / SIGNATURE)], input=manifest, capture_output=True)
        if done.returncode == 0:
            break
    else:
        sys.exit("signature does not verify against any listed maintainer")
    if listing(directory) != manifest:
        sys.exit("a file is missing, extra or changed")
    print(f"verified: signed by {principal}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("action", choices=("sign", "verify"))
    parser.add_argument("directory", type=Path)
    parser.add_argument("--key", type=Path)
    parser.add_argument("--signers", type=Path, default=SIGNERS)
    args = parser.parse_args()
    if args.action == "sign":
        if not args.key:
            parser.error("sign needs --key")
        sign(args.directory, args.key)
    else:
        verify(args.directory, args.signers)


if __name__ == "__main__":
    main()
