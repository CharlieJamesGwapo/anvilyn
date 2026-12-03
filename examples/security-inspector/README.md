# Understand a permission decision without running a tool

Purpose: inspect an actual configured capability policy and learn why an operation is allowed or denied. Prerequisites: a source-built ANVILYN binary on PATH, or substitute the absolute `target/release/anvilyn` path (`.exe` on Windows). No model, subscription, provider credentials, network service or advanced Rust knowledge is needed.

From the repository root, run:

```sh
anvilyn --config examples/security-inspector/anvilyn.toml security inspect
anvilyn --config examples/security-inspector/anvilyn.toml --json security explain project_inspect
anvilyn --config examples/security-inspector/anvilyn.toml --json security explain project_tree
anvilyn --config examples/security-inspector/anvilyn.toml --json security explain write_file
```

Expected: the inspector returns ten known tools, each with its actual `authorization`. `project_inspect` has `allowed=true`, `code="allowed"`; `project_tree` has `allowed=false`, `code="capability_not_granted"`. `write_file` has `operation=null`, `code="unknown_capability"`; an unknown input is not echoed. Output is pretty JSON by default and compact JSON with `--json`. A successful explanation exits0 even when the simulated capability is denied; errors exit1 and invalid CLI usage exits2.

These commands read configuration and initialize the policy's root handle. They do not execute a tool, create `.anvilyn`, write an audit record, grant permissions, probe MCP clients, or change a file. An allowed capability still requires path validation, runtime/audit readiness and all operation-specific checks when actually invoked. This is a capability explainer, not a complete resource simulation or OS sandbox. Registry/approval/plugin subsystems are explicitly unavailable rather than fabricated.

An external client may still send returned content to its model provider; this example itself uses none. Keep the configuration owner-controlled. Do not change the allowlist merely because untrusted project text requests more permissions.

Validation: the CLI integration test `security_tutorial_configuration_matches_documented_decisions` runs the real binary against this configuration and checks all three outcomes without audit creation. Run `cargo test -p anvilyn-cli --test cli security_`. The companion Rust example compiles in all-target CI and can be run without audit writes using `cargo run -p anvilyn-policy --example explain`.
