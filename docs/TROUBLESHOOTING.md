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
