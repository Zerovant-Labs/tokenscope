#!/usr/bin/env python3
"""cargo audit with the bounded, expiring exceptions. See docs/dependency-review.md."""

import datetime
import os
import subprocess
import tomllib

# Bounded development exceptions. See docs/dependency-review.md.
# Neither applies on or after the expiry date (UTC).
EXPIRES = datetime.date(2027, 3, 15)
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
# Reviewed path to crypto-bigint: version, checksum and every package that depends on it.
REVIEWED = {
    "crypto-bigint": (
        "0.5.5",
        "0dc92fb57ca44df6db8059111ab3af99a63d5d0f8375d9972e319a379c6bab76",
        {"elliptic-curve"},
    ),
    "ecdsa": (
        "0.16.9",
        "ee27f32b5c5292967d2d4a9d7f1e0b0aed2c15daded5a60300e4abb9d8020bca",
        {"k256"},
    ),
    "elliptic-curve": (
        "0.13.8",
        "b5e6043086bf7973472e0c7dff2142ea0b680d30e18d9cc40f267efbf222bd47",
        {"ecdsa", "k256"},
    ),
    "k256": (
        "0.13.4",
        "f6e3919bbaa2945715f0bb6d3934a173d1e9a59ac23767fbaaef277265a7411b",
        {"solana-secp256k1-recover"},
    ),
}

with open("rust-toolchain.toml", "rb") as config:
    toolchain = tomllib.load(config)["toolchain"]["channel"]
with open("Cargo.lock", "rb") as lock:
    packages = tomllib.load(lock).get("package", [])


def entries(name):
    return [package for package in packages if package["name"] == name]


def users(name):
    return {
        package["name"]
        for package in packages
        if any(edge.split()[0] == name for edge in package.get("dependencies", []))
    }


rustc = subprocess.check_output(["rustc", "-vV"], text=True)
compiler_overrides = (
    "RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTC_BOOTSTRAP",
    "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS",
    "CARGO_BUILD_RUSTC", "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
)
current = datetime.datetime.now(datetime.timezone.utc).date() < EXPIRES
reviewed_toolchain = toolchain == "1.99.0" and "release: 1.99.0" in rustc.splitlines()
dalek = [(package["version"], package.get("source")) for package in entries("curve25519-dalek")]
bigint_path = all(
    [(p["version"], p.get("source"), p.get("checksum")) for p in entries(name)]
    == [(version, REGISTRY, checksum)]
    and users(name) == dependents
    for name, (version, checksum, dependents) in REVIEWED.items()
)

audit = ["cargo", "audit"]
if (
    current
    and reviewed_toolchain
    and dalek == [("4.1.3", REGISTRY)]
    and not any(os.environ.get(name) for name in compiler_overrides)
):
    print("::notice::RUSTSEC-2026-0620 exception for Dalek 4.1.3 on Rust 1.99.0 stable", flush=True)
    audit.extend(["--ignore", "RUSTSEC-2026-0620"])
if current and reviewed_toolchain and bigint_path:
    print("::notice::RUSTSEC-2026-0387 exception for crypto-bigint 0.5.5 through k256", flush=True)
    audit.extend(["--ignore", "RUSTSEC-2026-0387"])
raise SystemExit(subprocess.call(audit))
