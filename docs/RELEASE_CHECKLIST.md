# v0.1.0 release checklist

> Current authorization, 2026-12-03: source commits/pushes to main, native CI and failure fixes are approved. Publishing, signing, tags and deployment remain prohibited. Exact acceptance evidence is in the 8C validation report.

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

- [x] Linux CI and downloaded-artifact execution passed on the recorded acceptance revision; see native validation report.
- [x] Hosted macOS CI passed on the recorded acceptance revision.
- [x] Windows CI and downloaded-ZIP execution passed, including Git, path, symlink and enforced protected-DACL cases; see the8C/P1.3 exact-source reports.
- [x] Record actual Codex CLI 0.144.6 backend connection/discovery, resource and direct-tool checks (scope: CLIENT_VALIDATION.md).
- [x] Record actual Claude Code 2.1.293 local connection/discovery (invocation/UI unverified).
- [ ] Record actual Cursor client integration/version or label unverified.
- [ ] Record actual Gemini CLI client integration/version or label unverified.
- [x] Record actual OpenCode 1.18.27 V1 local connection/discovery (invocation/UI unverified).
- [ ] Obtain independent security review; do not describe local checks as a security audit.

## Maintainer setup

- [x] Public source repository and issue tracker verified: CharlieJamesGwapo/anvilyn, main.
- [ ] Enable and test a private vulnerability-reporting channel; it was disabled at inspection.
- [ ] Configure a private code-of-conduct reporting contact.
- [ ] Review MIT copyright/attributions and third-party license obligations.
- [ ] Replace any distribution placeholders with verified URLs only after they exist.
- [ ] Keep funding inactive until a real maintainer-approved account exists; sponsorship remains voluntary.
- [ ] Verify the release version/changelog against the source being distributed.

## Artifact preparation and publication

- [ ] Manually run the artifact build workflow after the required source revision is available on GitHub.
- [x] Inspect Linux/Windows verification archives, required payloads and SHA-256 files on their recorded acceptance revision.
- [ ] Review the final release-preparation distributions before publication.
- [x] Verify Linux/Windows candidate extraction/startup on their native hosted runners.
- [ ] Review the final release-preparation macOS distribution and other intended targets.
- [ ] Establish publisher authenticity/signing expectations; checksum files alone are not signatures.
- [x] Current source commit/push and native-verification approval recorded; publication remains separately gated.
- [ ] Obtain separate explicit approval before tags, signing, public releases, package publication or deployment.
- [ ] Publish only after approval, then record the actual source revision and artifact hashes.

`.github/workflows/release.yml` is manual and uploads workflow artifacts only. It does not create a GitHub Release, push a tag, publish crates or deploy a service. A successful build-artifact job must not be described as a published release.


## Local acceptance completed in Milestone 8A

- [x] Shared package/verify tooling and 23 standard-library tests, including extracted-binary integration.
- [x] Bounded tar/ZIP validation, per-payload hashes, no-overwrite outputs and offline metadata collection.
- [x] Native macOS candidate extraction, version/doctor and MCP inspection/denial/credential/EOF acceptance.
- [x] Version-scoped installed-client evidence for Codex, Claude Code and OpenCode with networking denied.
- [x] Workflow lint and full local Cargo validation; hosted acceptance is recorded separately in Milestone8B above.

See RELEASE_VALIDATION.md for exact commands and CLIENT_VALIDATION.md for client scope. The Milestone8A local continuation originally recorded a dirty working tree/base revision. Milestone8B subsequently committed/pushed source with owner approval and validated clean-source Linux/Windows candidates. See the repository native validation report and validation/2026-12-03/ for exact source/run evidence. These preparation results do not authorize public release or deployment.

## Milestone 8C engineering gates — accepted source; public release pending

Historical checked items above do not accept this local implementation.

- [x] Implement protected Windows owner-only creation, retained-handle validation and unchanged insecure-store rejection locally.
- [x] Compile Windows ACL suites and check both Windows target families; this is compilation only.
- [x] Local pinned-toolchain format/check/all-target/strict Clippy, 91 Rust tests, optimized build and77 tooling tests passed.
- [x] Actual Rust 1.89.0 macOS checks/87 tests and Windows MSVC cross-check passed; hosted MSRV matrix prepared.
- [x] Fresh strict RustSec audit passed with no advisories/warnings/ignores; record exact database in 8C report.
- [x] Preserve existing notices and add two verified exact-source supplements without changing root MIT licensing.
- [x] Execute current-source Windows ACL tests and downloaded-binary enforcement on native Windows.
- [x] Execute current-source hosted Linux/macOS CI and native Linux candidate acceptance.
- [x] Resolve two winapi GNU notice-text collection gaps with source-equivalent provenance and strict referenced-text checks (P1.4).
- [ ] Obtain human distribution/license review, including the provenance limitation and target-specific obligations.
- [ ] Enable/test private reporting, assign responders/conduct contact and review branch controls under separate administrative authorization.
- [ ] Choose signer/provenance identity, obtain independent assurance and review intended named-client claims.

Source pushes and internal validation artifacts are authorized now. Signing, publication, tags, public artifacts and deployment remain prohibited. See the current [8C report](../ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md) and [readiness guide](MAINTAINER_READINESS.md).


Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Final engineering counts91 Unix/87 Windows Rust,77 tooling with five Windows POSIX-only skips. No public release was created.

## P1.4 readiness handoff

- [x] Preserve all95 prior raw notice blocks; collect one additional verified MIT block and independently verify reused Apache text.
- [x] Prepare human decision/evidence worksheet without assigning people or approvals.
- [ ] Close reporting/branch governance, human legal/contact/publisher/independent assurance/intended-client gates through separately authorized human decisions.

Follow MAINTAINER_DECISIONS.md; current source-specific results belong in the P1.4 report. Zero technical notice gaps do not authorize release.

## P1.5 maintainer/client review

- [ ] Human acceptance of reporting/conduct/branch/legal/publisher/independent-assurance/intended-client decisions remains pending; use MAINTAINER_HANDOFF.md.
- [ ] Review current version/OS-scoped named-client results and missing flows; never substitute native server tests or health/discovery for actual client invocation.
- [ ] Obtain separate authorization for settings, real private notification tests, signing/tags/publication/deployment. None is granted by this checklist.

## P1.6 onboarding acceptance

- Require native Rust preview/onboarding and actual MCP project-understanding tests.
- Require downloaded binary client_preview (six schemas, unchanged project) and guided_onboarding (actual lifecycle/decisions, preserved configuration) observations.
- Verify packaged ONBOARDING.md and project-understanding README/config/package/source hashes against the accepted source.
- Preserve P1.5 client scope/teardown/trust blocks separately; preview cannot close intended-client or human release gates.
