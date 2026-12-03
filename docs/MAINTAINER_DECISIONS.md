# Maintainer decision and evidence worksheet

P1.4 prepares decisions; it grants no authority or approval. All accountable people, private contacts, legal conclusions and publisher identities below remain **pending**. A successful CI run cannot fill these fields. No security settings were changed. The owner has authorized source pushes to main and verification only; publishing, signing, tags and deployment remain prohibited.

For each decision record: accountable human, decision date, source SHA, intended distributions/targets, reviewed evidence, explicit authorization and next review date. Keep confidential contact/custody information in an appropriate private record; link a safe public summary only after human review. Never put credentials or vulnerability details in this worksheet.

| Decision | Status | Evidence required before closing |
| --- | --- | --- |
| Security reporting and response | Pending | Administrator approval to enable GitHub private vulnerability reporting, named primary/backup responders, benign private notification test, triage/patch/disclosure responsibilities and realistic response expectations. Until verified, do not submit vulnerability details to public issues. |
| Conduct reports | Pending | Real private contact, accountable recipient, alternate recipient for conflicts, confidentiality handling and working delivery test. No email or person is inferred from the repository owner. |
| Default-branch governance | Pending | Owner-approved required checks/reviews, who can bypass them and why, administrator enforcement and emergency recovery process. Current read-only snapshot observes no protection/rules. Configuration requires separate authorization. |
| Distribution license treatment | Pending | Review all alternative/combined declarations and original notices, source equivalence limitations, actual linked and bundled components on every intended target, chosen treatment and contribution permissions. Notice completeness is technical evidence only. Root MIT unchanged. |
| Publisher authenticity | Pending | Intended signing/provenance method, verifier identity, trusted workflow/repository/ref, key or identity custody, recovery/revocation and independent verification procedure. No signer selected and no signing/publication authorized. |
| Independent security assurance | Pending | Reviewer scope, tested source/target identity, findings and disposition appropriate to intended release claims. Internal tests are separate evidence. |
| Intended-client acceptance | Pending | Version/OS-specific real client flows, invocation/approval behavior, observed limits and remaining untested flows; use CLIENT_VALIDATION.md. Protocol tests do not establish universal client compatibility. |
| Funding | Inactive; human choice pending | Choice to remain inactive is valid; any future recipient requires owner approval and verification. No sponsor enrollment or payment entitlement implied. |

## Onboarding and handoff

Read SECURITY.md, CODE_OF_CONDUCT.md, CONTRIBUTING.md, GOVERNANCE.md and MAINTAINERS.md first. Verify checkout origin/branch/HEAD and start with least repository access needed. Administration, source write, signing and publication are distinct grants. Use the pinned Rust toolchain plus Rust1.89, Python3.9+, Git, authenticated gh for read-only remote evidence and Actionlint. Never share tokens or signing keys in issues, chat, logs or CI artifacts.

Run the shared CI checks and strict notice inventory before proposing source changes. Use [workflow structure](WORKFLOW_STRUCTURE.md) for actual workflow/job names: Native checks (ubuntu-latest), Native checks (macos-latest), Native checks (windows-latest); Rust1.89 minimum jobs on Ubuntu/Windows; Strict dependency audit and notice inventory; PR dependency vulnerability review on PRs. Native downloaded-artifact verification is a separate exact-SHA release gate. These are a review inventory, not configured protection or an owner-selected required-check policy. Recheck names against the actual run before any separately approved settings change.

## Release decision record

Record exact commit, source inventory/hash, clean status, CI/security/native run URLs and command evidence, advisory database revision, artifact IDs/hashes, payload/notice review and outstanding limitations. P1.4 closes two notice **collection** gaps; it cannot close any of the human decisions above. Record separate human approval for release scope and separately authorized signing/tag/publication operations. See RELEASE_CHECKLIST.md and RELEASE_SIGNING.md. This worksheet intentionally cannot turn `public_release_ready` true.

## P1.5 review packet

Use [MAINTAINER_HANDOFF.md](MAINTAINER_HANDOFF.md) for read-only onboarding and a fictional security/conduct tabletop, and [CLIENT_TESTING.md](CLIENT_TESTING.md) for scoped client evidence. These procedures assign no people or approval; every pending decision above remains pending. Real private notification tests/settings changes require separate owner authorization.
