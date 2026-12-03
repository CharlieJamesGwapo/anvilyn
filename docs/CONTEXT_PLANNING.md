# Task-focused context and source receipts

P1.7 is a CLI-first, local literal-selection feature. Bare `anvilyn context` and the ten MCP tools keep their existing behavior; no new MCP tool, model/provider, executable workflow or permission grant is introduced. New modes require a real owner configuration, file_read and both project_context/project_search grants. They perform mandatory private Runtime lifecycle/invocation audit writes but do not change project/source/configuration files. Domain Rust APIs enforce policy/bounds; the CLI hosting layer owns mandatory audit.

## Try a real project

Build/install using INSTALLATION.md. From this source checkout, with the reviewed binary on PATH:

```sh
anvilyn --config examples/project-understanding/anvilyn.toml context plan --task greeting --json
```

The synthetic Node.js-shaped source fixture needs no Node/npm/model/network request. Expected fragment: src/index.js at its greeting function, with original line numbers, match reason, displayed-text SHA256 and sanitized-source SHA256. The previous bare context metadata command still works. These commands use owner-selected local filesystem I/O, which may involve mounted/network filesystems; ANVILYN is not an OS/network sandbox.

Save the generated JSON only using an owner-reviewed shell redirection. The CLI itself has no output-file/write option. For example, select your project root with --config, redirect stdout to task-context.json there, then verify it as a confined relative path:

```sh
anvilyn --config /absolute/project/anvilyn.toml context plan --task 'audit lifecycle' --max-files 4 --max-bytes 4096 --json > /absolute/project/task-context.json
anvilyn --config /absolute/project/anvilyn.toml context verify task-context.json --json
```

A receipt file is subject to the project's exclusions and max_file_bytes as well as the64KiB receipt limit. Alternatively pipe a saved full report to `context verify -`; stdin is bounded64KiB and still requires the current source-read grants. Pipe writers must close stdin. Protect stored excerpts appropriately: they contain shareable project text, not merely hashes. Saving outside the project and piping it, or explicitly excluding an owner-chosen output filename in configuration, prevents later planning from selecting old reports. Do not modify grants/exclusions automatically to bypass a refusal. Use the quoting appropriate for PowerShell or your shell; Windows builds produce anvilyn.exe.

## Selection and explanations

`--task` accepts1..256 printable UTF8 bytes, at most16 distinct normalized literal terms of1..64bytes each. Split on punctuation except underscore/hyphen, lowercase without a locale, omit common English stop words. This is substring matching, not a regex, embedding index, language server or AI semantic answer. Raw task/term fields are not returned or audited; naturally, selected source text can contain the same words.

Rank unique path-term matches at4 each and unique shareable-content matches at1 each. Ties sort by relative path and line. One contiguous excerpt per file begins at the first shareable content match, or the first nonempty shareable line for a path-only match, spans at most4 lines and stops before a redacted line. Reasons are fixed path_match/content_match codes. Original line positions are preserved; end_line_truncated flags a partially displayed final line. Ranking is deterministic for a fixed observed source set. Truncated physical directory prefixes can differ by filesystem enumeration, so no global cross-filesystem determinism is promised.

## Budgets and omissions

- Default selected files min(8, configured max_results); explicit --max-files must be1..32 and within that owner limit.
- --max-bytes is total displayed UTF8 excerpt bytes, default16384, allowed1..32768. Each excerpt is at most1024bytes, clipped at a UTF8 boundary. This is separate from JSON metadata overhead.
- Complete pretty/compact report is bounded65536bytes, with an explicit report_bytes limit flag when candidate fragments cannot fit. The full report can be passed back to verification.
- Scan at most min(configured max_entries,1024) physical entries plus one truncation probe; excluded/invalid/special/symbolic entries consume the physical budget without disclosing their names. Configured depth stays at most12.
- Consider at most256 files and read at most4MiB of data bytes including failed/partial read attempts, respecting current per-file limits up to1MiB. The shared allowance is charged on every read outcome, including errors; at most one final global probe byte may exceed it. A per-file growth probe is also charged to that same allowance; no prefix of an oversized source is silently treated as a complete file.

Stats distinguish entries examined, files considered (including unavailable attempts), consumed source bytes (including failed reads), unavailable/unmatched/matching files, redacted lines and selected text bytes. limits_hit explains entries/depth/scan_files/scan_bytes/excerpt_bytes/files/report_bytes/unavailable_directory constraints. Hard exclusions stay enforced and are not enumerated; metrics do not claim to count every excluded or unexamined file. Empty/partial plans are valid completed selections, not proof the entire project was searched. Zero text bytes may result when the remaining budget cannot hold a UTF8 character.

## What the hashes mean

View format sanitized_lines_v1 removes controls except tabs before applying the existing heuristic sensitive-line filter. Each original line contributes its JSON string or null placeholder plus LF to a SHA256 stream prefixed with `anvilyn:sanitized-lines:v1` and a NUL byte. CRLF and LF normalize through line iteration; hidden values never enter the digest. source_sha256 identifies this canonical shareable view; excerpt_sha256 hashes the exact displayed UTF8 bytes. They are not raw-file hashes.

Consequently secret-value-only changes under the same redacted line layout, control-only normalized changes and line-ending-only changes can remain fresh. Ordinary shareable changes anywhere in the selected source, including outside its excerpt, are detected. Heuristic redaction is incomplete; copied/obfuscated secrets, ordinary filenames and untrusted instructions still require owner review. No complete DLP, injection resistance or permission to share with a provider is implied.

root_binding_sha256 hashes the canonical UTF8 root path with the `anvilyn:root:v1`/NUL domain. It prevents accidental verification against a different selected root; it is not anonymization, a trusted identity, a file-object lineage guarantee or a signature. Hashes can correlate known views/paths. Reads are handle-confined but not an atomic multi-file snapshot and do not isolate malicious same-user/admin processes or hard-linked/copied data.

## Freshness verification

`context verify PLAN` reads the full versioned report, not arbitrary instructions. Objects, known fields/types, duplicates, source/range/text/hash/budget/root bounds and the64KiB input are checked; report text with an inconsistent excerpt hash is rejected before source access. Every source read reapplies current context/search/file grants, exclusions, depth, result/per-file/global budgets. There is no automatic repair, permission grant or use of a receipt as filesystem authority.

Output contains index-only fresh/changed/unavailable entries and fixed reason codes, never caller-provided paths/text/hashes. Fresh means the current sanitized source view and declared displayed range agree. Changed means the view or excerpt binding differs; unavailable includes missing/restricted/invalid UTF8/oversized/linked sources or current scan budget exhaustion. It does not assert original report authorship, ranking rationale, atomicity or hidden raw values. Reports are untrusted input and can be forged to describe already-known current source; checksums are not authenticity.

A nonempty all-fresh result exits0. Completed changed/unavailable verification prints a structured result then exits1 without a misleading invalid-input stderr error. Empty receipts cannot claim freshness and are invalid; malformed/unsupported/root-mismatched/permission/audit failures exit1 with sanitized operational error codes. Clap syntax errors exit2 and can echo argv, so never put secrets in argv. Bare context retains its previous output/error semantics.

Audit operation project_context is reused for owner plan/verify (reader compatibility; no new stored operation names). Started/final outcomes contain no task, path, receipt, excerpt or environment. Success means the evaluation completed, even when it returned changed/unavailable and the CLI then exits1; true capability/parse failures record denied/invalid outcomes. Audit capacity/integrity/ACL failures still fail closed before output. No source write, Git command, model request, MCP invocation or client trust/approval change occurs.

## Evidence and next work

Actual implementation/native results belong to ANVILYN_P1_7_TASK_CONTEXT_ACCEPTANCE_REPORT.md and TASKS.md, with source/hash/OS/commands/counts and limits. New source is not validated by historical P1.6 tests. Native candidates independently check fixed synthetic hash/range/redaction values, fresh/edited/missing/confinement/current-read denial and metadata audit/config preservation. Named-client observations remain partial historical P1.5 evidence; no client was newly qualified by this CLI feature. Windows native comparison reproduced corruption from legacy shared-cursor polling; metadata-only observation preserved all bytes, and current32paired real-binary help rounds passed. The original P1.6 event was not instrumented equivalently, so its historical attribution remains limited. Original failed runs and the test-only bounded-lock contract correction are retained in the P1.7 report. Maintainer/admin/legal/publisher approvals remain pending; no publication/signing/tags/deploy/security-setting change.

Partial directory failures retain their examined-entry counts before visiting any sibling. A file larger than the remaining scan allowance raises scan_bytes even when the allowance is not exactly zero; its path stays undisclosed. Numeric receipt counters must form a consistent partition, fit their declared bounds and cover the selected fragments. Native context audit acceptance uses an unchanged historical prefix plus28 new ordered records for seven owner operations, rather than relying on any earlier legacy success.
