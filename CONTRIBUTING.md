# Contributing to ANVILYN

ANVILYN's core stays free and provider-independent. Contributions should preserve local operation, read-only defaults and enforcement at operation boundaries.

## Getting started

Use the toolchain pinned in `rust-toolchain.toml`. The official source repository is [CharlieJamesGwapo/anvilyn](https://github.com/CharlieJamesGwapo/anvilyn). Build with `cargo build --locked -p anvilyn-cli` and read `docs/ARCHITECTURE.md` before changing crate interfaces.

Create a branch for one coherent change. Add an isolated temporary-directory regression test for each behavioral fix, especially policy, parsing, traversal, audit failure and shutdown. Never use personal repositories, production credentials or external network services as test fixtures. Installed skills must not execute code during discovery or validation.

Run the following before submitting:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
```

Update the relevant guide and changelog when behavior changes. Preserve `Cargo.lock`. Justify new dependencies and verify their license, Rust version requirement and feature selection. Keep logging off STDIO stdout.

## Review expectations

Describe the concrete before/after behavior, tests actually run and remaining limits. Keep tool schemas and client-facing errors consistent. A capability must not bypass central authorization or invocation audit. An owner-supplied configuration file is policy input, not permission to exceed the runtime ceiling.

Do not silently broaden exclusions, enable network behavior or add mutations. Future mutation proposals need a separate owner approval design enforced at the actual write/execute boundary. Do not remove useful files or audit history as part of unrelated cleanup.

Use the bug and feature templates for public issues once a repository is published. Report suspected vulnerabilities privately following `SECURITY.md`; do not put exploit details or secrets in a public issue.

## Platform and security checks

Also run `cargo check --workspace --all-targets --all-features --locked`, the standard-library suite `python3 -m unittest discover -s scripts/tests -v`, and Actionlint when changing workflows. The declared Rust floor is 1.89: run `cargo +1.89.0 check --workspace --all-targets --all-features --locked` and `cargo +1.89.0 test --workspace --locked`. Local macOS and actual hosted Ubuntu/Windows MSRV checks/tests passed on the revision in the 8C report; rerun for subsequent source changes.

Application crates forbid unsafe code. Only `anvilyn-windows-security` isolates documented Windows FFI, with owned handles/allocations and a safe facade. Changes require SDK contract review and native Windows adversarial tests, not just cross-compilation. Run `cargo test -p anvilyn-windows-security` and `cargo test -p anvilyn-storage --test windows_acl` on Windows. Privilege-unavailable fixture errors are explicit failures labeled `UNAVAILABLE`, never passed assertions. Do not weaken an ACL or remove a test to make CI green.

See [Windows audit security](docs/WINDOWS_AUDIT_SECURITY.md), [threat model](THREAT_MODEL.md) and the [expansion roadmap](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md). Root licensing remains MIT; additional licensing, DCO or CLA requirements are proposals requiring human review.

## Notice and maintainer evidence

Dependency updates require fresh locked metadata and `python3 scripts/check_notices.py --metadata metadata.json`. The gate requires exact package coverage, actual referenced raw text/digests and zero explicit gaps; preserve upstream bytes, including CRLF. Never replace a missing notice with a generic template or claim legal approval from green CI. Review supplemental provenance and target-distribution obligations in [LICENSE_REVIEW.md](docs/LICENSE_REVIEW.md). Maintainer onboarding, accountable people and approval evidence belong in [MAINTAINER_DECISIONS.md](docs/MAINTAINER_DECISIONS.md); pending roles are not assigned by contributing a patch.

For client verification changes, use [CLIENT_TESTING.md](docs/CLIENT_TESTING.md). The optional metadata relay must never retain arbitrary protocol arguments/content/IDs/errors or overwrite evidence. Run its tests against a real built ANVILYN binary. Installed clients, model-selected flows and native server protocol tests are separate acceptance scopes.
