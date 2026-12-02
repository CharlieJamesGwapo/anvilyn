# Maintainer setup before public distribution

Repository selection, private reporting contacts and release identity remain owner decisions. This guide prepares those decisions; no repository settings, sponsorship account or signing identity has been configured by writing it.

The initial preparation check found no remote. The owner has since created [CharlieJamesGwapo/anvilyn](https://github.com/CharlieJamesGwapo/anvilyn), selected `main`, and explicitly authorized committing/pushing source and running verification workflows. Local source and macOS client evidence remain useful, but cannot establish that a GitHub-hosted job executed.

## Repository and hosted evidence

The source repository is `CharlieJamesGwapo/anvilyn`, its default branch is `main`, and the owner explicitly authorized source commits/pushes and verification CI on 2026-12-03. That approval does not authorize public releases, tags, signing or deployment. Use the recorded source revision and actual run evidence when reviewing a candidate.

For the native-validation workflow, retain a run URL and the exact commit, workflow revision, runner OS/architecture, toolchain and conclusion. The Linux and Windows build jobs must complete their native checks, upload the candidate packages, and download the exact uploaded immutable artifact ID into a fresh directory and execute only its extracted binary. Review each result separately. A configured workflow, uploaded archive, cross-target `cargo check`, or successful macOS run is not a native Linux/Windows execution result.

Inspect the downloaded artifacts and their recorded hashes against the build outputs. Confirm that the verifier ran the extracted executable rather than a local source-tree build. Preserve the logs and evidence files from the same run. A dirty local source snapshot must remain labeled with its base revision and dirty status; it cannot be substituted for the committed revision that a hosted workflow checks out.

## Private vulnerability reporting

Repository inspection on 2026-12-03 returned `enabled: false` for private vulnerability reporting. An administrator still needs to enable GitHub private vulnerability reporting under the repository's security settings. GitHub currently documents **Settings → Advanced Security → Private vulnerability reporting**. After enablement, confirm that **Report a vulnerability** is available on the repository's Security/Advisories page. Source: [GitHub's repository-level setup guide](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository).

No repository rulesets or legacy `main` branch protection were configured at inspection. Maintainers should review and establish the documented required checks before accepting outside contributions. Secret scanning and push protection were enabled; Dependabot security updates were disabled. No settings were changed during verification.

Name the people who will receive and triage reports, configure notifications, and choose a response policy that they can sustain. Verify the channel with a benign coordinated test rather than a real exploit or credentials. Update the root `SECURITY.md` with the actual reporting route only after it works. If private GitHub reporting is unavailable for the selected repository, establish another real private channel before public distribution; do not invent an email address or ask reporters to disclose vulnerabilities publicly.

A separate private code-of-conduct reporting contact also needs an accountable recipient. A security advisory endpoint alone does not resolve conduct-reporting responsibilities.

## Optional funding

`.github/FUNDING.yml` is intentionally inactive. Leaving it inactive is an acceptable owner decision and does not restrict functionality.

To enable funding later, choose a real, owner-approved recipient and verify its account/profile before adding an active entry. GitHub supports repository funding links through `.github/FUNDING.yml`; account enrollment and a repository sponsor button are separate setup steps. See [GitHub Sponsors](https://docs.github.com/en/sponsors/getting-started-with-github-sponsors/about-github-sponsors) and [repository funding configuration](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/displaying-a-sponsor-button-in-your-repository). Sponsorship remains voluntary, and essential ANVILYN functionality remains free under MIT.

## Decisions still requiring a maintainer

| Decision | Concrete completion evidence |
| --- | --- |
| Repository and upload authority | Actual owner/repository URL, reviewed revision and explicit approval for the intended remote action |
| Native Linux/Windows acceptance | Successful run/job URLs and downloaded-package execution evidence tied to that same revision |
| Private security reporting | Working private route, named responders, tested notifications and updated `SECURITY.md` |
| Conduct reporting | Real private contact and responsible recipient |
| License review | Resolved four notice gaps and a recorded review of the final target distributions; see [LICENSE_REVIEW.md](LICENSE_REVIEW.md) |
| Publisher identity | Chosen signing/provenance method, expected verifier identity and reviewed workflow/key custody; see [RELEASE_SIGNING.md](RELEASE_SIGNING.md) |
| Funding | Recorded choice to remain inactive, or verified owner-approved recipient and working funding link |

No security-audit conclusion, license clearance or native hosted-CI success is implied by these preparation documents. The current client evidence remains scoped to [CLIENT_VALIDATION.md](CLIENT_VALIDATION.md).
