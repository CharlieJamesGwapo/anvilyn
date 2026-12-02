# Changelog

## 0.1.0 — unreleased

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

Source commits/pushes to main and verification CI are authorized. No public software release or remote deployment is implied by this entry. Verification evidence belongs in `TASKS.md` and `docs/DEVELOPMENT_LOG.md`.
