# Third-party license material

ANVILYN's own current license is MIT. Dependency declarations and obligations are separate; the root license does not replace them.

- [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) contains the collected package/version inventory and verbatim deduplicated notice texts.
- [License review](docs/LICENSE_REVIEW.md) records exact source/archive provenance, collection exceptions, input hashes and remaining review tasks.
- [Maintainer readiness](docs/MAINTAINER_READINESS.md) reconciles locked registry entries with notice rows and reports unresolved text gaps. It does not grant legal approval.

The current local snapshot has 167 locked packages (nine workspace crates and 158 registry packages), 96 collected text blocks, and zero explicit notice-text gaps. The inventory conservatively includes development and platform-specific packages; it is not a per-binary SBOM or a claim that every package is linked into each executable. Toolchains, Git, operating systems and platform SDKs need their own distribution review when applicable.

The r-efi AUTHORS text, valuable exact-revision upstream LICENSE and both winapi GNU0.4.0 source-equivalent root license supplements have recorded provenance; no generic license was substituted. The winapi snapshot postdates publication and does not identify a unique publishing checkout. Strict inventory verifies referenced text digests and fails on missing/corrupt text; technical completeness is separate from legal approval. Current root licensing remains unchanged. Dual licensing, final target obligations and contributor consent remain human review decisions.
