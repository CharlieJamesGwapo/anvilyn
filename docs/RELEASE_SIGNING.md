# Release authenticity and signing preparation

> Authorization update, 2026-12-03: the owner now authorizes committing/pushing all project changes to main and running native Linux/Windows CI, including fixes and validation evidence. This supersedes the local-only restriction described below. Publishing, signing, tagging and deployment remain prohibited. Native results for the new committed source are pending; earlier evidence retains its recorded scope.

The current candidate has hashes and package verification metadata. Those establish consistency with the recorded bytes; they do not establish who published them. No signing key, signing account, artifact attestation or release signature was created by this preparation work.

## Choose the trust claim first

| Approach | What a verifier can establish | Maintainer decisions |
| --- | --- | --- |
| GitHub build-provenance attestation | The artifact digest is associated with an accepted GitHub workflow/repository identity and its build provenance | Actual repository, allowed workflow/ref, workflow permissions, verification policy and retention |
| Detached archive signature, such as a Sigstore bundle | The archive bytes were signed by an accepted identity or key | Expected identity/issuer or trusted public key, authorization to sign, key/identity custody and recovery |
| Native platform signing | A platform-specific executable/signing identity relationship | Platform certificates/accounts, signing and verification procedure, revocation and any notarization requirements |

These mechanisms have different scopes and may be combined. None certifies that the software is vulnerability-free, resolves dependency notices, or substitutes for executing native acceptance tests.

GitHub documents build-provenance attestations and the associated OIDC/attestation workflow permissions in its [artifact-attestation guide](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations). Adding those permissions is a separate owner-reviewed change; existing read-only workflow permissions must not be silently broadened.

Sigstore documents identity-based and key-based blob signing, with verification metadata retained in a bundle. See [signing files](https://docs.sigstore.dev/cosign/signing/signing_with_blobs/) and [verifying signatures](https://docs.sigstore.dev/cosign/verifying/verify/). No signer account, identity, key fingerprint or service URL specific to ANVILYN is declared here.

## Evidence to freeze before signing

Record the reviewed source revision and dirty status, `Cargo.lock` digest, workflow revision, native build/verification run and job URLs, target/architecture, toolchain, package filenames and SHA-256 digests. Include the source archive and required notices in the review. The selected package must be the exact immutable artifact ID downloaded to a fresh directory and then extracted/executed by the native verification step.

Review the actual archive contents and executable behavior, then choose the exact final bytes to sign or attest. Signing, repacking, notarization or other transformations may change bytes: calculate final hashes afterward and reverify the final distributed package. Keep the associated signature/bundle/provenance linked to those final digests. Do not reuse evidence for an earlier or differently packaged candidate.

Publish the expected repository/workflow or signer identity through an owner-controlled channel that consumers can independently verify. A checksum and signature fetched from an untrusted replacement location do not by themselves tell consumers which identity they should trust.

## Consumer verification examples

These are future verification templates, not commands executed during this task. Replace placeholders only after an actual owner-approved distribution and identity exist.

For a GitHub attestation:

```sh
gh attestation verify PATH_TO_FINAL_ARCHIVE -R ACTUAL_OWNER/ACTUAL_REPOSITORY
```

Review the verified provenance against the expected repository/workflow/ref and the recorded native acceptance run; do not accept any successful signature from an unrelated identity. GitHub's [verification documentation](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations#verifying-artifact-attestations-with-the-github-cli) explains the online verification route and links to offline verification options.

For an identity-based Sigstore blob signature:

```sh
cosign verify-blob PATH_TO_FINAL_ARCHIVE --bundle PATH_TO_BUNDLE --certificate-identity EXPECTED_SIGNER_IDENTITY --certificate-oidc-issuer EXPECTED_OIDC_ISSUER
```

Use the exact approved identity/issuer or the separately reviewed public-key verification procedure. Do not weaken identity checks to make a candidate pass. Retain the bundle and the expected trust policy with the release records.

The remaining owner decisions are the method, signing authority, verifier identity, credential/key custody and recovery, publication channel, and explicit authorization for the actual signing/publication actions. None requires exposing a private key or credential in source, chat or logs.

## Milestone 8C status

No signer, publisher identity, credential custody, attestation policy or legal approval has been selected. The local dirty snapshot is a development candidate, not a signed release. Current authorization prohibits commits, pushes, tags, signing, public artifacts, publication and deployment. Maintainer readiness remains false until native current-source acceptance and the documented human gates are satisfied. Existing MIT licensing is unchanged; proposed dual licensing is a separate ownership/legal decision.
