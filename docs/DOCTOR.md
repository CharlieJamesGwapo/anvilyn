# Offline readiness diagnostics

`anvilyn doctor` checks the current executable, selected audit backend, strict configuration, policy construction, effective tool count, optional Git candidate presence and real runtime/audit startup and shutdown. It uses no model account, network request or external program. It is an owner CLI command, not a new MCP tool.

```sh
anvilyn doctor
anvilyn --config /absolute/project/anvilyn.toml doctor --json
```

Default output remains pretty JSON; `--json` produces one compact JSON report on stdout. Findings have stable `id`, `status` (`PASS`, `WARN`, `FAIL`), `severity`, `description`, `why`, `remediation` and `user_action_required` fields. Descriptions/remedies are fixed text: configuration contents, paths, environment values and underlying SDK errors are never interpolated.

## What the checks establish

| Finding | Actual check | Limits |
| --- | --- | --- |
| runtime_installation | This executable started; reports its compiled package version | Does not inspect signatures or require/probe Rust on an already-built binary |
| platform_backend | Compiled OS/architecture and selected Unix private-mode or Windows protected-DACL backend | Not a claim for every OS release, filesystem or account; actual access is checked during audit initialization |
| configuration | Existing bounded/no-follow loader and strict schema/root/permission/approval/limit validation succeeded | No edits, migration, permission grants or automatic repairs |
| policy_integrity | Existing Policy constructor established canonical root handles and compiled exclusions | Runtime still revalidates; capability approval does not imply resource access |
| capabilities | Count derived from the same authorization used for tool discovery | Zero tools is WARN, not an automatic grant; keep it if intentional |
| git_executable | If Git inspection is permitted, existing trusted-path resolver locates an external candidate | No execution, version query, repository check or PATH value disclosure; missing optional Git is WARN |
| audit_storage | Existing Runtime initialized private audit storage and persisted its startup record | Corrupt/insecure/full/unavailable stores still fail closed; no history deletion or ACL repair |
| runtime_shutdown | Shutdown persisted its required audit record | A failed shutdown overrides ready=true even if startup passed |

Owner-disabled or ungranted Git is PASS/not_required without searching for an executable. Candidate presence alone does not prove a Git executable is usable; the actual `git_inspect` operation retains its metadata, timeout and helper restrictions.

## Output and exit compatibility

Report `schema_version` is1. Successful fields `health`, `configuration`, `policy`, `audit`, `mcp_tools` and `git_inspection` remain available. New fields include `scope`, `platform`, `findings`, `summary`, `git_candidate`, `runtime_lifecycle`, `not_assessed` and `limitations`.

`summary.status` is FAIL if a required check fails, otherwise WARN if a warning exists, otherwise PASS. Its pass/warn/fail counters describe performed findings, not all possible security checks. `not_assessed` explicitly lists named MCP clients, external servers, advisories, Git version/repository compatibility, tool execution and provider integrations. Neither a configured transport nor an effective tool count proves a connected client.

Exit0 means completed diagnostics with PASS or WARN. Exit1 means a required failure: stdout contains the structured FAIL report, and stderr preserves the existing safe error code/message (JSON with `--json`). Argument errors remain exit2. Check the process exit status as well as JSON; parsing a report does not turn a failed command into success. Failures before command dispatch, such as Tokio creation or stdout I/O failure, may prevent a complete report and remain nonzero errors.

`health.ready=true` is the successful initialization snapshot, retained for compatibility; `runtime_lifecycle=stopped` confirms Doctor already shut that invocation down. It does not discover a daemon. If shutdown audit persistence fails, health becomes unhealthy/ready=false and audit becomes failed. An earlier PASS audit-start finding may therefore coexist with a later FAIL shutdown finding; the overall result is FAIL.

## Existing audit side effects and safe remediation

As before, Doctor creates private `.anvilyn/audit.jsonl` when absent and appends runtime_start/runtime_stop metadata on successful operation. It is not a no-write permission simulation. Use `security inspect`/`security explain` for policy inspection without audit initialization.

Malformed configuration or failed policy construction stops before audit initialization. Existing insecure/corrupt stores are refused, preserving data and permissions. If capacity allows startup but not shutdown, the existing history and startup record remain, and Doctor fails; it does not erase evidence to make room. Stop affected runtimes and use an owner-approved backup/recovery procedure. This milestone implements no automatic recovery or broad ACL-reset command.

The process retains the launching account's OS rights. Application policy is not an OS sandbox or a boundary against same-user/admin attackers. Doctor does not certify release readiness, legal clearance, current dependency health or universal MCP/platform compatibility. Advisory/notice checks and human governance decisions remain separate maintainer work.

See the [tested walkthrough](../examples/doctor/README.md), [configuration guide](CONFIGURATION.md), [security limits](SECURITY.md) and [Windows audit policy](WINDOWS_AUDIT_SECURITY.md).

The application performs no explicit network requests. Configuration/root/PATH checks are filesystem operations: owner-selected network shares or mounted filesystems can still cause OS network access. Use local roots and trusted local PATH entries when offline operation is required. GitHub governance/advisory validation performed by a maintainer is separate from Doctor and is not run by this command.

## P1.3 native acceptance scope

Atc38cb76, actual Linux/Windows workspace and extracted-binary checks passed. Native process/API cases cover structured codes/severity, safe failure/remediation, unchanged configuration, audit corruption/permission refusal and shutdown capacity. Windows missing optional Git WARN/exit0 was actually executed. Unsupported-backend execution remains unverified, and not_assessed integrations remain unclaimed. Normal lifecycle audit writes are intentional; no repairs/grants were added. Exact source/runner/counts: ../ANVILYN_P1_3_NATIVE_SECURITY_ACCEPTANCE_REPORT.md.

## Guided onboarding consumer

P1.6 adds capability_decisions (null before policy validation, otherwise ten fixed operation names and the existing evaluator's allowed/code/explanation fields). This is an additive schema_version1 field; previous diagnostic fields and exit semantics remain. The count and decisions describe capability gates, not assessed resource access. `onboard` uses this same Doctor implementation for its guided summary and actionable steps, including actual lifecycle/audit behavior; `client preview CLIENT` does not initialize audit. See ONBOARDING.md.
