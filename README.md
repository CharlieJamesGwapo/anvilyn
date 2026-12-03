# ANVILYN

**One Local Runtime. Every Agent. Controlled Capabilities.**

ANVILYN is local AI agent infrastructure written in Rust. It exposes bounded project inspection, reusable skill metadata, effective permission decisions and an invocation audit over Model Context Protocol (MCP).

Core functionality is free under the [MIT license](LICENSE). ANVILYN needs no AI API key, cloud account, subscription, hosted backend or external database. Your MCP client may have its own provider requirements.

This checkout is a v0.1.0 release candidate for community development. A prepared release workflow is not evidence of a published release or completed native client validation. See the [release checklist](docs/RELEASE_CHECKLIST.md).

## Guided project understanding

Run `anvilyn onboard --json` after selecting a real owner configuration, then `anvilyn client preview codex --json` for a mergeable entry. Onboard performs actual Doctor lifecycle/audit checks; preview validates configuration/policy without runtime startup or settings/audit writes. Other selectors cover Claude Code, Cursor, Gemini CLI and separate OpenCode V1/V2 schemas. Preview is not client connection evidence. Start with the [guided walkthrough](docs/ONBOARDING.md) and [synthetic project](examples/project-understanding/README.md); local commands and real protocol tests need no model account. Your chosen client controls provider data transfer.

## Select context for a task

`anvilyn context plan --task 'audit lifecycle' --max-files 4 --max-bytes 4096 --json` selects bounded local excerpts with original line ranges, selection reasons, sanitized-source hashes and explicit omission/truncation flags. `anvilyn context verify receipt.json --json` checks a saved full report against current sources and current policy. Both require a real configuration and context/search/read grants; private audit writes remain mandatory. Bare `context` and the MCP tool set retain their behavior. Start with the [context guide](docs/CONTEXT_PLANNING.md) for safe receipt storage, budgets, redaction limits and exit codes. No model account is needed.

## Build and try it

Install Rust through [rustup](https://rust-lang.org/tools/install/), then run from this source checkout:

```sh
cargo build --release --locked -p anvilyn-cli
cargo install --path crates/anvilyn-cli --locked
```

The build creates `target/release/anvilyn` (`anvilyn.exe` on Windows). Git is required for Git inspection and Git-based skill installation; other project tools work without Git when the root is not a Git repository.

In a project directory you own:

```sh
anvilyn init
anvilyn doctor
anvilyn onboard --json
anvilyn client preview codex --json
anvilyn --json inspect
anvilyn --json context
anvilyn skills list
anvilyn audit --limit 20
```

Connect a client by launching:

```sh
anvilyn --config /absolute/path/to/project/anvilyn.toml mcp
```

STDIO stdout carries protocol messages only. Diagnostics go to stderr. `start` and `mcp` both run the STDIO server until client EOF or a termination signal. There is no background daemon or network listener. See [installation](docs/INSTALLATION.md), [client examples](docs/AGENT_INTEGRATION.md), and [version-scoped client validation](docs/CLIENT_VALIDATION.md).

## Capabilities

| Area | Read-only MCP tools |
| --- | --- |
| Project | `project_inspect`, `project_tree`, `project_search`, `project_context` |
| Permissions | `capabilities_list`, `capabilities_inspect` |
| Skills | `skills_list`, `skills_validate` |
| Git | `git_inspect` |
| Audit | `audit_recent` |

Tools use typed schemas, centralized authorization, bounded inputs and structured errors. Project inspection recognizes Rust, Node.js, Python, Go, Java and Swift manifests, with additional common formats. Search is literal text, not a regular expression or command. The server also exposes a project context resource and a review prompt.

Skills support `SKILL.md` discovery, metadata validation, duplicate detection and metadata inspection. Owner-invoked CLI installation supports local directories and explicitly authorized, pinned HTTPS Git sources. Instructions and scripts remain untrusted and are never automatically executed. `skills updates` checks recorded installed files for local changes. `skills updates --source /absolute/source/skill-name` compares an owner-selected local source against the installed receipt and reports available changes without installing them. Neither mode fetches newer remote versions.

## Security model

The runtime has a fixed read-only capability ceiling. Project configuration can restrict it but cannot enable file writes, commits, shell execution or runtime network access. The owner-only skill installation command requires separate write consent, plus network consent for Git sources.

Project reads use directory capabilities, reject symbolic paths and traversal, enforce sensitive-name exclusions and limit traversal, file sizes and results. Audit metadata is written privately under `.anvilyn/`; read-only project tools therefore still require writable audit storage. Failed audit writes fail the operation closed.

ANVILYN is an application boundary, not a complete operating-system sandbox. The process retains the launching account's OS permissions. Hard links, secrets copied into ordinary source files, malicious same-user processes and client-side instruction following require additional controls. Exclusions and heuristic secret-line omission are not complete data loss prevention. Use an owner-controlled project root and client configuration. Read the [threat model and limits](docs/SECURITY.md) before connecting an agent to sensitive work.

## Commands

```text
anvilyn init
anvilyn start
anvilyn mcp
anvilyn doctor
anvilyn status
anvilyn inspect
anvilyn context
anvilyn skills list
anvilyn skills validate
anvilyn skills inspect NAME
anvilyn skills updates
anvilyn skills updates --source /absolute/source/skill-name
anvilyn skills install SOURCE --allow-write
anvilyn skills install HTTPS_URL --git --revision COMMIT --allow-write --allow-network
anvilyn audit --limit 20
anvilyn config show
```

Global options: `--config`, `--verbose`, `--json`, `--help`, `--version`. `status` initializes and reports the current command's runtime; it does not query another process. Configuration is strict TOML. See [the reference](docs/CONFIGURATION.md).

## Development

The workspace separates configuration/lifecycle, policy, context, skills, storage, audit, MCP and CLI hosting. See [architecture](docs/ARCHITECTURE.md), [contributing](CONTRIBUTING.md), the [implementation plan](IMPLEMENTATION_PLAN.md) and [task evidence](TASKS.md).

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
```

[Workflow architecture](docs/WORKFLOW_STRUCTURE.md) separates source validation, strict dependency security, native downloaded-artifact execution and gated candidate preparation. Hosted CI passed on Linux, macOS and Windows, and actual downloaded Linux/Windows candidates passed native execution on the recorded source revision. The [native validation report](https://github.com/CharlieJamesGwapo/anvilyn/blob/main/ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md) records exact runs, hashes and limitations. [Local release validation](docs/RELEASE_VALIDATION.md) provides shared candidate packaging and opt-in extracted-binary acceptance checks. Installed Codex, Claude Code and OpenCode connections have version-scoped evidence; no universal client compatibility or performance claim is made.

## Community and funding

See the [code of conduct](CODE_OF_CONDUCT.md), [security reporting policy](SECURITY.md), [roadmap](ROADMAP.md) and [changelog](CHANGELOG.md). Sponsorship is voluntary; all essential functionality remains free. Funding configuration stays inactive until a maintainer supplies a real account.

## Milestone 8C native acceptance

Milestone 8C adds protected Windows audit ACLs, retained-handle revalidation, adversarial tests, MSRV jobs and read-only maintainer readiness tooling. Source has been pushed with owner approval; actual Linux/Windows downloaded-binary acceptance, three-platform CI and native MSRV checks passed on the revision in the validation report. Historical hosted results apply only to their recorded revisions.

Read the [8C validation report](ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md), [Windows security policy](docs/WINDOWS_AUDIT_SECURITY.md), [threat model](THREAT_MODEL.md), [maintainer responsibilities](MAINTAINERS.md) and [Open-Source Excellence Roadmap](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md). The roadmap inventories existing capabilities and prioritizes P0–P4 proposals; advanced orchestration, network tools, plugins and licensing changes are not implemented by this continuation.


## Understand permissions before connecting a client

```sh
anvilyn security inspect
anvilyn --json security explain project_inspect
anvilyn --json security explain write_file
```

These commands explain the actual configured capability gate without running a tool or creating audit state. Unknown operations remain denied; an allowed capability still needs resource validation and mandatory runtime audit. Start with the [tested no-model tutorial](examples/security-inspector/README.md) and [CLI reference](docs/CLI_REFERENCE.md).

The [next-generation release plan](ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md) inventories current features, prioritizes P0–P4 improvements and records a measured local baseline. Workflow/SDK/provider/network/approval expansions remain staged proposals.

## Diagnose local readiness

Run `anvilyn doctor --json` for PASS/WARN/FAIL findings with safe explanations and remedies. Doctor checks actual configuration, policy and runtime/audit startup/shutdown; optional Git discovery never executes the candidate. It preserves the existing initialization fields and failure codes, and does not probe a remote client or advisory service. As before, it creates private audit state and appends lifecycle records. Start with the [tested offline walkthrough](examples/doctor/README.md) and [Doctor guide](docs/DOCTOR.md).

The structured Doctor and bounded simulation passed native Linux/Windows and hosted macOS execution at the P1.3 revision. Each acceptance result remains tied to its recorded source.

For a nonexecuting capability check, try the [bounded policy simulation walkthrough](examples/policy-simulation/README.md): `anvilyn policy simulate workflow.json --json`. It requires a real owner configuration and does not execute operations, grant permissions or initialize audit state. The P1.1/P1.2 implementation passed native Linux/Windows and hosted macOS checks atc38cb76; see ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md for exact evidence and open release gates.

## Maintainer readiness

P1.4 closes two technical notice-text gaps using verified source-equivalent upstream files and a strict raw-text integrity gate. Human legal/distribution review remains pending. Use the [decision worksheet](docs/MAINTAINER_DECISIONS.md), [read-only readiness checker](docs/MAINTAINER_READINESS.md) and [P1.4 validation report](ANVILYN_P1_4_MAINTAINER_READINESS_REPORT.md). Private reporting and branch controls remain unresolved; no repository settings were changed. This preparation is separate from public-release approval.

P1.5 maintainer preparation adds a [handoff procedure](docs/MAINTAINER_HANDOFF.md) and [client acceptance procedure](docs/CLIENT_TESTING.md). Actual client/version/OS observations are separate from native server tests and public-release approval; see ANVILYN_P1_5_CLIENT_MAINTAINER_ACCEPTANCE_REPORT.md.

## Audit health and owner-controlled recovery

`anvilyn audit health --json` inspects existing private audit records without creating storage or appending events. If a corrupt/full log blocks work, explicit hash-bound `audit recover --archive LABEL --expect-sha256 HASH --allow-write` preserves every original byte in new private evidence before starting a fresh active log. No automatic cleanup or permission repair occurs. Review the [operational guide and failure limits](docs/CLI_REFERENCE.md#p18-audit-health-and-owner-recovery) before using recovery; stop agent sessions and retain all snapshots/intent receipts. Actual native acceptance is source-bound in the P1.8 report.

P1.9 adds privacy-preserving offline verification of explicitly selected active audit history and recovery snapshots (`audit verify --active --archive LABEL --json`). It reuses private store permissions and bounded locks, never repairs/deletes or grants access, and reports metadata validity separately from local raw preservation. See CLI reference P1.9 and the source-bound P1.9 acceptance report; no authenticity/completeness or public-release approval is implied.
