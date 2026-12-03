# Maintainer roles and onboarding

The repository is hosted under the owner-provided account [CharlieJamesGwapo](https://github.com/CharlieJamesGwapo/anvilyn). This is repository metadata, not an invented roster of people or an on-call commitment.

| Responsibility | Required work | Named human / verified route |
| --- | --- | --- |
| Repository administration | Access review, branch controls, safe CI permissions, recovery | Pending explicit assignment/acceptance |
| Security response | Private reports, triage, reproduction, coordinated fixes/advisories | GitHub private reporting intended; responders/notifications pending |
| Code of conduct | Private reports, confidentiality, recusal/appeal handling | Contact and recipient pending |
| Release approval | Freeze source/bytes, review native/security/license evidence, authorize publication | Approver pending; no publication authorized |
| Signing/provenance | Identity/custody, verifier policy, recovery/revocation | Method and identity pending; no signing authorized |
| License/notice review | Copyright, contributor permissions, exact distribution obligations | Human/legal review pending |

## Onboarding checklist

1. Read [architecture](docs/ARCHITECTURE.md), [security boundaries](docs/SECURITY.md), [governance](GOVERNANCE.md) and [workflow structure](docs/WORKFLOW_STRUCTURE.md).
2. Obtain only the repository access needed for the accepted role. Do not share personal tokens or put credentials in configuration, logs, fixtures or artifacts.
3. Run local checks and inspect actual native evidence. A compiler check is not platform execution; a model/source review is not an independent security audit.
4. With appropriate owner authority, review effective branch rules/required checks and private reporting. Use the [read-only readiness snapshot](docs/MAINTAINER_READINESS.md) to identify missing evidence; it grants no approval.
5. Verify a benign private reporting/notification flow and document named responsibilities before promising a support SLA. No operational contact is supplied by this file.
6. Review final [license inputs](docs/LICENSE_REVIEW.md), [signing decisions](docs/RELEASE_SIGNING.md) and [release checklist](docs/RELEASE_CHECKLIST.md). Keep funding inactive until an approved recipient exists.

Only the owner/authorized human process can fill pending identities, grant administrative access or approve a release. This milestone changes no repository settings and sends no invitations or messages on behalf of maintainers.

P1.5 adds the [handoff packet/tabletop](docs/MAINTAINER_HANDOFF.md) and [scoped client procedure](docs/CLIENT_TESTING.md). Every named role/contact/approval remains pending; this preparation does not send external reports or change access/security settings.
