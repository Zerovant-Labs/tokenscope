#!/usr/bin/env python3
"""Package a local TokenScope binary, license and verified demo-program fixtures."""

import argparse
import gzip
import hashlib
import io
import platform
import tarfile
import tempfile
from pathlib import Path


PROGRAMS = (
    "demo_escrow_corrected.so",
    "demo_escrow_vulnerable.so",
    "demo_forwarder.so",
    "demo_hook.so",
)


def add_member(archive, name, data, mode):
    info = tarfile.TarInfo(f"tokenscope/{name}")
    info.size = len(data)
    info.mode = mode
    archive.addfile(info, io.BytesIO(data))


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
    filename = f"tokenscope-{platform.system().lower()}-{platform.machine().lower()}.tar.gz"
    checksum = f"{filename}.sha256"
    if any((args.out / name).exists() for name in (filename, checksum)):
        parser.error(f"release output already exists in {args.out}")

    with tempfile.TemporaryDirectory(dir=args.out) as temp:
        staging = Path(temp)
        path = staging / filename
        contents = []
        with path.open("wb") as raw:
            with gzip.GzipFile(fileobj=raw, mode="wb", filename="", mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode="w|") as archive:
                    for name, source, mode in inputs:
                        data = source.read_bytes()
                        digest = hashlib.sha256(data).hexdigest()
                        if name.startswith("programs/") and digest != pinned[source.name]:
                            parser.error(f"fixture differs from the pinned SHA-256: {source}")
                        contents.append(f"{digest}  {name}\n")
                        add_member(archive, name, data, mode)
                    add_member(archive, "SHA256SUMS", "".join(contents).encode(), 0o644)
        with path.open("rb") as archive:
            digest = hashlib.file_digest(archive, "sha256").hexdigest()
        (staging / checksum).write_text(f"{digest}  {filename}\n", encoding="utf-8")
        path.replace(args.out / filename)
        (staging / checksum).replace(args.out / checksum)
    print(args.out / filename)


if __name__ == "__main__":
    main()
