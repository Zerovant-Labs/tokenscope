#!/usr/bin/env python3
"""Package a local TokenScope binary, license and verified demo-program fixtures.

Beside the archive it writes two generated evidence files, each with a checksum sidecar: a
CycloneDX SBOM of the locked dependency graph and a build provenance record. Both are unsigned.
Neither is an attestation, and neither inspects the shipped binary. Verify them independently.
"""

import argparse
import gzip
import hashlib
import io
import json
import os
import platform
import re
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path


PROGRAMS = (
    "demo_escrow_corrected.so",
    "demo_escrow_vulnerable.so",
    "demo_forwarder.so",
    "demo_hook.so",
)
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
SPDX_EXPRESSION = re.compile(r"^[A-Za-z0-9.+\-]+( (AND|OR|WITH) [A-Za-z0-9.+\-]+| \(|\))*$")
CI_VARIABLES = (
    "GITHUB_REPOSITORY",
    "GITHUB_WORKFLOW",
    "GITHUB_RUN_ID",
    "GITHUB_RUN_ATTEMPT",
    "GITHUB_SHA",
    "GITHUB_REF",
    "RUNNER_OS",
    "RUNNER_ARCH",
)


def add_member(archive, name, data, mode):
    info = tarfile.TarInfo(f"tokenscope/{name}")
    info.size = len(data)
    info.mode = mode
    archive.addfile(info, io.BytesIO(data))


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def run(command, cwd, check=True):
    """Run a tool and return its output. A missing tool stops the packaging with a clear error."""
    try:
        return subprocess.run(command, cwd=cwd, check=check, capture_output=True, text=True)
    except OSError as error:
        if not check:
            # Optional tools (git, cargo-build-sbf) are recorded as unknown or unavailable.
            return subprocess.CompletedProcess(command, 127, "", str(error))
        raise SystemExit(f"cannot run `{command[0]}` for supply-chain evidence: {error}")
    except subprocess.CalledProcessError as error:
        detail = (error.stderr or "").strip().splitlines()[:1]
        raise SystemExit(f"`{' '.join(command[:2])}` failed for supply-chain evidence: {detail}")


def closure(nodes, starts, kinds):
    """Package ids reachable from `starts` along dependency edges of the given kinds."""
    seen, stack = set(), list(starts)
    while stack:
        package = stack.pop()
        if package in seen:
            continue
        seen.add(package)
        stack.extend(
            dep["pkg"]
            for dep in nodes[package]["deps"]
            if any(kind["kind"] in kinds for kind in dep["dep_kinds"])
        )
    return seen


def locked_graph(repository):
    """Read Cargo.lock directly. Reject a dependency that is not pinned to an exact source."""
    lock = tomllib.loads((repository / "Cargo.lock").read_text(encoding="utf-8"))
    packages = {}
    for package in lock["package"]:
        source = package.get("source")
        if source is not None and source != CRATES_IO:
            if not re.fullmatch(r"git\+https://[^#?]+(\?[^#]*)?#[0-9a-f]{40}", source):
                raise SystemExit(f"dependency is not pinned to a registry or a full git revision: {package['name']} {source}")
        if source == CRATES_IO and not package.get("checksum"):
            raise SystemExit(f"registry dependency has no locked checksum: {package['name']} {package['version']}")
        packages[(package["name"], package["version"], source)] = package.get("checksum")
    return packages


def component_licenses(raw):
    if not raw:
        return None
    if SPDX_EXPRESSION.match(raw):
        return [{"expression": raw}]
    return [{"license": {"name": raw}}]


def build_sbom(repository, lock_sha256, revision):
    """CycloneDX SBOM of tokenscope-cli's locked graph for the host platform. Deterministic."""
    host = next(
        line.split(":", 1)[1].strip()
        for line in run(["rustc", "-vV"], repository).stdout.splitlines()
        if line.startswith("host:")
    )
    metadata = json.loads(
        run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host], repository).stdout
    )
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    root = next(i for i, p in packages.items() if p["name"] == "tokenscope-cli" and p["source"] is None)
    runtime = closure(nodes, [root], {None})
    included = closure(nodes, [root], {None, "build"})
    locked = locked_graph(repository)

    def purl(package):
        return f"pkg:cargo/{package['name']}@{package['version']}"

    refs, taken = {}, set()
    for package_id in sorted(included, key=lambda i: (packages[i]["name"], packages[i]["version"], str(packages[i]["source"]))):
        package = packages[package_id]
        ref = purl(package)
        if ref in taken:
            ref = f"{ref}?source={package['source']}"
        taken.add(ref)
        refs[package_id] = ref

    components = []
    for package_id in included - {root}:
        package = packages[package_id]
        source = package["source"]
        checksum = locked.get((package["name"], package["version"], source))
        properties = [
            {"name": "tokenscope:role", "value": "runtime" if package_id in runtime else "build-time"},
            {"name": "tokenscope:source", "value": "workspace" if source is None else source.split("#")[0].split("?")[0]},
        ]
        component = {
            "type": "library",
            "bom-ref": refs[package_id],
            "name": package["name"],
            "version": package["version"],
            "purl": purl(package),
            "scope": "required" if package_id in runtime else "excluded",
            "properties": properties,
        }
        licenses = component_licenses(package.get("license"))
        if licenses:
            component["licenses"] = licenses
        else:
            properties.append({"name": "tokenscope:license-declared", "value": "none"})
        if checksum:
            component["hashes"] = [{"alg": "SHA-256", "content": checksum}]
        if source and source.startswith("git+"):
            component["externalReferences"] = [{"type": "vcs", "url": source.split("#")[0].split("?")[0].removeprefix("git+")}]
            properties.append({"name": "tokenscope:git-revision", "value": source.split("#")[1]})
        components.append(component)

    dependencies = [
        {
            "ref": refs[package_id],
            "dependsOn": sorted(
                refs[dep["pkg"]]
                for dep in nodes[package_id]["deps"]
                if dep["pkg"] in included and any(kind["kind"] in {None, "build"} for kind in dep["dep_kinds"])
            ),
        }
        for package_id in included
    ]
    root_package = packages[root]
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "bom-ref": refs[root],
                "name": "tokenscope",
                "version": root_package["version"],
                "purl": purl(root_package),
            },
            "properties": [
                {"name": "tokenscope:cargo-lock-sha256", "value": lock_sha256},
                {"name": "tokenscope:source-revision", "value": revision or "unknown"},
                {"name": "tokenscope:platform-filter", "value": host},
                {
                    "name": "tokenscope:scope-note",
                    "value": "Locked dependency graph of tokenscope-cli for the platform filter. It is generated from Cargo.lock and cargo metadata and is not an inspection of the shipped binary. Components marked excluded are build-time only.",
                },
            ],
        },
        "components": sorted(components, key=lambda c: c["bom-ref"]),
        "dependencies": sorted(dependencies, key=lambda d: d["ref"]),
    }


def git_state(repository):
    revision = run(["git", "rev-parse", "HEAD"], repository, check=False)
    if revision.returncode != 0:
        return "unknown", "unknown"
    clean = run(["git", "diff", "--quiet", "HEAD"], repository, check=False).returncode == 0
    return revision.stdout.strip(), "false" if clean else "true"


def build_provenance(repository, archive, sbom, binary, inputs, lock_sha256, revision, dirty):
    manifest = tomllib.loads((repository / "integration/components.toml").read_text(encoding="utf-8"))
    recorded = manifest["product"]["cargo_lock_sha256"]
    if recorded != lock_sha256:
        raise SystemExit(f"Cargo.lock differs from the digest in integration/components.toml: {lock_sha256} != {recorded}")
    rustc = [
        line for line in run(["rustc", "-vV"], repository).stdout.splitlines()
        if line.split(":")[0] in {"release", "host", "commit-hash"}
    ]
    builder_tool = run(["cargo-build-sbf", "--version"], repository, check=False)
    sbf = builder_tool.stdout.splitlines()[0] if builder_tool.returncode == 0 and builder_tool.stdout else "unavailable"
    return {
        "format": "tokenscope-build-provenance/1",
        "level": "generated, unsigned",
        "attestation": None,
        "statement": "Recorded by the packaging script from the build environment. No third party verified it and nothing signs it.",
        "subjects": [
            {"name": archive[0], "sha256": archive[1]},
            {"name": sbom[0], "sha256": sbom[1]},
        ],
        "source": {
            "git_revision": revision,
            "tracked_files_modified": dirty,
            "cargo_lock_sha256": lock_sha256,
            "cargo_lock_matches_manifest": True,
            "components": {
                "framework": manifest["framework"]["rev"],
                "scan": manifest["scan"]["rev"],
                "web": manifest["web"]["rev"],
                "web_bundle_sha256": manifest["web"]["bundle_sha256"],
                "fixtures_manifest_sha256": manifest["fixtures"]["manifest_sha256"],
            },
            "git_dependencies_pinned_to_full_revisions": True,
        },
        "inputs": {name: sha256_bytes(data) for name, data in inputs},
        "builder": {
            "platform": platform.platform(),
            "machine": platform.machine(),
            "python": platform.python_version(),
            "rustc": rustc,
            "cargo": run(["cargo", "--version"], repository).stdout.strip(),
            "cargo_build_sbf": sbf,
            "ci": {name: os.environ[name] for name in CI_VARIABLES if name in os.environ},
        },
        "build": {"binary": binary, "locked_build": "declared by the workflow; not verified by this record"},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--program-dir", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()

    repository = Path(__file__).resolve().parent.parent
    manifest = repository / "integration/fixtures/SHA256SUMS"
    pinned = {name: digest for digest, name in map(str.split, manifest.read_text().splitlines())}
    binary_name = "tokenscope.exe" if platform.system() == "Windows" else "tokenscope"
    inputs = [
        (binary_name, args.binary, 0o755),
        ("LICENSE", repository / "LICENSE", 0o644),
        *((f"programs/{name}", args.program_dir / name, 0o644) for name in PROGRAMS),
    ]
    for _, source, _ in inputs:
        if not source.is_file() or source.stat().st_size == 0:
            parser.error(f"missing or empty release input: {source}")

    args.out.mkdir(parents=True, exist_ok=True)
    base = f"tokenscope-{platform.system().lower()}-{platform.machine().lower()}"
    filename = f"{base}.tar.gz"
    sbom_name = f"{base}.sbom.cdx.json"
    provenance_name = f"{base}.provenance.json"
    outputs = [filename, sbom_name, provenance_name]
    outputs += [f"{name}.sha256" for name in list(outputs)]
    if any((args.out / name).exists() for name in outputs):
        parser.error(f"release output already exists in {args.out}")

    with tempfile.TemporaryDirectory(dir=args.out) as temp:
        staging = Path(temp)
        path = staging / filename
        contents, member_digests = [], []
        with path.open("wb") as raw:
            with gzip.GzipFile(fileobj=raw, mode="wb", filename="", mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode="w|") as archive:
                    for name, source, mode in inputs:
                        data = source.read_bytes()
                        digest = sha256_bytes(data)
                        if name.startswith("programs/") and digest != pinned[source.name]:
                            parser.error(f"fixture differs from the pinned SHA-256: {source}")
                        contents.append(f"{digest}  {name}\n")
                        member_digests.append((name, data))
                        add_member(archive, name, data, mode)
                    add_member(archive, "SHA256SUMS", "".join(contents).encode(), 0o644)
        archive_digest = sha256_bytes(path.read_bytes())

        lock_sha256 = sha256_bytes((repository / "Cargo.lock").read_bytes())
        revision, dirty = git_state(repository)
        sbom_bytes = (json.dumps(build_sbom(repository, lock_sha256, revision), indent=2, sort_keys=True) + "\n").encode()
        sbom_digest = sha256_bytes(sbom_bytes)
        provenance = build_provenance(
            repository,
            (filename, archive_digest),
            (sbom_name, sbom_digest),
            binary_name,
            member_digests,
            lock_sha256,
            revision,
            dirty,
        )
        provenance_bytes = (json.dumps(provenance, indent=2, sort_keys=True) + "\n").encode()

        (staging / sbom_name).write_bytes(sbom_bytes)
        (staging / provenance_name).write_bytes(provenance_bytes)
        for name, digest in (
            (filename, archive_digest),
            (sbom_name, sbom_digest),
            (provenance_name, sha256_bytes(provenance_bytes)),
        ):
            (staging / f"{name}.sha256").write_text(f"{digest}  {name}\n", encoding="utf-8")
        for name in outputs:
            (staging / name).replace(args.out / name)
    print(args.out / filename)


if __name__ == "__main__":
    main()
