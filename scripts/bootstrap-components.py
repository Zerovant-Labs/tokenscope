#!/usr/bin/env python3
"""Fetch pinned TokenScope sources and verify product build inputs."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]
STAGING = ROOT / "target" / "components"
INTEGRATION = ROOT / "integration"
PROGRAM_DIR = ROOT / "target" / "sbf-programs"
VENDORED_WEB = INTEGRATION / "web" / "web.html"


def run(*args, cwd=ROOT, env=None):
    subprocess.run(args, cwd=cwd, env=env, check=True)


def git_read(checkout, *args):
    return subprocess.check_output(["git", *args], cwd=checkout, text=True).strip()


def sha256(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def verify_digest(path, expected):
    if not re.fullmatch(r"[0-9a-f]{64}", expected) or sha256(path) != expected:
        raise ValueError(f"{path} differs from the pinned SHA-256")


def check_checkout(path, revision):
    if git_read(path, "rev-parse", "HEAD") != revision:
        raise ValueError(f"{path} differs from its pinned revision")
    if git_read(path, "status", "--porcelain", "--untracked-files=no"):
        raise ValueError(f"{path} has local changes")


def checkout(name, record):
    expected_url = f"https://github.com/Zerovant-Labs/tokenscope-{name}.git"
    revision = record["rev"]
    if record["url"] != expected_url or not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError(f"invalid {name} source pin")
    supplied = os.environ.get("TOKENSCOPE_COMPONENT_DIR")
    if supplied:
        # Extracted from a digest-pinned snapshot by use-snapshot.py: no Git metadata.
        path = Path(supplied) / name
        if (path / "REVISION").read_text().strip() != revision:
            raise ValueError(f"the supplied {name} source is not the pinned revision")
        # Tests read samples from the staging path; builds use the copy outside the checkout.
        staged = STAGING / name / revision
        if not staged.exists():
            staged.parent.mkdir(parents=True, exist_ok=True)
            staged.symlink_to(path, target_is_directory=True)
        return path
    path = STAGING / name / revision
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=path.parent) as short_lived:
            candidate = Path(short_lived) / "checkout"
            candidate.mkdir()
            run("git", "init", "--quiet", cwd=candidate)
            run("git", "fetch", "--quiet", "--depth=1", expected_url, revision, cwd=candidate)
            run("git", "checkout", "--quiet", "--detach", "FETCH_HEAD", cwd=candidate)
            check_checkout(candidate, revision)
            try:
                candidate.rename(path)
            except OSError:
                if not path.is_dir():
                    raise
    check_checkout(path, revision)
    return path


def verify_metadata(manifest):
    if manifest["manifest_version"] != 1:
        raise ValueError("unsupported component manifest version")
    lock = ROOT / "Cargo.lock"
    verify_digest(lock, manifest["product"]["cargo_lock_sha256"])
    with lock.open("rb") as file:
        packages = tomllib.load(file)["package"]
    sources = {}
    for package in packages:
        name = package["name"]
        if not name.startswith("tokenscope-"):
            continue
        if name in sources:
            raise ValueError(f"duplicate Cargo package: {name}")
        sources[name] = package.get("source")

    for name, source in sources.items():
        if name in {"tokenscope-cli", "tokenscope-tui"}:
            if source is not None:
                raise ValueError(f"{name} must resolve to the product workspace")
            continue
        pin = manifest["scan" if name == "tokenscope-scan" else "framework"]
        if source != f'git+{pin["url"]}?rev={pin["rev"]}#{pin["rev"]}':
            raise ValueError(f"{name} differs from its Cargo source pin")

    verify_digest(VENDORED_WEB, manifest["web"]["bundle_sha256"])
    web_sum = VENDORED_WEB.with_name("SHA256SUMS")
    expected_web_sum = f'{manifest["web"]["bundle_sha256"]}  web.html\n'
    if web_sum.read_text() != expected_web_sum:
        raise ValueError(f"{web_sum} differs from the Web bundle pin")
    for name, expected in fixture_manifests(manifest):
        verify_digest(INTEGRATION / "fixtures" / name, expected)


def fixture_manifests(manifest):
    fixtures = manifest["fixtures"]
    return [
        ("SHA256SUMS", fixtures["manifest_sha256"]),
        ("anchor-darwin-arm64.SHA256SUMS", fixtures["anchor_darwin_manifest_sha256"]),
        ("anchor-linux-x86_64.SHA256SUMS", fixtures["anchor_linux_manifest_sha256"]),
    ]


def framework_source(manifest):
    if manifest["fixtures"]["rev"] != manifest["framework"]["rev"]:
        raise ValueError("Framework code and fixtures must use the same revision")
    source = checkout("framework", manifest["framework"])
    for name, expected in fixture_manifests(manifest):
        verify_digest(source / "fixtures" / name, expected)
    return source


def install_inputs(source):
    inputs = ("fixtures/corpus", "fixtures/scenarios", "examples/generic-sbf")
    if (source / ".git").exists():
        files = git_read(source, "ls-files", "--", *inputs).splitlines()
    else:
        files = sorted(
            path.relative_to(source).as_posix()
            for directory in inputs for path in (source / directory).rglob("*") if path.is_file())
    for relative in files:
        data = (source / relative).read_bytes()
        destination = ROOT / relative
        if not destination.resolve().is_relative_to(ROOT):
            raise ValueError(f"{destination} is outside the product checkout")
        destination.parent.mkdir(parents=True, exist_ok=True)
        try:
            with destination.open("xb") as output:
                output.write(data)
        except FileExistsError:
            if destination.is_symlink() or destination.read_bytes() != data:
                raise ValueError(f"{destination} differs from the pinned Framework input")


def build_fixtures(source):
    run(
        str(source / "scripts" / "build-programs.sh"),
        cwd=source,
        env={**os.environ, "TOKENSCOPE_PROGRAM_DIR": str(PROGRAM_DIR)},
    )
    run("python3", str(source / "scripts" / "verify-programs.py"), str(PROGRAM_DIR), cwd=source)
    install_inputs(source)


def rebuild_web(manifest):
    supplied = os.environ.get("TOKENSCOPE_COMPONENT_DIR")
    if supplied and (Path(supplied) / "web" / "REVISION").read_text().strip() != manifest["web"]["rev"]:
        # The vendored bundle's digest is still checked; rebuilding it is private verification.
        print("::notice::Web source for this pin is not public here; rebuild runs privately")
        return
    source = checkout("web", manifest["web"])
    run("node", "scripts/build.mjs", cwd=source)
    verify_digest(source / "dist" / "web.html", manifest["web"]["bundle_sha256"])
    if (source / "dist" / "SHA256SUMS").read_bytes() != VENDORED_WEB.with_name("SHA256SUMS").read_bytes():
        raise ValueError("rebuilt Web checksum manifest differs from the vendored one")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--fixtures", action="store_true", help="build only the Framework fixtures")
    modes.add_argument("--framework-source", action="store_true", help="print the verified Framework checkout path")
    modes.add_argument("--verify-metadata", action="store_true", help="verify the local lock and asset digests")
    args = parser.parse_args()

    try:
        with (INTEGRATION / "components.toml").open("rb") as file:
            manifest = tomllib.load(file)
        verify_metadata(manifest)
        if args.verify_metadata:
            return
        source = framework_source(manifest)
        if args.framework_source:
            print(source)
            return
        build_fixtures(source)
        if not args.fixtures:
            rebuild_web(manifest)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"TokenScope bootstrap failed: {error}\n")


if __name__ == "__main__":
    main()
