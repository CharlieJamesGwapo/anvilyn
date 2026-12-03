# Simulate two capability requests

Use a source-built ANVILYN binary from the [installation guide](../../docs/INSTALLATION.md). Copy this directory's `anvilyn.toml` and `workflow.json` into a fresh owner-controlled local directory. Do not overwrite an existing configuration. From that directory:

```sh
anvilyn doctor --json
anvilyn security inspect --json
anvilyn policy simulate workflow.json --json
```

Doctor checks actual startup/shutdown and writes private lifecycle audit records. Security inspection and simulation do not initialize runtime or audit. The example simulation returns exit0, `simulation=true`, `scope="capability_gate_only"`, summary allowed2/denied0/approval_required0, and approval_granted=false. It does not inspect the project or run either operation.

A denied request can be supplied through stdin:

```sh
printf '%s\n' '{"schema_version":1,"steps":[{"capability":"project_tree"}]}' | anvilyn policy simulate - --json
```

Expected exit1 with a structured denied report on stdout and a safe permission_denied error on stderr. The missing permission is capability_grant. Nothing is granted or repaired. In PowerShell, the JSON string can be piped directly instead of using printf.

This format is a bounded list of capability requests, not an executable workflow. Arguments, commands, imports, URLs, approval claims and extra fields are rejected. Allowed capability gates do not establish resource access, integration availability, audit readiness or eventual execution success. There is no approval engine; unsupported operations are denied rather than shown as pending approval.

The actual files are exercised by `cargo test -p anvilyn-cli --test simulation`. See [policy simulation](../../docs/POLICY_SIMULATION.md) for limits, exits and safe file/stdin rules.
