# Roadmap

The current [Open-Source Excellence Roadmap](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md) inventories implemented and missing capabilities, threat boundaries, P0–P4 priorities and acceptance gates. Its next implementation step is P0 Milestone 8C: Windows private audit storage and maintainer readiness. New Windows code needs its own native acceptance; historical CI does not validate the local working tree. All current work remains local, uncommitted and unpushed.

## v0.1: local capability foundation

The initial scope is a local Rust runtime, STDIO MCP, ten read-only tools, bounded project context, central policy, portable skill metadata and owner-only installation, and metadata-only local audit storage. Release preparation includes documentation, CI and a manual artifact build workflow. See `TASKS.md` for execution evidence and unresolved checks.

## Next candidates

- Native CI results and verified integrations for each named MCP client.
- Independent review of filesystem boundaries, Git helper defenses and skill import handling.
- Explicit audit retention/rotation, including safe recovery from full or damaged logs.
- Safer support for linked Git worktrees and larger repositories without weakening confinement.
- More manifest metadata and measured performance under representative bounded fixtures.
- A separately reviewed approval protocol before exposing any mutation.
- Better Windows ACL handling and adversarial filesystem tests across platforms.

These are planning candidates, not delivery commitments. No cloud dependency, mandatory account, paywall for essential capabilities or arbitrary shell MCP tool is planned. Sponsorship must remain optional.

The [next-generation release plan](ANVILYN_NEXT_GENERATION_RELEASE_PLAN.md) develops the universal-DX, signature-feature, example, compatibility and accessibility tracks with a current feature inventory and measured local baseline. It complements the security-first Open-Source Excellence Roadmap.
