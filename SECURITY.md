# Security policy

ANVILYN v0.1 is under active development. No independent security audit or complete filesystem sandbox certification is claimed. The supported security model and operational limitations are documented in [docs/SECURITY.md](docs/SECURITY.md).

## Reporting a vulnerability

Do not post credentials, private project content or working exploitation details in public issues. The source repository is [CharlieJamesGwapo/anvilyn](https://github.com/CharlieJamesGwapo/anvilyn). A private vulnerability-reporting channel and maintainer security contact must still be enabled/verified before a public software release. Do not use public issues to disclose sensitive reports. The owner setup and notification checks are described in [docs/MAINTAINER_SETUP.md](docs/MAINTAINER_SETUP.md).

When a maintainer publishes a repository with GitHub private vulnerability reporting enabled, use that repository's **Security → Report a vulnerability** flow. Until a private channel is available, obtain one directly from the maintainer distributing this checkout before sending sensitive information. No response-time commitment is made without an operating maintenance team.

A useful private report includes the affected source revision, operating system and filesystem, minimal synthetic reproduction, expected and observed access, and whether the attacker controls project files, configuration or the local account. Use fake data and explain the impact without sharing personal files.

## Supported versions

There is no published support matrix yet. v0.1.0 is the initial release candidate; fixes should be verified against the current source revision. Maintainers must document supported released versions when public releases begin.

## Maintainer release preparation

Native platform validation and release identity are separate from an independent security review. Follow [release signing preparation](docs/RELEASE_SIGNING.md) and [dependency notice review](docs/LICENSE_REVIEW.md) for their specific unresolved decisions. No signing identity or private reporting endpoint is asserted until the owner configures and verifies it.

## Current readiness snapshot

GitHub private vulnerability reporting is the intended reporting mechanism, but the read-only 2026-12-03 inspection found it disabled. Security responders, notification ownership, a private conduct contact and a sustainable response policy remain **pending human assignment**. This work changes no repository settings and invents no contact address. See [maintainer readiness](docs/MAINTAINER_READINESS.md), [responsibilities](MAINTAINERS.md) and the [threat model](THREAT_MODEL.md).

The Windows audit ACL implementation passed source-bound native Windows acceptance; this is engineering evidence, not an independent security audit. Follow [Windows audit security](docs/WINDOWS_AUDIT_SECURITY.md); do not treat its cross-compilation results as native security verification.
