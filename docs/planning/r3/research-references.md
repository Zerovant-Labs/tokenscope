# Research register

Accessed 2026-12-19 during planning. Versions below are captured inputs or proposed qualification profiles. No runtime compatibility, feature activation, commercial permission or external verification is assumed. Preserve a full resolved artifact digest and license record at adoption. Use local lockfiles and actual observed runtime behavior over rolling documentation.

| Official source | Revision or profile | Finding and consequence |
|---|---|---|
| [Transaction pipeline](https://solana.com/docs/core/transactions/transaction-pipeline), [versioned transactions](https://solana.com/docs/core/transactions/versioned-transactions) | Solana legacy and v0 | Separate validation and commit effects, address-table resolution and capability-specific comparison |
| [RPC](https://solana.com/docs/rpc/http/getmultipleaccounts) | getMultipleAccounts | Maximum 100 keys per request. Multi-batch state must retain distinct observation contexts |
| [Agave releases](https://github.com/anza-xyz/agave/releases) | v4.4.2, v4.5.1 | Separate local reference profiles. Capture actual feature flags and binary hashes |
| [Mollusk](https://github.com/anza-xyz/mollusk) | 0.16.2 in F executor Cargo.toml | Register tracing is gated. Preserve fast path, measure actual coverage availability |
| [LiteSVM releases](https://github.com/LiteSVM/litesvm/releases), [API](https://docs.rs/litesvm/latest/litesvm/struct.LiteSVM.html) | 0.15.2 proposed, Apache-2.0 upstream | Explicit capability and effective configuration probe in isolated worker. Rolling API docs do not certify selected tag |
| [Anchor](https://www.anchor-lang.com/docs/basics/idl), [native Rust](https://solana.com/developers/docs/programs/rust/program-structure) | legacy 0.29-style, 0.30+ explicit, local Anchor 1.2.2 | Distinguish declared discriminators from manual opcode layouts |
| [Pinocchio](https://github.com/anza-xyz/pinocchio), [Codama](https://github.com/codama-idl/codama) | upstream interface docs at access, no linked dependency | Account-centric native profile and bounded root/program tree mapping. Pinocchio declares Apache-2.0 |
| [Extensions](https://solana.com/docs/tokens/extensions), [Token-2022](https://github.com/solana-program/token-2022/releases) | 3.1.2 interface baseline, isolated program 12.0.0 with interface 4.0.0 and official rust-legacy client 0.21.0 proposed | Re-extract inventory and compatibility from each actual version. No old pairwise count transfer |
| [Proof availability](https://github.com/solana-program/token-2022/issues/657), [historical feature change](https://solana.com/uk/news/post-mortem-june-25-2025) | profile dependent | Use controlled supported route and separate unavailable evidence. Do not infer current cluster status |
| [Verifiable builds](https://solana.com/docs/programs/verified-builds), [tool releases](https://github.com/solana-foundation/solana-verifiable-build/releases) | solana-verify 0.4.15 | Local build matching is separate from uploading or publishing attestations |
| [Kani](https://github.com/model-checking/kani/releases), [harness reference](https://github.com/model-checking/kani/blob/main/docs/src/reference/attributes.md) | 0.67.0 | Bind exact harness inputs and assumptions. Preserve proof limits |
| [llama.cpp](https://github.com/ggml-org/llama.cpp/releases), [Qwen](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/main) | b13491, Q4_K_M, model card Apache-2.0 | Local opt-in testing with separately acquired and digest-pinned model. No redistribution bundled |
| [Kamino](https://github.com/Kamino-Finance/klend/blob/master/LICENSE) | upstream license at access, Business Source License 1.1 | Lending vocabulary only. No implementation import |
| [Orca](https://github.com/orca-so/whirlpools/blob/main/LICENSE) | upstream project terms at access | CLMM research only. Require version-specific rights review |
| [Pyth](https://github.com/pyth-network/pyth-crosschain/blob/main/LICENSE) | upstream license at access | Oracle vocabulary only. No licensed feed or production asset |
| [Squads](https://github.com/squads-protocol/v4) | v4, AGPL-3.0 with component exceptions | Model threshold concepts independently. No code reuse |

The owned fixture releases in [security packs](security-packs.md) are the chosen reference versions. No third-party protocol deployment is selected as an assessment target. Review detached runtime, model, tool, SBF and transitive licenses before adoption. Public repositories carry Apache-2.0 license files. The Web npm package is private. Neither fact grants separate evidence or asset distribution rights.
