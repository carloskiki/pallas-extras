# Milestone 4 — Cryptography and project close-out

The final milestone brings together the UPLC interpreter, the immutable chain database, and the Cardano networking components. The close-out package records what passed, the outstanding findings, and how reviewers can reproduce the results. [M4 reviewer documentation](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4.md)

### A. Removal of `cryptoxide` from production dependencies

**Acceptance criteria.** The locked normal workspace dependency tree must exclude `cryptoxide`. The original criterion also calls for its removal from the lockfile and crate manifests.

**Evidence.** `cargo tree --workspace --target all -e normal --locked` shows no `cryptoxide` on any target. No crate manifest declares it directly. The root lockfile retains `cryptoxide 0.5.3` through `ed25519-bip32 0.4.2`, which the BIP32 crate uses for reference tests and comparison benchmarks. The lockfile criterion remains open. [Cargo tree diff](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4/cargo-tree-crypto.diff) · [Verification commands](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4.md#dependency-verification)

### B. RustCrypto usage and dependency versions

**Acceptance criteria.** The locked tree must show exact RustCrypto versions, and the workspace manifest must centralize and document the cryptography dependencies.

**Evidence.** The normal tree includes `blake2 0.11.0-rc.6`, `sha2 0.11.0`, `sha3 0.12.0`, and `k256 0.14.0`. The workspace manifest groups shared cryptography dependencies, while several declarations remain in member manifests. The reviewer guide identifies their locations and exact resolutions. [Workspace manifest](https://github.com/carloskiki/pallas-extras/blob/36223948c581ccff178f6439b8af245e81d361e5/Cargo.toml) · [Dependency versions](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4.md#dependency-verification)

### C. Workspace tests and functional verification

**Acceptance criteria.** The full locked workspace suite must pass in CI, with commands for local reproduction.

**Evidence.** The test workflow passed locked workspace tests, doctests, and platform tests on the reviewed commit `36223948c581ccff178f6439b8af245e81d361e5`. The scheduled nightly job reported 905 UPLC conformance cases passed, zero failed, and 99 ignored. All 85 Plutus validation tests passed. [Test workflow](https://github.com/carloskiki/pallas-extras/actions/runs/32678987927) · [Nightly job](https://github.com/carloskiki/pallas-extras/actions/runs/34691380865/job/103547125327) · [Reproduction commands](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4.md#workspace-tests-and-ci)

### D. Security and quality checks

**Acceptance criteria.** The security scans must return no high or critical advisories, and workspace lints and tests must pass in CI.

**Evidence.** The existing CI quality workflow passed formatting and Clippy. A separate strict local Clippy run on Rust 1.100.0 reported one lint error. `cargo audit` reported two vulnerabilities without assigned CVSS scores, and `cargo deny check` failed its advisory and license checks. The security criterion remains open. [Quality workflow](https://github.com/carloskiki/pallas-extras/actions/runs/32678987948) · [Audit report](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4/cargo-audit.json) · [Security checks](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4.md#security-checks)

### E. Project close-out report, video, and reviewer documentation

**Acceptance criteria.** The handoff includes the project close-out PDF, the three-minute video, and a reviewer guide with commands, pinned versions, commit hashes, and artifact checksums.

**Evidence.** The report and video show the UPLC interpreter evaluating a SHA-256 fixture, the database reader finding 59 outputs above one billion ADA in the mainnet sample, and the network components storing and verifying 20,000 blocks at the simulated tip. Both show the locked Cargo tree and summarize the CI and security results. The reviewer guide includes video timestamps and SHA-256 checksums. [Project Close-out Report](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4/PCR-v1.0.0.pdf) · [Project Close-out Video](https://raw.githubusercontent.com/carloskiki/pallas-extras/main/reviewing/PCV-v1.0.0.mp4) · [Handoff artifacts and checksums](https://github.com/carloskiki/pallas-extras/blob/main/reviewing/M4.md#close-out-artifacts)
