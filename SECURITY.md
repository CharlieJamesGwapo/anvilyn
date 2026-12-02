# Security policy

ANVILYN v0.1 is under active development. No independent security audit or complete filesystem sandbox certification is claimed. The supported security model and operational limitations are documented in [docs/SECURITY.md](docs/SECURITY.md).

## Reporting a vulnerability

Do not post credentials, private project content or working exploitation details in public issues. This source checkout has no configured public repository, security advisory endpoint or maintainer security email. A real private reporting channel must be established and verified before public release.

When a maintainer publishes a repository with GitHub private vulnerability reporting enabled, use that repository's **Security → Report a vulnerability** flow. Until a private channel is available, obtain one directly from the maintainer distributing this checkout before sending sensitive information. No response-time commitment is made without an operating maintenance team.

A useful private report includes the affected source revision, operating system and filesystem, minimal synthetic reproduction, expected and observed access, and whether the attacker controls project files, configuration or the local account. Use fake data and explain the impact without sharing personal files.

## Supported versions

There is no published support matrix yet. v0.1.0 is the initial release candidate; fixes should be verified against the current source revision. Maintainers must document supported released versions when public releases begin.
