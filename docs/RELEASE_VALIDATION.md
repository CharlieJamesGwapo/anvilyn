# Local release validation

Milestone 8A makes candidate packaging repeatable from the source checkout. It does not publish a release or establish publisher authenticity. The working Rust runtime and its ten-tool policy ceiling are unchanged.

## Build, package and verify

Python 3.9 or newer is required for maintainer tooling only. The installed Rust application has no Python dependency. From a trusted source checkout:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked -p anvilyn-cli
python3 -m unittest discover -s scripts/tests -v
cargo build --release --locked -p anvilyn-cli
python3 scripts/release.py package --output dist
```

On this project-local toolchain installation, `work/cargo` can replace `cargo`; pass `--cargo /absolute/checkout/work/cargo` to the package command. Normal installations use Cargo on PATH. Bare Cargo/Git lookup excludes project-local paths; an explicit `--cargo PATH` is an owner-selected executable and must be trusted. Rustup compiler proxy names are preserved rather than replaced by their resolved target names.

Package output is one native `.tar.gz` or Windows `.zip` and its `.sha256` sidecar. Names include the workspace version, host OS and architecture. The input executable must have been built for that native target. Required notices, runtime guides, community documents and version-specific client examples are included. Missing, nonregular, symbolic or oversized inputs fail validation; output names are created exclusively. Existing candidates and checksums are never overwritten. Partially generated outputs are retained on I/O failure for explicit owner handling.

To inspect a candidate without executing it:

```sh
python3 scripts/release.py verify dist/anvilyn-0.1.0-macos-arm64.tar.gz
```

To explicitly execute a candidate you trust on its native host:

```sh
python3 scripts/release.py verify dist/anvilyn-0.1.0-macos-arm64.tar.gz --smoke
```

`verify` checks the outer SHA-256 sidecar, fixed metadata schema, required payload inventory, per-file hashes, safe relative paths, duplicate/case-colliding names, regular entry types and executable permissions. It is a verifier for this project's candidate format, not a general archive extractor. Tar accepts only regular USTAR records: PAX/GNU extensions, links and special entries are rejected. Gzip expansion is bounded before header interpretation. ZIP directory bytes and records are bounded before `ZipInfo` allocation; ZIP64, multidisk/encryption and unsupported compression are rejected.

Limits are 64 MiB for the compressed archive, 128 MiB total payload, 2 MiB per document, 64 KiB manifest and 64 entries. Checksum files name exactly the supplied archive. These limits may reject larger future candidates; changing them requires reviewing the associated adversarial tests.

`--smoke` verifies first, then extracts only validated regular files into a fresh private fixture under `work/release-validation/` (or `--work-directory`). It executes version and doctor, then real legacy MCP initialization, discovery of the expected read-only tool set, inspection, traversal denial, synthetic credential exclusion and clean EOF. Output and process waits are bounded. The synthetic project, audit and logs remain available; this command does not delete audit history or extracted fixtures.

Executing a candidate is explicitly opt-in because checksums are integrity checks, not signatures or a malware sandbox. The script/process retain the launching account's OS permissions. Static symlink/reparse checks do not claim protection against a malicious concurrent same-user process replacing ancestors. Use a trusted checkout, compiler, binary and owner-controlled output directory.

## Source provenance

`BUILD-INFO.json` contains version, base Git revision, conservative `source_dirty`, OS/architecture, Cargo identification and per-payload SHA-256 hashes. It contains no absolute source directory or environment values. A dirty candidate is not represented as a clean commit build.

Metadata collection uses offline locked Cargo and metadata-only Git operations, never `git status` or working-tree diff/filter commands. Git lazy fetching and all transport protocols are disabled. Source state compares HEAD, the index and working file bytes/modes; staged-only changes and executable-bit changes are detected. Line-ending conversion or ignored executable modes can conservatively report dirty even when Git's normal display would not. An edited Cargo lockfile or unavailable metadata fails packaging rather than being silently refreshed.

A base revision and payload hashes do not prove how an externally supplied executable was built. The workflow builds the native binary immediately before packaging and smoke validation. Public release still requires review of the intended source revision, a trusted build environment, native CI and maintainer authenticity/signing decisions.

## Tests and workflow use

The standard-library suite tests both archive formats, missing notices, no-overwrite behavior, traversal, links, declared sizes, bounded tar/ZIP metadata, checksum/payload corruption, strict metadata types, platform mismatch, tool lookup/proxy behavior, staged/mode source changes and disabled lazy-fetch helpers. Its native integration test packages the built CLI, runs the verifier through its command line and exercises the extracted runtime over STDIO.

The native integration test requires `target/debug/anvilyn` (or `.exe`), or `ANVILYN_RELEASE_TEST_BINARY` pointing at a trusted build. It fails if the binary is missing in CI; standalone source-only unit runs can explicitly show the native test as skipped. The CI workflow builds the debug CLI before this suite. The manual artifact workflow supplies the just-built release binary and runs the same packager/verifier before upload. Neither workflow pushes tags, publishes crates/releases or deploys services. [WORKFLOW_STRUCTURE.md](WORKFLOW_STRUCTURE.md) describes shared checks, native download validation, security auditing and same-revision preparation gates.

## Client evidence and remaining gates

See [installed-client validation](CLIENT_VALIDATION.md) for exact versions and scope. Codex CLI, Claude Code and OpenCode completed actual local connection/discovery with networking denied and isolated configuration. Codex additionally completed direct resource/inspection/denial requests without a model turn. Cursor, Gemini CLI, full interactive/model-driven behavior and native Linux/Windows client runs remain unverified.

The local macOS results do not complete hosted Linux/macOS/Windows CI or maintainer setup, notice/license review, independent external security assurance, signing or publication approval. Keep those separate in [the release checklist](RELEASE_CHECKLIST.md).

## Native hosted acceptance

Milestone8B ran real Linux/Windows downloaded-artifact execution and source/security gates. See the [source-bound native report](https://github.com/CharlieJamesGwapo/anvilyn/blob/main/ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md) and durable JSON records under docs/validation/2026-12-03/ in the source repository. Native hosted candidates must match the workflow SHA and have source_dirty:false; `.gitattributes` preserves raw committed bytes across platforms. Local calibration remains explicitly labelled. Runtime-client and Windows DACL limitations remain separate acceptance gates.

### Bounded audit concurrency test contract

Production audit lock acquisition fails closed after one second; hot competing durable writers can legitimately time out. The whole-record concurrency test retains four writers and80exact once-only records, using only bounded test-driver retries for the specific pre-write lock-acquisition timeout. Other I/O/ACL/errors or exhausted deadlines fail; the separate forced-contention test requires timeout with no record, then successful resume. No runtime retry, longer production deadline or weaker ACL is introduced. Native P1.7 failure and resolution evidence is retained in its source-bound report.

## P1.8 owner recovery verification

The CLI_REFERENCE.md P1.8 section is the operational guide. Never exercise recovery against maintainer history during validation; create a credential-free synthetic project. Native extracted candidates must prove no-create/no-append health, full corrupt diagnostic/redaction, blocked normal startup, consent/hash denials preserving bytes, exact private raw snapshot/intent and one new metadata event, independent snapshot/receipt ACLs, archive hash validation, resumed MCP/EOF and no MCP recovery exposure. Every failure remains failed; no retry-until-green or security relaxation. Archive members stay64 by extending existing guides. Raw recovery snapshots are not release artifacts.

P1.9 acceptance adds explicit selected audit verification on the actual downloaded Linux/Windows binary, independent exact-schema/privacy/source-count checks, corrupt-preservation/schema distinction, selection/permission/integrity/missing refusals, unchanged evidence/config and unknown MCP tool refusal. New native Windows storage tests mutate snapshot/intent ACLs on real objects; existing helper/preflight/ACL/confinement tests remain. No client/provider install, credentials, release permission, signing or security-setting change. Native outcomes are source-bound in ANVILYN_P1_9_AUDIT_EVIDENCE_ACCEPTANCE_REPORT.md; P1.8 runs do not validate these changes.
