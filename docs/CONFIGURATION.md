# Configuration reference

The owner selects an `anvilyn.toml` with `--config`. Without that option, the CLI loads `./anvilyn.toml` when present, or uses safe defaults rooted in the current directory when absent. An explicitly requested missing configuration is an error. Use an absolute configuration path in client launch settings so client working-directory changes cannot select another project. Configuration is strict: unknown fields, malformed TOML, invalid types and unsupported elevation requests fail startup.

A relative `filesystem.root` resolves against the configuration file's directory, not the client process's working directory. The canonical root must stay inside that directory. Parent traversal is rejected. Configuration files must be regular, non-symbolic UTF-8 files of at most 64 KiB. Keep them owner-controlled.

## Example

```toml
[project]
name = "example"
profile = "development"

[filesystem]
root = "."
read_only = true
excluded = ["dist", "coverage", "private-notes/**"]

[permissions]
file_read = true
file_write = false
git_inspect = true
git_commit = false
shell_execution = false
network_access = false
capabilities = [
  "project_inspect", "project_tree", "project_search", "project_context",
  "capabilities_list", "capabilities_inspect", "skills_list",
  "skills_validate", "git_inspect", "audit_recent"
]

[approval]
require_before_write = true
require_before_execute = true

[limits]
max_depth = 6
max_entries = 1000
max_file_bytes = 262144
max_results = 100

[skills]
paths = ["skills", ".agents/skills", ".claude/skills"]
```

The profile is descriptive metadata; it does not activate a different privilege level. Omitted fields use safe defaults. `filesystem.excluded` defaults to an empty owner list, while hard exclusions always remain enforced.

## Fields and bounds

| Field | Default | Validation/effect |
| --- | --- | --- |
| `project.name` | `project` when loading an otherwise empty config | 1–128 printable bytes |
| `project.profile` | `development` | 1–128 printable bytes |
| `filesystem.root` | `.` | Existing canonical directory inside config directory |
| `filesystem.read_only` | `true` | `false` rejected |
| `filesystem.excluded` | `[]` | At most 256 case-insensitive globs, each 1–256 printable bytes; matched against components and relative prefixes |
| `permissions.file_read` | `true` | Gates project/skill file access |
| `permissions.git_inspect` | `true` | Gates Git status operation |
| `permissions.file_write`, `git_commit`, `shell_execution`, `network_access` | `false` | Any `true` value rejected in v0.1 |
| `permissions.capabilities` | All ten fixed read-only tool names | Explicit allowlist; unknown and duplicate names rejected |
| `approval.require_before_write`, `require_before_execute` | `true` | `false` rejected; these fields do not introduce a mutation implementation |
| `limits.max_depth` | `6` | 1–12 |
| `limits.max_entries` | `1000` | 1–10,000; physical enumeration budget includes excluded entries |
| `limits.max_file_bytes` | `262144` | 1–1,048,576 per file |
| `limits.max_results` | `100` | 1–200 |
| `skills.paths` | `skills`, `.agents/skills`, `.claude/skills` | At most 16 bounded relative directories; no parent traversal |

An explicit empty capability list denies all tools. Removing `project_context` also removes the context resource and review prompt from discovery. A resource/prompt request still rechecks authorization at invocation time.

Hard exclusions include `.git`, `.anvilyn`, `.env*`, credential/config directories, key/certificate/database suffixes, build/dependency directories and nonportable device names. They apply inside nested directories and cannot be removed using this configuration. Consult the policy source and security guide for the current complete set.

`anvilyn config show` displays effective configuration. Do not put credentials into configuration metadata: ANVILYN does not require them. Environment interpolation is not a configuration feature. Owner-only skill installation flags authorize that explicit CLI operation; setting `file_write` or `network_access` in project TOML never authorizes it.

## Portable skill metadata

A discovered skill directory contains `SKILL.md` with YAML frontmatter followed by Markdown instructions. ANVILYN follows the [Agent Skills format](https://agentskills.io/specification) while applying stricter local import limits:

```markdown
---
name: example-skill
description: Review bounded project structure when a local project needs inspection.
license: MIT
---

Describe the read-only review workflow here.
```

Names must match their containing directory and use 1–64 lowercase ASCII letters, digits and single hyphens, with no leading/trailing or consecutive hyphens. Descriptions contain 1–1024 characters. Optional fields are `license`, `compatibility`, `metadata` (string-to-string mapping) and `allowed-tools`; unknown metadata keys are rejected. Frontmatter is capped at 16 KiB and the whole file at the configured read limit.

`allowed-tools` is untrusted metadata, not authorization. Validation reports duplicate names, format errors and heuristic risky-instruction warnings. Successful validation does not certify instructions as safe. Listing and inspection return metadata, not the full instruction body.

Install snapshots are bounded by the configured per-file/depth/entry ceilings and an 8 MiB total. Symbolic links, special files, excluded names and existing destination directories are rejected. Installation writes a hash receipt for imported files. A failure can leave an incomplete new destination; ANVILYN does not overwrite it or delete it automatically. Owner review/recovery is required before retrying that same name.

## Simulation input and configuration

The owner-only `policy simulate` command requires a real configuration and uses the existing validated policy without changes. A request file must satisfy file_read, confined relative path/no-follow/exclusion rules and max_file_bytes as well as the64KiB request ceiling. Use `-` stdin to evaluate capability requests with file reads disabled. No argument/approval declaration can widen the fixed read-only ceiling; disabled approval requirements remain invalid configuration. See [bounded policy simulation](POLICY_SIMULATION.md). Existing older commands retain their documented default-config behavior.
