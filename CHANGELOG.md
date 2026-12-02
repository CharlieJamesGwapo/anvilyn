# Changelog

## 0.1.0 — unreleased

Initial local-runtime release candidate:

- Eight-crate Rust workspace with a strict TOML configuration and CLI.
- Runtime lifecycle, current-process health and graceful hosting shutdown.
- Official `rmcp` STDIO server with ten typed read-only tools, one project context resource and one review prompt.
- Central capability allowlists, project-relative file access, sensitive-name exclusions and bounded traversal/read/query limits.
- Manifest inspection, directory tree, literal search and restricted Git status.
- Agent Skills discovery, metadata validation, duplicate detection, inspection and explicit owner installation paths.
- Local installation receipts, installed-file integrity checks and owner-selected source update comparisons; remote latest-version discovery is not provided.
- Private, bounded JSONL audit metadata with operation outcomes and structured error handling.
- Contributor/security guides, client configuration examples, native CI matrix and manual build-artifact workflow.

No GitHub push, public release, remote deployment or actual client-compatibility claim is implied by this entry. Verification evidence belongs in `TASKS.md` and `docs/DEVELOPMENT_LOG.md`.
