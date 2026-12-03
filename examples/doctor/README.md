# First offline readiness check

Purpose: initialize a small local project, diagnose readiness, inspect it and review its actual permissions without a provider account. Prerequisites: a source-built ANVILYN binary on PATH, or use the absolute `target/release/anvilyn` path (`anvilyn.exe` on Windows). No Rust knowledge is needed to run an already-built binary; source-build requirements remain in the installation guide.

In an empty owner-controlled working directory:

```sh
anvilyn init
anvilyn doctor --json
anvilyn inspect --json
anvilyn security inspect
```

Expected: init creates a read-only configuration and refuses overwrite. Doctor returns findings and a ready initialization snapshot, then shuts down. Inspect returns bounded recognized project metadata (an empty project need not have manifests). Security inspection lists the10 known tools and their effective decisions. Missing optional Git may produce WARN without failing readiness.

For a deterministic narrower example, copy this directory's `anvilyn.toml` into a fresh owner-controlled working directory instead of running init. It permits only project_inspect/capabilities_list and disables optional Git inspection. Run the same doctor/inspect/security commands. Doctor's selected fields are `configuration="valid"`, `policy="read_only"`, `audit="ready"`, `mcp_tools=2`, `summary.status="PASS"`; git_candidate is not_required. Additional diagnostic fields/counters are present. Do not overwrite an existing owner configuration to try the sample.

Doctor and inspect create private audit storage and append fixed lifecycle/operation metadata. Neither changes configuration, grants permissions, installs tools or contacts a model. Security inspection alone does not initialize audit state. Read the remedies on a FAIL result and preserve history; no automatic permission repair is performed. Doctor does not test a remote client or dependency advisory service.

Validation: `cargo test -p anvilyn-cli --test doctor` runs the actual binary in temporary projects. The example test copies the real configuration into a temporary directory, checks its expected findings, invokes read-only inspection and confirms the file is unchanged. No test writes audit state into this example directory.
