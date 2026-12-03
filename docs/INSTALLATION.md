# Installation and operation

## Requirements

- Rust via [rustup](https://rust-lang.org/tools/install/) and the platform's normal Rust linker/build prerequisites.
- The source checkout, including `Cargo.lock`. The pinned build toolchain is in `rust-toolchain.toml`.
- Git when using Git inspection or Git skill import. ANVILYN does not require an AI provider key.

The workspace declares Rust 1.89 as its language/dependency floor and pins a newer tested stable toolchain for this checkout. Local macOS and hosted Ubuntu/Windows workspace/all-target checks and tests passed on Rust1.89.0. Native workspace counts are91 on Unix and87 on Windows for the accepted revision; consult the milestone report for exact scope.

## Build from the source checkout

```sh
cargo build --release --locked -p anvilyn-cli
cargo install --path crates/anvilyn-cli --locked
```

The first command creates `target/release/anvilyn` on Unix-like platforms or `target/release/anvilyn.exe` on Windows. `cargo install` places the binary in Cargo's bin directory. Add that directory to PATH using rustup's platform instructions, or give the executable's absolute path to your MCP client.

The source repository is [CharlieJamesGwapo/anvilyn](https://github.com/CharlieJamesGwapo/anvilyn). No package-registry publication or signed binary distribution is implied here. If you receive a future binary archive, verify its source revision and SHA-256 digest through the actual maintainer's distribution channel. Build-artifact checksums alone do not establish publisher authenticity.

## Initialize an owner-controlled project

In the project directory:

```sh
anvilyn init
anvilyn --config ./anvilyn.toml doctor
anvilyn --config ./anvilyn.toml --json inspect
anvilyn --config ./anvilyn.toml --json context
```

Initialization must not overwrite an existing configuration. Inspect the generated file before connecting a client. Keep the configuration above or at the intended root because it cannot broaden authority outside its own directory.

Runtime commands create/open private local audit state under `<project>/.anvilyn/`. On Unix, insecure existing audit permissions are refused; use an owner-approved permission correction or choose a correctly protected root. The 8C Windows implementation supplies protected owner-only DACLs and refuses legacy/insecure stores without repair; the recorded native Windows runner passed enforcement tests. Read [Windows audit security](WINDOWS_AUDIT_SECURITY.md) before migration. Stop runtimes and preserve history; this milestone supplies no automatic repair or deletion command.

## Run

```sh
anvilyn --config /absolute/project/anvilyn.toml start
anvilyn --config /absolute/project/anvilyn.toml mcp
```

Both `start` and `mcp` launch the same STDIO runtime. MCP stdout is reserved for protocol traffic; diagnostics use stderr. The client normally owns and stops its server process. SIGINT/Ctrl-C and platform termination handling belong to the CLI host; see the actual process-level test evidence before claiming behavior on a platform.

`doctor` checks configuration, policy and audit initialization; it does not probe the Git executable or validate another AI client's settings. `status` starts a fresh runtime and reports its health, then exits. Neither command queries a persistent daemon.

## Skills

```sh
anvilyn skills list
anvilyn skills validate
anvilyn skills inspect example-skill
anvilyn skills updates
anvilyn skills updates --source /absolute/source/example-skill
anvilyn skills install /absolute/source/example-skill --allow-write
```

A source directory must contain a valid root `SKILL.md`; for local installation its directory name must match the frontmatter name. Existing destinations are refused. Review untrusted content before asking an agent to use it. The write flag authorizes copying, not script execution.

`updates --source` reads only the explicitly selected local source through the same bounded snapshot checks as installation. It compares changed, added and removed files against the installation receipt, reports whether an update is available, and leaves the installation untouched. Without `--source`, the command reports drift in the installed files. Neither mode performs a network request.

Pinned Git imports require both owner opt-ins:

```sh
anvilyn skills install https://example.org/owner/repository.git --git --revision FULL_40_HEX_COMMIT --allow-write --allow-network
```

Replace the URL and revision with a source you reviewed; the shown values are placeholders. Git sources must provide a skill at their selected repository root. ANVILYN does not automatically advance pins or execute imported scripts. Temporary Git repositories may be retained; do not assume an automatic deletion policy. Inspect and remove generated temporary data only through an explicit owner-approved cleanup process.

## Troubleshooting

Use `--help`, subcommand `--help`, `--verbose` and `--json` for diagnostics. Malformed configuration, denied paths and unavailable/full audit storage are errors, not reasons to relax the policy. Git worktrees, configuration includes and custom helper/filter setups may be rejected. Read the structured error code and check `docs/SECURITY.md` before changing configuration.

## Offline builds, upgrades and uninstall

Fetch the locked dependencies/toolchain components in a prepared trusted environment before an offline build: `cargo fetch --locked`, then `cargo build --release --locked --offline -p anvilyn-cli`. Missing cached dependencies cause failure; this is not a shipped vendor bundle. Native tests, toolchain installation and source acquisition may still need network access.

Before upgrading, stop client-owned runtimes and preserve owner-approved configuration/audit backups, review the source revision/changelog and Windows migration limits, rebuild and rerun doctor. Existing audit history is not automatically migrated or removed. For an actual Cargo installation, `cargo uninstall anvilyn-cli` removes that installed binary; source-built binaries and client launch entries are owner-managed. Do not remove personal configs, credentials or audit history as automatic cleanup. No Homebrew/Scoop/APT/container or signed binary distribution is claimed.

For no-model onboarding, use the tested examples/security-inspector tutorial and docs/CLI_REFERENCE.md in the source repository.

## Readiness and troubleshooting

After `anvilyn init`, run `anvilyn doctor --json`. Review each finding's status, why and remediation, then check the process exit code. An empty configured tool set or unavailable optional Git produces WARN; malformed configuration or failed audit startup/shutdown produces FAIL/exit1. Doctor does not install dependencies, execute Git, query a model, edit config or repair audit permissions. See [DOCTOR.md](DOCTOR.md) and the [small tested example](../examples/doctor/README.md).

After init → doctor → the read-only example → security inspection, use the [policy simulation example](../examples/policy-simulation/README.md) to check a bounded request list without execution or additional audit writes. It needs no provider or MCP client and never changes configuration. See [troubleshooting](TROUBLESHOOTING.md) for missing config, stdin, bounds and denial results.

## P1.3 native onboarding validation status

Real Doctor/simulation examples passed on native Linux/Windows/Mac atc38cb76. Hosted Linux/Windows additionally downloaded exact validation artifacts and verified extracted startup/config/MCP/privacy/denials/shutdown. These are CI candidate observations, not a public release or signing claim. Publisher authenticity and human release gates remain separate from source/hash integrity. See ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

## First useful session

After building/installing, select a real configuration (`init` refuses overwrite), run `anvilyn onboard --json`, inspect the findings, then `anvilyn client preview CLIENT --json`. Merge only the native entry after owner review; nothing edits client settings automatically. Onboard needs writable private audit storage; preview writes no audit. Try the dependency-free examples/project-understanding fixture using ONBOARDING.md. No Node/model/provider installation is required for local walkthrough checks; actual client requirements are separate.

## Task-context CLI availability

P1.7 adds context plan/verify to the same binary; no separate index, daemon, model key or package installation is needed. Use a real reviewed configuration and context/search/read grants. Windows uses anvilyn.exe with normal argument-array quoting; --config accepts the owner configuration path and receipt files remain confined relative project paths. See CONTEXT_PLANNING.md for stdin, safe output storage, bounds and exact exit semantics. Build/native execution evidence is revision-specific.
