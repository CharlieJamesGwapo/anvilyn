# Contributing to ANVILYN

ANVILYN's core stays free and provider-independent. Contributions should preserve local operation, read-only defaults and enforcement at operation boundaries.

## Getting started

Use the toolchain pinned in `rust-toolchain.toml`. Clone or obtain the source from the maintainer's actual repository; this checkout does not invent a public remote. Build with `cargo build --locked -p anvilyn-cli` and read `docs/ARCHITECTURE.md` before changing crate interfaces.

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
