# v0.1.0 release checklist

This is a preparation checklist. Unchecked items are intentional release gates, not claims of failed implementation. Actual local test results and build evidence belong in `TASKS.md` and `docs/DEVELOPMENT_LOG.md`.

## Source and verification

- [x] Review the final source diff and dependency lockfile.
- [x] Run `cargo fmt --all -- --check`.
- [x] Run `cargo check --workspace --locked`.
- [x] Run `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.
- [x] Run `cargo test --workspace --locked`.
- [x] Confirm real STDIO initialization, listing, valid/invalid calls, policy denials, resources, prompts, EOF and termination handling.
- [x] Confirm traversal, symbolic links, sensitive names, Git helper/filter rejection, skill import/duplicates and audit failure tests.
- [x] Build the release executable from the final source revision.
- [x] Review any available cross-target check results separately from native execution.

## Native platforms and clients

- [ ] Linux CI complete on the intended published revision.
- [ ] macOS CI complete on the intended published revision.
- [ ] Windows CI complete on the intended published revision, including Git and filesystem tests.
- [x] Record actual Codex CLI 0.144.6 backend connection/discovery, resource and direct-tool checks (scope: CLIENT_VALIDATION.md).
- [x] Record actual Claude Code 2.1.293 local connection/discovery (invocation/UI unverified).
- [ ] Record actual Cursor client integration/version or label unverified.
- [ ] Record actual Gemini CLI client integration/version or label unverified.
- [x] Record actual OpenCode 1.18.27 V1 local connection/discovery (invocation/UI unverified).
- [ ] Obtain independent security review; do not describe local checks as a security audit.

## Maintainer setup

- [ ] Configure and verify an actual public source repository, issue tracker and private vulnerability-reporting channel.
- [ ] Configure a private code-of-conduct reporting contact.
- [ ] Review MIT copyright/attributions and third-party license obligations.
- [ ] Replace any distribution placeholders with verified URLs only after they exist.
- [ ] Keep funding inactive until a real maintainer-approved account exists; sponsorship remains voluntary.
- [ ] Verify the release version/changelog against the source being distributed.

## Artifact preparation and publication

- [ ] Manually run the artifact build workflow after the required source revision is available on GitHub.
- [ ] Inspect native binary archives, included license/readme/security notes and SHA-256 files.
- [ ] Verify extraction and startup on each artifact's intended platform.
- [ ] Establish publisher authenticity/signing expectations; checksum files alone are not signatures.
- [ ] Obtain explicit owner approval before any remote push, public release or distribution action.
- [ ] Publish only after approval, then record the actual source revision and artifact hashes.

`.github/workflows/release.yml` is manual and uploads workflow artifacts only. It does not create a GitHub Release, push a tag, publish crates or deploy a service. A successful build-artifact job must not be described as a published release.


## Local acceptance completed in Milestone 8A

- [x] Shared package/verify tooling and 23 standard-library tests, including extracted-binary integration.
- [x] Bounded tar/ZIP validation, per-payload hashes, no-overwrite outputs and offline metadata collection.
- [x] Native macOS candidate extraction, version/doctor and MCP inspection/denial/credential/EOF acceptance.
- [x] Version-scoped installed-client evidence for Codex, Claude Code and OpenCode with networking denied.
- [x] Workflow lint and full local Cargo validation; hosted CI remains unchecked above.

See RELEASE_VALIDATION.md for exact commands and CLIENT_VALIDATION.md for client scope. The local continuation is left uncommitted for review; generated candidate metadata reports a dirty working tree and base revision. This does not authorize remote publication.
