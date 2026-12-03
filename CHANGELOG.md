# Changelog

## 0.1.0 — unreleased

Milestone 8C local additions (native Windows acceptance incomplete):

- Protected current-user-only Windows audit DACL creation, strict retained-handle validation and revalidation before reads/appends; insecure existing stores are rejected without repair.
- Isolated Windows SDK helper, 14 Windows-only security/integration tests, stronger extracted-binary ACL and negative-store verification; application crates still forbid unsafe code.
- Dedicated MSRV CI profile/matrix, actual local Rust 1.89 checks, read-only maintainer-readiness tooling and adversarial tests.
- Windows security/migration documentation, threat model, governance/responsibility drafts and a source-backed P0–P4 Open-Source Excellence Roadmap.
- Two verified dependency notice supplements; two winapi GNU notice gaps and human legal/security/signing decisions remain open. Root MIT licensing is unchanged.
- Current source remains uncommitted/unpushed after the authorization change; current native Linux/Windows acceptance is not claimed.

Initial local-runtime release candidate:

- Verified native Linux/Windows downloaded-artifact execution, clean committed source, MCP/security/audit checks and hosted three-platform CI; source-bound evidence is in ANVILYN_NATIVE_PLATFORM_VALIDATION_REPORT.md.

- Eight-crate Rust workspace with a strict TOML configuration and CLI.
- Runtime lifecycle, current-process health and graceful hosting shutdown.
- Official `rmcp` STDIO server with ten typed read-only tools, one project context resource and one review prompt.
- Central capability allowlists, project-relative file access, sensitive-name exclusions and bounded traversal/read/query limits.
- Manifest inspection, directory tree, literal search and restricted Git status.
- Agent Skills discovery, metadata validation, duplicate detection, inspection and explicit owner installation paths.
- Local installation receipts, installed-file integrity checks and owner-selected source update comparisons; remote latest-version discovery is not provided.
- Private, bounded JSONL audit metadata with operation outcomes and structured error handling.
- Contributor/security guides, client configuration examples, native CI matrix and manual build-artifact workflow.
- Shared candidate packager/verifier with complete notices/guides, bounded archive validation, no-overwrite outputs and opt-in extracted-runtime acceptance.
- Actual version-scoped Codex/Claude/OpenCode local connection/discovery observations and tested OpenCode V1 configuration.

- Byte-preserving cross-platform checkouts and mandatory clean-source identity for hosted candidate acceptance.
- Bounded exact-ID artifact availability checks and mandatory Windows ACL observations with an explicit cold-start budget.
- Windows validation compares actual directory identity across verbatim path forms and preserves exact checksum fixture bytes.
- Windows Git subprocess paths are pinned relative to the canonical working directory; policy and metadata confinement remain enforced.
- Correct malformed-archive fixture construction for newer Python and Windows-only strict Clippy in shutdown handling.
- Native GitHub Actions acceptance, source/security/release workflow architecture and exact-revision preparation gates.
- Deserialize-only maintained safe-Rust YAML parser, removing the unmaintained unsafe-libyaml dependency; Rust minimum 1.89.

Earlier source commits/pushes and verification CI were authorized; the latest instruction keeps subsequent work local, uncommitted and unpushed. No public software release or remote deployment is implied by this entry. Verification evidence belongs in `TASKS.md` and `docs/DEVELOPMENT_LOG.md`.


### First 8C native execution findings (c34a58e)

Native run47002412095 retained two failures: Ubuntu artifact listing succeeded but its ZIP endpoint returned404; Windows storage ACL integration tests passed3/3, while helper tests passed9/11. Restrictive ACL fixture observation incorrectly depended on reopening the denied object; it now retains inspection/restore handles before mutation. Anonymous-user identity is now checked explicitly instead of assuming every anonymous logon token has an unqueryable SecurityAnonymous impersonation level; process identity fallback and access to the original private store remain forbidden. Added an actual invalid-SDDL SDK error regression. No runtime ACL policy or security assertion was weakened.

Added a bounded exact-artifact downloader with404-only retries, upload-ZIP/builder/sidecar hashes, bounded flat inventory and seven adversarial tests. The real prior Linux artifact passed this downloader locally. Authentication/network/integrity failures are not retried and raw download diagnostics/bodies are excluded from uploaded evidence. Full local tooling rerun passed75 tests after fixing Mac fixture paths to resolve the system temporary-directory symlink. Native rerun is required before acceptance.

### Next-generation DX increment

- Owner `security inspect` and `security explain OPERATION` use the same capability evaluator as actual authorization; fixed reasons are secret-safe and no runtime/audit state is created.
- Add a tested no-model tutorial, compile-tested Rust policy example, current CLI reference and staged next-generation release plan.
- Add a synthetic local process-latency benchmark with raw samples, exact binary digest, no timing threshold and explicit unmeasured metrics. No new runtime dependency or authority.

## Final Milestone8C and selected DX acceptance

Native acceptance passed at `efc69c2233057a1e60cdd304412550ce9bb8d33d`: CI47006819728 (Linux/macOS/Windows plus Ubuntu/Windows Rust1.89), native47006836058 (downloaded Linux/Windows binaries) and Security47006819678. See ANVILYN_MILESTONE_8C_VALIDATION_REPORT.md for exact evidence. Public-release human gates remain open. Native Windows helper13/storage3 and downloaded-binary enforcement passed; no ACL requirement was relaxed. Full counts91 Unix/87 Windows Rust and77 tooling, with five Windows POSIX-only skips. Policy inspector/explainer, tested examples and measured local baseline are included. All original failures remain recorded; contacts/legal/settings/authenticity gates remain pending. No release/signing/tag/deployment.
