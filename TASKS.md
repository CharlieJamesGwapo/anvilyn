# ANVILYN build tasks

- [x] M1 Foundation: workspace, CLI, strict configuration and tests
- [x] M2 Runtime lifecycle and health
- [x] M3 rmcp STDIO tools, resources, prompts and protocol tests
- [x] M4 Central security policy and attack tests
- [x] M5 Bounded context, manifests, tree, search and Git
- [x] M6 Skill discovery, validation, installation and update detection
- [x] M7 Audit persistence, redaction and query
- [x] M8 Documentation, CI and release preparation

## Evidence and decisions
- Initial inspection: empty directory except empty work/ and outputs/; no existing Git repository or test infrastructure; rustc/cargo absent from PATH and conventional installation paths.
- Toolchain installation is project-local under work/toolchain, without modifying shell profiles.
- User supplied complete architecture and ordered milestones, and explicitly requested immediate execution; no additional design approval gate imposed.


## Final local verification (2026-12-03, Asia/Manila)

- `cargo fmt --all -- --check` — passed.
- `cargo check --workspace --locked` — passed.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` — passed.
- `cargo test --workspace --locked` — passed, 85 tests, zero failures/ignored.
- `cargo check --workspace --all-targets --locked --target x86_64-unknown-linux-gnu` — passed (compilation only).
- `cargo check --workspace --all-targets --locked --target x86_64-pc-windows-gnu` — passed (compilation only).
- Real binary STDIO tests cover legacy and current MCP flows, discovery/invocation/validation/denial, resources/prompts, malformed/oversized frames, EOF and both termination signals.
- Full milestone reports, source paths, architecture decisions, failures fixed and limitations: docs/DEVELOPMENT_LOG.md.

## Remaining public-release gates

- Run hosted native Linux/macOS/Windows CI on the selected revision.
- Test actual agent clients and record their versions; supplied examples remain unverified.
- Configure a real remote repository, private security reporting and community contacts.
- Review dependency notices/licenses, external security assurance and signing expectations.
- Obtain explicit approval before pushing, tagging, publishing or deploying.

Milestone8 means release preparation is implemented; it does not mean public release or external acceptance is complete.

- Release build: `cargo build --release --locked -p anvilyn-cli` — passed on macOS arm64.
- Native optimized binary smoke: version/doctor/inspect/context and both MCP protocol flows with denial, synthetic-secret exclusion and EOF — passed.
- Workflow semantic lint: `work/release-tools/actionlint -color` — passed locally.
- Local documentation links, example JSON, example configuration inspection/context and example skill validation — passed.
- Final source-update addition: `skills updates --source PATH` reports newer local source content without applying it; included in the final 85-test suite.
