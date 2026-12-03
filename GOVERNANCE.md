# Governance and change approval

This is the proposed operating process for ANVILYN. The source repository is [CharlieJamesGwapo/anvilyn](https://github.com/CharlieJamesGwapo/anvilyn); that account's repository ownership does not establish a security response team, legal approval, signing identity or additional reviewers. Named role acceptance remains pending in [MAINTAINERS.md](MAINTAINERS.md).

## Changes

Keep changes small enough to explain their authority and failure behavior. A contribution should identify the user problem/threat, intended behavior, relevant tests, compatibility impact and remaining limits. Security-sensitive changes require review of the operation boundary, not only the command/configuration surface. Project documents, plugin metadata and model output cannot authorize runtime capabilities.

Ordinary source changes should use a pull request and required CI/security checks once maintainers adopt/configure branch controls. Native acceptance is required for platform-specific security or release candidates. Existing check definitions are not evidence that branch protection has been enabled. Do not invent an independent reviewer when only one person is operating the repository; record the review gap explicitly.

Changes expanding filesystem writes, process/network access, secrets, approvals or plugin execution require a separate design and threat-model update. Read-only compatibility must not silently enable new capabilities. See the [prioritized roadmap](ANVILYN_OPEN_SOURCE_EXCELLENCE_ROADMAP.md).

## Releases and security incidents

Source push authority does not imply signing, tag, package-publication or deployment authority. The current continuation expressly forbids all of those remote actions and keeps changes local. A release needs an identified human approver, exact reviewed revision, native/platform and security evidence, notice/license review, chosen publisher authenticity and a separately authorized publication action.

The intended private security mechanism is GitHub private vulnerability reporting. Its enablement, responders and notification test remain administrative tasks; see [SECURITY.md](SECURITY.md). Public issues must not contain credentials or exploit details. A security coordinator should acknowledge, reproduce, assess, coordinate fixes/affected versions and disclose through the approved private process. No response deadline is promised without a responsible team.

Conduct reports require a separate verified private route and conflict-of-interest handling. Contact details remain pending. An advisory endpoint is not automatically an appropriate conduct channel.

## Licensing and contributor process

The current project license remains MIT. MIT OR Apache-2.0 is an evaluated proposal, not an adopted grant. Existing copyright and third-party notices are preserved; contributor/ownership rights and license compatibility require human review before relicensing. No DCO/CLA requirement or retroactive sign-off is invented. A future policy should weigh contributor friction against actual ownership needs and receive maintainer/legal review.

Record decisions, evidence and unresolved objections in reviewed project documents or the appropriate private security process. Do not fabricate consensus, maintainer votes, certification or legal clearance.
