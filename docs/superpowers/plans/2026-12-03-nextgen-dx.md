# Next-generation release: focused developer experience increment

The owner requests source changes, examples, measured performance and a staged expansion plan. Earlier explicit approval to commit/push all changes to main remains applicable; the new brief permits pushes when explicitly authorized. No publication, signing, tags, public release artifacts, deployment or unrelated repository changes.

1. Finish Milestone8C native execution and preserve/fix actual failures. Do not mark acceptance from compilation.
2. Inventory the CLI, diagnostics, examples, configuration and extension/MCP boundaries. Produce ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md covering requested deliverables with implemented/partial/planned/deferred labels and P0–P4 priorities.
3. Add a pure deterministic capability explanation result; authorization uses the same evaluator without changing decisions/error behavior. Explain allow, unknown capability, missing grant, file-read disabled and Git disabled. No raw paths/arguments/secrets.
4. Add owner CLI `security inspect` and `security explain OPERATION` before runtime initialization. Report actual configured policy/fixed ceiling and unsupported subsystems honestly. No tool execution, audit creation, permission modification, approval grants or claims of path/MCP connectivity validation.
5. Write failing policy/process tests first: default/restricted/unknown decisions, equivalence to authorization, no secret echo, no audit/config mutation and invalid-config rejection. Preserve existing CLI/MCP behavior.
6. Add a tested tutorial, a compile-tested example and local standard-library benchmark methodology. Measure startup/inspector/doctor/inspection on this machine; do not invent CPU/memory/workflow/provider benchmarks.
7. Run full local checks, MSRV/Windows compilation, push and execute native CI for the exact revision. Update/push TASKS/CHANGELOG/validation evidence. Distinguish native acceptance, named-client history and human release gates.

Acceptance: identical existing allow/deny decisions, explanations from the actual evaluator, no new runtime authority, existing JSON conventions, real synthetic examples, recorded measurements and checks, legitimate native failure fixes, advanced features remain proposals.
