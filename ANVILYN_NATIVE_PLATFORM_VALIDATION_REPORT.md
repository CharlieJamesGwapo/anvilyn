# ANVILYN native platform validation — Milestone 8B

Status: infrastructure and local checks complete; first source push and actual hosted execution pending. This report will be updated with observed run results, not inferred successes.

## Linux execution

Requested runner: `ubuntu-latest`. Actual run ID, job ID, image and native test results: not yet available. Cross-target compilation is not execution.

## Windows execution

Requested runner: `windows-latest`. Actual run ID, job ID, image and native test results: not yet available. Windows ACL observation, path semantics, `.exe` startup, symlinks where allowed and downloaded-ZIP execution are required by the harness; no Windows result is claimed yet.

## Local evidence and implemented infrastructure

Fresh macOS checks passed: 86 Rust tests, 40 script tests, formatting, workspace check, strict Clippy and release build. Source/native/security/preparation workflows are described in docs/WORKFLOW_STRUCTURE.md. The native workflow builds, uploads, downloads the exact immutable artifact ID, verifies digest/source/payloads, and executes only the extracted candidate. Local calibration cannot set native_github_execution=true.

## Security and dependency review

The initial strict RustSec audit failed on unmaintained unsafe-libyaml 0.2.11. Its YAML wrapper was replaced with maintained deserialize-only serde-saphyr 2.2.0, with include/evaluation features disabled. A fresh strict audit exited 0: zero vulnerability advisories and zero warnings, no ignores; database revision 9f3c50ad6a9b0dd1c74c5a15e16df52c7e29604c. Rust floor 1.89 follows the new dependency; actual toolchain 1.100.1 was used.

Audit counts reflect one advisory-database snapshot, not a security certification. License/notice approval, private reporting/contact setup, signing/provenance identity and external assurance remain human release gates. Windows audit privacy still depends on owner-provisioned ACLs, which are observed rather than claimed equivalent to Unix private modes.

## MCP compatibility

Previous macOS installed-client observations remain version-scoped in docs/CLIENT_VALIDATION.md: Codex 0.144.6, Claude Code 2.1.293 and OpenCode 1.18.27 connected/discovered ten tools; Codex also exercised a resource read and direct inspection/denial. These do not prove Linux/Windows clients, Cursor/Gemini, approval UI or model-driven conversations. Hosted native server execution will be reported separately.

## Authorization and remaining blockers

The owner approved source commits/pushes to main and verification CI. Public software releases, publishing/signing and production deployment remain unauthorized. Main repository: https://github.com/CharlieJamesGwapo/anvilyn.

Next: push reviewed source, dispatch native execution and record actual outcomes; fix any observed failures and retain diagnostics. Until that occurs, native Linux/Windows gates remain incomplete.
