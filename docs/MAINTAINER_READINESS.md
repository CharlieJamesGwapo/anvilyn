# Maintainer readiness snapshot

Milestone 8C adds a repeatable, read-only check of GitHub controls and local release-review inputs. It does not enable settings, establish contacts, approve licenses, choose a publisher identity, sign artifacts or authorize publication.

Run from a trusted checkout with Python 3.9+ and an authenticated, trusted `gh` executable on `PATH`:

```sh
python3 scripts/maintainer_readiness.py --repository CharlieJamesGwapo/anvilyn
```

The JSON is written to standard output. `--root PATH` selects local review inputs; it does not change the selected remote repository. To retain evidence, redirect standard output to an existing ignored `work/` directory. Preserve the process exit code separately. No credential, raw API response or `gh` diagnostic is copied into the report.

| Exit | Meaning |
| --- | --- |
| `0` | All automated snapshot checks passed. Manual review remains required; `public_release_ready` is still `false`. |
| `1` | Complete API evidence was collected, but technical blockers or unreadable local review inputs remain. |
| `2` | Remote/API evidence was unavailable, malformed or mismatched; no readiness conclusion is possible. |

An invalid command line is also rejected with the standard argument-parser exit `2`. The checker intentionally offers no approval override or flag to turn a technical result into public-release authorization.

## What is checked

The checker explicitly uses GitHub REST **GET** requests for the requested repository, its actual default branch, private vulnerability reporting, the effective rules applying to that branch, and its legacy branch protection. It verifies repository/branch identities and records the remote branch SHA. A `404` is treated as absent legacy protection only when the response specifically says `Branch not protected`; a generic `404`, authentication failure or unavailable endpoint is an evidence failure.

Private reporting must be enabled. Secret scanning and secret-scanning push protection must explicitly report `enabled`; omitted feature data remains unknown and blocks the check. An absence of default-branch protection and effective rules blocks the snapshot. The presence of a rule/protection does not establish suitable required checks, bypass restrictions, review requirements or administrator enforcement: those remain a manual policy review. Effective rules are fetched in bounded pages (100 per page, at most ten requests; a full final page fails closed). They come from the branch-specific endpoint, so a ruleset for another branch cannot establish protection of the selected branch. GitHub documents [repository security metadata](https://docs.github.com/en/rest/repos/repos#get-a-repository), [private reporting status](https://docs.github.com/en/rest/private-vulnerability-reporting/private-vulnerability-reporting#get-private-vulnerability-reporting-status-for-a-repository), [effective branch rules](https://docs.github.com/en/rest/repos/rules#get-rules-for-a-branch), and [legacy branch protection](https://docs.github.com/en/rest/branches/branch-protection#get-branch-protection).

Local inputs include the lockfile, collected notices, project license, security and conduct policies, funding file, maintainer setup, license review, signing preparation and client evidence. The output records exact byte counts and SHA-256 digests. These hashes identify the reviewed local inputs; they do not establish a clean checkout or equality with the remote branch SHA. Exact-revision CI acceptance remains the responsibility of [release validation](RELEASE_VALIDATION.md) and `scripts/release_gate.py`.

Registry package identities are read from Cargo-generated lockfile blocks without running Cargo, build scripts or Git. The reader accepts the generated identity-string syntax and fails the inventory check on unsupported syntax. The existing `check_notices.py` inventory reconciles those package/version pairs against the notice rows. Coverage mismatch, invalid referenced text/digests and any explicit missing-text row block the check. Raw newline bytes are retained. `observations.notice_inventory` reports block count, completeness/integrity and `legal_approval: false`. A matching inventory does not establish legal sufficiency. Local inputs now require [MAINTAINER_DECISIONS.md](MAINTAINER_DECISIONS.md), a concrete pending human evidence worksheet.

Funding is observed independently. A comment-only or empty funding file is inactive and acceptable. Any active content requires the owner to verify its intended recipient; the script neither parses every YAML form nor verifies account ownership or sponsor enrollment. Funding is optional and does not grant product privileges.

## Findings on 2026-12-03

The real authenticated check of `CharlieJamesGwapo/anvilyn` returned exit `1`:

- Private vulnerability reporting: disabled.
- Default branch `main`: unprotected; effective branch rules empty; no legacy branch protection.
- Secret scanning and secret-scanning push protection: enabled.
- Funding: inactive.
- P1.4 notice rows:158 locked registry packages,96 verified raw text blocks and zero explicit missing-text gaps. Both winapi GNU0.4.0 supplements now have full original-member source equivalence and raw upstream license provenance. The unique publishing checkout remains unidentified; legal approval remainsfalse. The `r-efi` published `AUTHORS` and `valuable` exact-revision upstream license were collected with provenance in [license review](LICENSE_REVIEW.md); this resolves collection gaps only, not legal review.

These are dated observations, not assertions that remote settings remain unchanged. Re-run the check before a release decision. No remote settings were changed by this checker or its verification.

## Manual evidence still required

Every snapshot reports the following reviews as `unreviewed`. The checker does not infer completion from prose, contact-shaped strings, existing source approval or successful CI:

| Review | Completion evidence |
| --- | --- |
| Security responders | Named accountable recipients, functioning private report flow and benign notification test; update [security policy](../SECURITY.md) once verified. |
| Conduct reporting | Real private contact, responsible recipient and conflict handling; see [code of conduct](../CODE_OF_CONDUCT.md). |
| Branch policy | Owner-approved required checks, review and bypass policy on the intended default branch. |
| License treatment | Review of collected provenance, combined/alternative declarations and exact target distributions; see [license review](LICENSE_REVIEW.md). |
| Publisher identity | Owner-selected signing/provenance policy, expected verifier identity, custody/recovery and separate authorization; see [signing preparation](RELEASE_SIGNING.md). |
| External security | Independent assurance appropriate to the intended distribution; internal tests are separate evidence. |
| Client acceptance | Version-scoped evidence for intended clients, including outstanding broader interactive flows; see [client validation](CLIENT_VALIDATION.md). |

Keep actual owner decisions and verification evidence with the reviewed release record. Passing this snapshot does not close those reviews. The existing [maintainer setup guide](MAINTAINER_SETUP.md) describes accountable reporting, funding and release identity decisions.

## Verification

```sh
python3 -m unittest discover -s scripts/tests -p test_maintainer_readiness.py -v
python3 -m unittest discover -s scripts/tests -v
```

Tests exercise disabled/unknown remote controls, repository mismatch, effective-branch scope, exact absent-protection semantics, unavailable/malformed API evidence, notice gaps and mismatch, missing files, optional funding, CLI exit behavior and the distinction between automated checks and manual approval. API transport is replaced only at the subprocess boundary; evaluation and inventory reconciliation use real temporary local files. Tests do not require network access or mutate repository settings.

## P1.5 handoff evidence

The [maintainer handoff](MAINTAINER_HANDOFF.md) and [client procedure](CLIENT_TESTING.md) make pending reviews actionable without inferring completion. An isolated client pass cannot enable private reporting, configure branch policy, assign responders, establish legal clearance or select a publisher. All seven human reviews remain unreviewed; public_release_ready staysfalse. Native protocol tests and actual named-client results remain separately scoped.
