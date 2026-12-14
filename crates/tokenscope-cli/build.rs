//! Verify the embedded Web bundle and record the product build lock.

use std::{fs, path::PathBuf};

use sha2::{Digest, Sha256};

fn main() {
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let lock = root.join("Cargo.lock");
    let web = root.join("integration/web/web.html");
    let checksum = root.join("integration/web/SHA256SUMS");
    for input in [&lock, &web, &checksum] {
        println!("cargo:rerun-if-changed={}", input.display());
    }

    let lock_sha = Sha256::digest(fs::read(lock).expect("product Cargo.lock"));
    println!("cargo:rustc-env=TOKENSCOPE_BUILD_LOCK_SHA256={lock_sha:x}");

    let web_sha = Sha256::digest(fs::read(web).expect("vendored Web bundle"));
    let expected = fs::read_to_string(checksum).expect("vendored Web checksum");
    assert_eq!(
        expected,
        format!("{web_sha:x}  web.html\n"),
        "vendored Web bundle does not match its pinned checksum"
    );
}
