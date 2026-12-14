#!/usr/bin/env python3
"""Export the approved public sources and locked Cargo dependencies, without history."""

import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]
PRODUCT_PATHS = (
    "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rustfmt.toml",
    "LICENSE", "README.md", "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md",
    "FORMAT.md", "Dockerfile", ".dockerignore", ".cargo", "crates",
    "integration", "docs", "scripts",
)


def output(*args, cwd=ROOT):
    return subprocess.check_output(args, cwd=cwd)


def export_tree(repository, revision, destination, paths=()):
    """Read committed regular files only; never export Git config or credentials."""
    data = output("git", "archive", "--format=tar", revision, "--", *paths, cwd=repository)
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        for member in archive:
            relative = Path(member.name)
            if relative.is_absolute() or ".." in relative.parts:
                raise ValueError(f"invalid archive path: {member.name}")
            if member.isdir():
                continue
            if not member.isfile():
                raise ValueError(f"unsupported source file: {member.name}")
            target = destination / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(archive.extractfile(member).read())
            target.chmod(0o755 if member.mode & 0o111 else 0o644)


def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def package(out):
    subprocess.run(["python3", "scripts/bootstrap-components.py", "--verify-metadata"],
                   cwd=ROOT, check=True)
    manifest = tomllib.loads((ROOT / "integration/components.toml").read_text())
    policy = tomllib.loads((ROOT / "integration/evaluation-sources.toml").read_text())
    if policy["policy_version"] != 1:
        raise ValueError("unsupported public source policy")
    for name in ("framework", "scan", "web"):
        if manifest[name]["rev"] != policy[name]["rev"]:
            raise ValueError(f"{name} revision is not approved for public export")
    # Product inputs must be exactly the reviewed commit, including this exporter.
    subprocess.run(["git", "diff", "--exit-code", "HEAD", "--", *PRODUCT_PATHS],
                   cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    revision = output("git", "rev-parse", "HEAD").decode().strip()
    filename = f"tokenscope-evaluation-source-{revision}.tar.gz"
    out.mkdir(parents=True, exist_ok=True)
    if any((out / name).exists() for name in (filename, filename + ".sha256")):
        raise ValueError("evaluation archive already exists")

    with tempfile.TemporaryDirectory(prefix="tokenscope-evaluation-") as temp:
        staging = Path(temp)
        source = staging / "tokenscope-evaluation"
        source.mkdir()
        export_tree(ROOT, revision, source, PRODUCT_PATHS)
        for name in ("framework", "scan", "web"):
            pin = manifest[name]
            url = f"https://github.com/Zerovant-Labs/tokenscope-{name}.git"
            if pin["url"] != url:
                raise ValueError(f"unapproved {name} URL")
            checkout = staging / name
            checkout.mkdir()
            subprocess.run(["git", "init", "--quiet"], cwd=checkout, check=True)
            subprocess.run([
                "git", "-c", "credential.helper=", "-c", "core.askPass=",
                "fetch", "--quiet", "--depth=1", url, pin["rev"],
            ], cwd=checkout, check=True)
            export_tree(checkout, pin["rev"], source / "component-sources" / name)

        config = output("cargo", "vendor", "--locked", "--versioned-dirs", "vendor", cwd=source)
        with (source / ".cargo/config.toml").open("ab") as file:
            file.write(b"\n" + config)
        metadata = json.loads(output(
            "cargo", "metadata", "--format-version=1", "--frozen", cwd=source))
        inventory = []
        for package_info in metadata["packages"]:
            item = {key: package_info.get(key) for key in
                    ("name", "version", "source", "license", "license_file")}
            if item["license_file"]:
                path = Path(item["license_file"])
                if not path.is_absolute():
                    path = Path(package_info["manifest_path"]).parent / path
                item["license_file"] = str(path.relative_to(source))
            inventory.append(item)
        provenance = {
            "format_version": 1, "product_revision": revision,
            "cargo_lock_sha256": digest(source / "Cargo.lock"),
            "components": {name: manifest[name] for name in ("framework", "scan", "web")},
            "cargo_packages": sorted(inventory, key=lambda p: (p["name"], p["version"])),
        }
        (source / "EVALUATION-PROVENANCE.json").write_text(
            json.dumps(provenance, indent=2, sort_keys=True) + "\n")
        (source / "EVALUATION.md").write_text(
            "# Public evaluation source candidate\n\n"
            "Build from this directory with Rust 1.99.0 installed:\n\n"
            "```sh\ncargo build --frozen -p tokenscope-cli\n"
            "target/debug/tokenscope --version\n```\n\n"
            "Cargo dependencies are vendored without changing the product lockfile.\n"
            "No private credentials or dependency network access are needed to compile.\n"
            "A C toolchain is required; Rust/system tool installation is separate.\n"
            "The embedded UI works offline. RPC operations require a reachable RPC.\n"
            "SBF fixture builds and the complete development suite require the separately\n"
            "documented SBF tools and inputs; no fixture binaries are included here.\n"
            "The Dockerfile verifies the canonical Git-based build and requires public\n"
            "network access; it does not use this bundle's Cargo source replacement.\n"
            "Canonical component trees are recorded under component-sources.\n"
            "Keep LICENSE, upstream licenses/notices and all vendored source notices.\n"
            "See docs/distribution-policy.md for the publication and visibility gates.\n"
        )
        files = sorted(path for path in source.rglob("*") if path.is_file())
        sums = "".join(f"{digest(path)}  {path.relative_to(source)}\n" for path in files)
        (source / "SHA256SUMS").write_text(sums)
        archive_path = staging / filename
        with archive_path.open("wb") as raw:
            with gzip.GzipFile(fileobj=raw, mode="wb", filename="", mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode="w|") as archive:
                    for path in sorted(source.rglob("*")):
                        if path.is_symlink():
                            raise ValueError(f"source symlink is not supported: {path}")
                        if path.is_file():
                            info = tarfile.TarInfo(str(path.relative_to(staging)))
                            info.size = path.stat().st_size
                            info.mode = 0o755 if os.access(path, os.X_OK) else 0o644
                            with path.open("rb") as file:
                                archive.addfile(info, file)
        checksum = digest(archive_path)
        archive_path.replace(out / filename)
        (out / (filename + ".sha256")).write_text(f"{checksum}  {filename}\n")
    print(out / filename)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    try:
        package(args.out.resolve())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Evaluation export failed: {error}\n")


if __name__ == "__main__":
    main()
