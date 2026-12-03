# Local diagnostics and simulation troubleshooting

Run `anvilyn doctor --json` for actual initialization findings. It writes normal private lifecycle audit records and stops the runtime; see [Doctor](DOCTOR.md). Preserve rejected audit history and ACLs. Do not delete/reset records or broaden permissions just to obtain PASS.

For `policy simulate`:

| Symptom | Action |
| --- | --- |
| configuration_error / missing config | Supply a real reviewed --config file or initialize a fresh project deliberately; simulation will not create one or substitute default grants |
| permission_denied with a simulation report | Read authorization.code and missing_permissions; the owner must review any intended change. Unsupported operations cannot be enabled by approval claims |
| permission_denied without a report | Check the relative input path, file_read, exclusions, regular-file/no-link requirement and configured read bound; with reads disabled, supply bounded JSON on stdin using - |
| invalid_input | Check schema1, exact fields, one complete JSON document,64KiB/128-step/64-byte-name bounds; remove arguments/imports/approval assertions |
| stdin command waits | Supply the complete JSON and close stdin/EOF; simulation is not a streaming or remote-input service |
| simulated allow but real invocation fails | Resource/argument/integration/audit checks were not simulated. Inspect the actual safe invocation error and Doctor findings; do not treat the report as a grant |

Errors omit raw input, selected paths and SDK details. Preserve safe error codes, process exits and source identity when reporting a reproducible issue. Use the reporting procedure in [SECURITY.md](../SECURITY.md); no private contact is invented here. Current reporting/governance blockers are recorded separately in validation reports.

## P1.8 audit health/recovery

Inspect existing audit storage with audit health --json. Missing storage is not created; insecure or inaccessible storage is never repaired. Busy means the one-second lock deadline, not permission to bypass locking. Over16MiB requires separate owner forensic handling. For corrupt/full logs, stop sessions and review the CLI_REFERENCE.md snapshot-before-reset procedure. Consent/hash/collision failures preserve active bytes before the reset boundary; later failures are uncertain and all private evidence must be kept. No delete/retry/ACL-relaxation workaround is automatic.

### Selected audit verification returns exit1

Read its fixed status/code. `invalid_request`: explicitly select1–16unique active/snapshot sources with strict labels. `missing`: the active lock anchor or selected snapshot/intent is missing; arbitrary copied archives are not imported. `busy`: stop competing sessions and decide whether to rerun; the command performs no automatic retry/repair. `inspection_limit`: keep evidence and arrange owner forensic handling of files over16MiB/source or32MiB/selection. `insecure_or_unavailable`: permissions, receipt integrity or safe I/O could not be verified; do not relax controls or delete files. `invalid_records`: selected raw preservation may be correct but one or more records violate metadata schema. The command never repairs history and reports no partial success on unavailable evidence. Check `audit health` separately for write capacity. Keep reports private if sizes/counts are sensitive; checks do not prove authenticity/completeness or reset completion.
