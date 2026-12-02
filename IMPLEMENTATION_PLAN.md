# ANVILYN v0.1.0 Implementation Plan

**Goal:** Build a local, provider-independent, read-only MCP capability runtime.
**Spec:** docs/MASTER_BUILD_INSTRUCTIONS.md (user supplied; execution authorized).
**Architecture:** Eight acyclic workspace crates. Core owns configuration and lifecycle types; policy owns all project access; context and skills consume policy; storage persists audit metadata; audit redacts records; MCP composes services; CLI hosts lifecycle and owner-only installation. STDIO uses rmcp and diagnostics use stderr.
**Tech stack:** Rust stable, Tokio, rmcp, Clap, Serde, TOML, tracing. Dependency versions resolved against registry metadata and compiler before use.

## Constraints and decisions
- No AI keys, accounts, hosted services, arbitrary command tools, remote pushes or releases.
- All MCP operations pass one dispatcher for authorization and auditing. No MCP writes or install tool.
- Configuration can restrict the built-in read-only ceiling, never enable writes, shell or network.
- Owner CLI installation requires an explicit flag; Git installation additionally requires explicit network consent and a pinned revision. Skills are untrusted, never executed.
- Bounded file reads, traversal, search output, request inputs and audit queries. Hard exclusions cannot be removed by configuration.
- Canonical validation plus capability-relative opens; document residual OS/process isolation limits.
- Local audit records contain operation/status metadata, never raw arguments, file contents or environment values.
- Do not delete existing files. Keep all scratch/toolchain files under ignored work/.

## Review focus
1. Symlink swaps, absolute paths and parent components must not permit reads outside the root.
2. Excluded directories, nested secrets and disguised skill content must not leak in trees/search/errors.
3. Invalid/oversized inputs and audit failure must fail closed with structured errors.
4. Git must not run hooks, external diff/textconv, pagers or user aliases; bound output and duration.
5. Duplicate/invalid skills, interrupted installation and untrusted Git URLs must not overwrite existing work.

## Stages and verification
1. Foundation → workspace, CLI/config skeleton and strict defaults. Test CLI help/version, malformed/unknown/elevated TOML and root resolution.
2. Runtime → explicit lifecycle, service assembly, health and shutdown. Test init/error/shutdown and process termination.
3. MCP → rmcp STDIO, ten typed tools, resources/prompts. Test real JSON-RPC initialize, listing, invocation, invalid input, EOF.
4. Security → central allowlists, private-file exclusions, bounded capability access. Test traversal, symlink escape, secrets, explicit denials and no privilege elevation.
5. Context → manifests, tree/search/Git, bounded traversal. Test fixture projects, limits, ignored secrets and clean/dirty Git.
6. Skills → portable frontmatter, duplicates, inspection, local/Git install and update detection. Test real fixture installation, denials, dangerous instructions and no script execution.
7. Audit → private local persistence, redaction, invocation outcomes and query. Test success/deny/error records, invalid records and concurrency.
8. Release preparation → guides, CI matrix, release workflow/checklist and source archive. Run fmt/check/clippy/tests; compile available alternate targets; clearly mark native/client checks still unverified.

Each stage adds tests before implementation, records actual checks in TASKS.md, and ends with a milestone entry in docs/DEVELOPMENT_LOG.md. Final review rechecks security boundaries and resolves findings before delivery. No publish/push is authorized.
