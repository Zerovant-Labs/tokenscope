# TokenScope repository layout

| Repository | Canonical source |
| --- | --- |
| [TokenScope product](https://github.com/Zerovant-Labs/tokenscope) | CLI, TUI, HTTP service, composed integration and release |
| [TokenScope Framework](https://github.com/Zerovant-Labs/tokenscope-framework) | Nine Rust libraries, six local fixture ELFs' source, the Anchor demo, examples and fuzz workspace |
| [TokenScope Scan](https://github.com/Zerovant-Labs/tokenscope-scan) | Scanner library, API reference and tests |
| [TokenScope Web](https://github.com/Zerovant-Labs/tokenscope-web) | Browser UI, deterministic build, and HTTP contract tests |

The [component manifest](../integration/components.toml) records the exact
Framework, Scan and Web revisions, the fixture manifests, and the product
lockfile digest. Scan and the product use the same Framework Git source and
revision. The product depends on Scan and embeds a verified copy of the
generated Web HTML. The [HTTP contract](http-contract.md) defines the interface
between the product and Web.

## Clean checkout

Install the [pinned build tools](toolchain.md), Python 3.11 or later, and
Node.js 22 or later. From the product checkout:

```sh
python3 scripts/bootstrap-components.py
cargo build --locked -p tokenscope-cli
cargo test --workspace --locked
```

The bootstrap fetches source revisions into `target/components/`, verifies
the vendored metadata, builds the six local fixtures under
`target/sbf-programs/`, and rebuilds Web to confirm the embedded bytes. The
build needs access to the public component repositories and Rust package
sources. CLI builds use the vendored Web bundle and serve it without fetching
Web at runtime. Cargo resolves Rust components through the pinned Git
dependencies.

The bootstrap materializes the pinned example specs under
`examples/generic-sbf/` and seed inputs under `fixtures/` so the established
example paths and default working corpus continue to work. These generated
copies are outside Git. The bootstrap preserves user-created corpus entries
and stops if a pinned file at one of its destinations has changed. Edit
canonical fixture and example files in Framework.

Use `./scripts/build-programs.sh` as the fixture-only bootstrap. Set
`TOKENSCOPE_PROGRAM_DIR` when running the product against an explicitly
installed fixture directory. Use `scripts/run-live-demo.sh` for the separate,
local Anchor example. The release package contains the two escrow flavors,
hook and forwarder. The share-ledger and Anchor inputs are used in
development and CI.

See the [source ownership ledger](migration-inventory.tsv) and
[migration status](migration-status.md) for the cutover evidence.
