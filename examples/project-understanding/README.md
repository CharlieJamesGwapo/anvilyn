# Understand a project without executing it

This synthetic Node.js-shaped project is inspection data. It needs no Node/npm installation, dependencies, network, AI account or script execution. Git inspection is disabled; the default configuration permits the other nine read-only MCP tools.

From the ANVILYN repository root, with its reviewed binary on PATH:

```sh
anvilyn --config examples/project-understanding/anvilyn.toml onboard --json
anvilyn --config examples/project-understanding/anvilyn.toml inspect --json
anvilyn --config examples/project-understanding/anvilyn.toml context --json
anvilyn --config examples/project-understanding/anvilyn.toml client preview codex --json
anvilyn --config examples/project-understanding/anvilyn.toml audit --limit 20 --json
```

On Windows the built executable is `target/release/anvilyn.exe`; quote an absolute path according to your shell. Use a different preview selector for your actual client; review and merge only its native snippet. No settings or trust controls are changed automatically. Runtime/onboard/inspection commands write private lifecycle/invocation audit metadata; previews do not initialize or append audit.

Expected observations: onboard PASS, nine permitted tools, Node.js metadata from package.json, src/index.js in bounded context, git_inspect denied by the configured flag. Over MCP, project_tree with path ../ is denied. Automated tests add synthetic secret fixtures and verify no content enters audit or denied responses, while preserving the original configuration. See docs/ONBOARDING.md in the repository/candidate for full steps, limits and source-bound acceptance. Named-client connection and model/UI behavior are separate qualifications.

## Task-focused source view

From the repository checkout, run `anvilyn --config examples/project-understanding/anvilyn.toml context plan --task greeting --json`. Review src/index.js attribution, original line ranges, reasons and sanitized-source/excerpt hashes. This invokes the owner CLI with mandatory private audit, not Node, a model or a new MCP tool. Save full JSON only through an owner-reviewed redirect; context verify accepts a confined receipt path or bounded stdin. See ../../docs/CONTEXT_PLANNING.md for storage/privacy/budget/staleness limits.
