#!/usr/bin/env python3
"""Sign and verify a release directory with a maintainer's SSH key (R15).

    sign-release.py sign <directory> --key <private key or agent public key>
    sign-release.py verify <directory> [--signers FILE] [--revoked FILE] [--expect-revision SHA] [--expect-lock-sha256 HEX]
                           [--expect-archive-sha256 HEX] [--repo CHECKOUT]

`sign` writes `release.sha256`, covering every other file in the directory, so archives, SBOMs and
provenance are all bound, and signs it (`release.sha256.sig`). `verify` checks the signature against
the maintainers listed in `integration/release-signers` and then every file, and refuses a missing,
extra or changed one. Signing happens offline and publishes nothing to any log. A signature says a
listed maintainer approved these bytes; it is not a build attestation.

After the signature and the file list, `verify` checks the release's identity: every provenance record
must name exactly its own archive and SBOM with their real digests, any `.sha256` sidecar must agree,
and the provenance must say it was built from an unmodified tree with a lock file that matched the
manifest. `--expect-*` compare the provenance with values the verifier obtained separately (a wrong
revision, lock file or archive digest is refused; the version is checked by running the binary). `--repo CHECKOUT` takes the expected
revision, lock-file digest and component pins from a checkout and refuses provenance recorded for
different ones, which is how a stale record is caught. The record carries no time, so staleness is
a mismatch with what is current, never an age. An agent running this is a check, not an independent verification.
"""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

NAMESPACE = "tokenscope-release"
MANIFEST = "release.sha256"
SIGNATURE = MANIFEST + ".sig"
SIGNERS = Path(__file__).resolve().parents[1] / "integration/release-signers"
REVOKED = Path(__file__).resolve().parents[1] / "integration/release-revoked"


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


def verify(directory, signers, revoked=None):
    entries = [line for line in signers.read_text().splitlines() if line.strip() and not line.startswith("#")]
    if not entries:
        sys.exit(f"no maintainer key is listed in {signers}; nothing can be verified")
    manifest = (directory / MANIFEST).read_bytes()
    # A revoked public key (one per line, OpenSSH public key format) never verifies, even while it is still listed as a signer.
    revocations = ["-r", str(revoked)] if revoked and revoked.exists() and any(
        l.strip() and not l.startswith("#") for l in revoked.read_text().splitlines()) else []
    for principal in (line.split()[0] for line in entries):
        done = subprocess.run(
            ["ssh-keygen", "-Y", "verify", "-f", str(signers), "-I", principal, "-n", NAMESPACE,
             "-s", str(directory / SIGNATURE), *revocations], input=manifest, capture_output=True)
        if done.returncode == 0:
            break
    else:
        sys.exit("signature does not verify against any listed maintainer")
    if listing(directory) != manifest:
        sys.exit("a file is missing, extra or changed")
    print(f"verified: signed by {principal}")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def identity(directory, expect, repo=None):
    """Return the list of identity problems; empty means the provenance and files agree."""
    problems = []
    records = sorted(directory.glob("*.provenance.json"))
    if not records:
        return ["no provenance record in the release"]
    wanted = dict(expect)
    pins = None
    if repo is not None:
        lock = repo / "Cargo.lock"
        wanted.setdefault("lock", sha(lock))
        head = subprocess.run(["git", "-C", str(repo), "rev-parse", "HEAD"], capture_output=True, text=True)
        if head.returncode == 0:
            wanted.setdefault("revision", head.stdout.strip())
        pins = tomllib.loads((repo / "integration/components.toml").read_text())
    for record in records:
        base = record.name[: -len(".provenance.json")]
        label = base
        try:
            prov = json.loads(record.read_text())
        except ValueError:
            problems.append(f"{label}: provenance is not valid JSON")
            continue
        if prov.get("format") != "tokenscope-build-provenance/1":
            problems.append(f"{label}: unknown provenance format")
            continue
        if prov.get("level") != "generated, unsigned" or prov.get("attestation") is not None:
            problems.append(f"{label}: provenance claims a level this check does not understand")
        archive, sbom = directory / f"{base}.tar.gz", directory / f"{base}.sbom.cdx.json"
        for needed in (archive, sbom):
            if not needed.is_file():
                problems.append(f"{label}: {needed.name} is missing")
        subjects = {item.get("name"): item.get("sha256") for item in prov.get("subjects", [])}
        if set(subjects) != {archive.name, sbom.name}:
            problems.append(f"{label}: provenance names {sorted(map(str, subjects))}, not this release's archive and SBOM")
        for needed in (archive, sbom):
            if needed.is_file() and subjects.get(needed.name) != sha(needed):
                problems.append(f"{label}: {needed.name} does not match the digest in the provenance")
        for side in directory.glob(f"{base}.*.sha256"):
            target = directory / side.name[: -len(".sha256")]
            recorded = side.read_text().split()[:1]
            if not target.is_file() or recorded != [sha(target)]:
                problems.append(f"{label}: sidecar {side.name} disagrees with {target.name}")
        source = prov.get("source", {})
        if not re.fullmatch(r"[0-9a-f]{40}", str(source.get("git_revision", ""))):
            problems.append(f"{label}: provenance has no full source revision")
        if source.get("tracked_files_modified") != "false":
            problems.append(f"{label}: built from a modified tree")
        if source.get("cargo_lock_matches_manifest") is not True:
            problems.append(f"{label}: lock file did not match the manifest when built")
        if "revision" in wanted and source.get("git_revision") != wanted["revision"]:
            problems.append(f"{label}: built from {source.get('git_revision')}, expected {wanted['revision']}")
        if "lock" in wanted and source.get("cargo_lock_sha256") != wanted["lock"]:
            problems.append(f"{label}: lock file digest differs from the expected one (stale or substituted provenance)")
        if "archive" in wanted and archive.is_file() and sha(archive) != wanted["archive"]:
            problems.append(f"{label}: archive digest is not the one expected")
        if pins is not None:
            recorded = source.get("components", {})
            for name in ("framework", "scan", "web"):
                if recorded.get(name) != pins[name]["rev"]:
                    problems.append(f"{label}: provenance records {name} {recorded.get(name)}, the checkout pins {pins[name]['rev']} (stale)")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("action", choices=("sign", "verify"))
    parser.add_argument("directory", type=Path)
    parser.add_argument("--key", type=Path)
    parser.add_argument("--signers", type=Path, default=SIGNERS)
    parser.add_argument("--revoked", type=Path, default=REVOKED, help="public keys that must never verify (default integration/release-revoked)")
    parser.add_argument("--expect-revision")
    parser.add_argument("--expect-lock-sha256")
    parser.add_argument("--expect-archive-sha256")
    parser.add_argument("--repo", type=Path, help="a checkout whose pins and lock file the provenance must match")
    args = parser.parse_args()
    if args.action == "sign":
        if not args.key:
            parser.error("sign needs --key")
        sign(args.directory, args.key)
    else:
        verify(args.directory, args.signers, args.revoked)
        expect = {k: v for k, v in (("revision", args.expect_revision), ("lock", args.expect_lock_sha256),
                                    ("archive", args.expect_archive_sha256)) if v}
        problems = identity(args.directory, expect, args.repo)
        if problems:
            sys.exit("identity check failed:\n  " + "\n  ".join(problems))
        print("identity: provenance, archive and SBOM agree")


if __name__ == "__main__":
    main()
