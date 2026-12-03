# Structured Doctor execution ledger

- Base: main9450d4feb68bae99f17836f4b5fdf40ac89729ec, initially clean. Read-only GitHub lookup verified the prior CI/Security/native runs passed that exact revision.
- Ruling: implement N2 structured offline Doctor as the next coherent P1 milestone; Policy Explain already exists. Full simulation/replay/graph/gateway/budget engines stay deferred, because they require missing identity/workflow/approval architecture.
- Ruling: preserve successful JSON fields and existing stderr error codes; failed diagnoses additionally emit stdout JSON. Changing the old error stream would break native permission acceptance.
- Ruling: retain the existing runtime/audit initialization and shutdown behavior; never repair ACLs/history/config. A separate initial Policy check produces precise findings, while Runtime still performs its own mandatory revalidation.
- Ruling: Git discovery resolves a candidate through the existing trusted-path boundary without executing it; version/repository compatibility is explicitly not assessed. No network probing or live advisory claim.
- Tests: initial4 process tests failed before implementation for missing reports/fields; all4 passed after. Additional real filesystem/process regressions passed for corruption, insecure Unix modes, symlink config, Git nonexecution and shutdown capacity failure.
- Current source remains uncommitted/unpushed by explicit instruction. No native Linux/Windows environment was found on PATH; source upload is prohibited, so current native hosted acceptance remains blocked rather than inferred from old CI.

- Final local verification:104 Rust/zero ignored,77 tooling/zero skipped; Rust1.100.1 and1.89.0, workspace/all-target/strict Clippy/release, Linux/Windows compilation and Actionlint passed. Actual Windows missing-Git process regression remains unexecuted; it is compiled only.
- Strict cargo-audit0.23.0/database95ffa3a6 exited0 with zero advisories/warnings/ignores.158 registry notice rows match but two text gaps remain. Read-only readiness exits1; reporting/branch/legal/contact/signing decisions were not changed or invented.
- Fresh internal readonly review found no Critical/Important source defect, with no extra tests run by the reviewer; not an external audit. New reports bind local results to base9450d4f and per-file hashes, not a nonexistent new commit. Native-current-source acceptance remains blocked.
