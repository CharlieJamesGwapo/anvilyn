# Dependency license inventory review

This is a technical inventory snapshot from 2026-12-03. It records package declarations, collected notice coverage and unresolved review work. It does not provide license clearance or select a legal interpretation for a distribution.

## Inputs and reconciliation

The review compared `Cargo.lock`, `THIRD_PARTY_NOTICES.txt`, locked metadata and the shared strict notice inventory. The earlier metadata/inventory hashes below identify the historical collection checkpoint; P1.4 commands and results are in the P1.4 report. The local Windows security helper adds one internal workspace package; no registry package/version pair changed in this follow-up.

- `Cargo.lock` contains 167 package records: nine ANVILYN workspace crates and 158 registry package/version pairs.
- The notice inventory contains exactly those 158 registry package/version pairs, with no missing or extra registry pair after excluding its table header.
- It collects 96 distinct notice-text blocks, deduplicated by the identifiers shown in the notice file. All95 pre-P1.4 raw text blocks remain byte-for-byte, including CRLF. One independently verified MIT block is appended; the Apache text independently matches an existing block.
- Zero explicit notice-text gaps remain after the P1.4 supplements described below. No license option or legal conclusion was selected.

The inventory deliberately includes development and platform-specific dependencies. It does not prove that all 158 packages are linked into each binary. It also does not cover every toolchain, operating-system, Git executable or platform-SDK component that might be involved in a build/distribution.

Input SHA-256 values for this snapshot:

| Input | SHA-256 |
| --- | --- |
| `Cargo.lock` | `3eaa2839a3c876854197ecb9eecba9862f17be96eab2b213dba1d9025efe7b1c` |
| `THIRD_PARTY_NOTICES.txt` | `b1505d9f322be6bc4654e52a4daaa5bb9c42f39e1a36ef2c6624d1361975b61b` |
| `work/m8c/notice-resolution/metadata.json` | `90448a11e99418cfb496d953cd07d2ea44435ad301ab25970bc653c13271c366` |
| `work/m8c/notice-resolution/inventory.json (historical)` | `cc2e8b974f488e59909e6d9f39ed00dfe30319ecf97281900113ec966afad773` |

Changes to dependencies, features, notice collection or distribution targets require a fresh review. The ignored `work/` evidence remains local; the notice file is the distributable collected text.

## Declared expressions observed

The following are declaration strings copied from the package inventory. Historical slash-separated values are preserved verbatim rather than silently normalized.

| Declared license expression | Package count |
| --- | ---: |
| `MIT OR Apache-2.0` | 90 |
| `MIT` | 23 |
| `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 12 |
| `Apache-2.0 OR MIT` | 11 |
| `MIT/Apache-2.0` | 7 |
| `Unlicense OR MIT` | 6 |
| `Apache-2.0` | 3 |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | 2 |
| `(Apache-2.0 OR MIT) AND BSD-3-Clause` | 1 |
| `Apache-2.0 WITH LLVM-exception` | 1 |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | 1 |
| `Zlib OR Apache-2.0 OR MIT` | 1 |

The [Cargo manifest reference](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields) explains the metadata fields and expression syntax. A declaration string is metadata, not evidence that a particular license option was selected or every required attribution collected. In particular, retain the collected Unicode, BSD-bearing and exception notices and review combined/alternative expressions in the actual distribution context.

## YAML backend maintenance follow-up

The current locked graph uses `serde-saphyr 2.2.0` (declared Rust version `1.89`, license `MIT OR Apache-2.0`). The former `serde_yaml_ng 0.10.0`, `unsafe-libyaml 0.2.11` and `ryu 1.0.23` package/version pairs are absent from the refreshed metadata and notice rows. Their entries were removed from this current inventory rather than retained as dependencies of the new graph.

The replacement adds transitive packages, including `encoding_rs 0.8.44`, whose declaration is `(Apache-2.0 OR MIT) AND BSD-3-Clause`. That declaration and its actual collected notice files are represented in the refreshed artifact. This inventory update follows the YAML maintenance/advisory remediation; it makes no independent advisory-clearance claim. Security conclusions must use the actual advisory check for this final lockfile, separate from license/notice reconciliation.

## Two verified collection follow-ups

The original broad filename collector accepted only top-level `license`, `licence`, `copying`, `copyright` and `notice` candidates. That collection rule missed the real permissions/attribution text in `r-efi`'s `AUTHORS`. It also could not collect the repository-root `valuable` license because that file is outside the published crate's `valuable` subdirectory. The two rows now explicitly identify these source distinctions; their complete raw source texts are appended as separate deduplicated blocks. The original collected notice bodies and their identifiers were not rewritten.

| Package / collected file | Provenance and verification | Full raw-file SHA-256 / block identifier |
| --- | --- | --- |
| `r-efi 6.0.0` / `AUTHORS` (3,733 bytes) | The cached published `.crate` matches its locked checksum. Its `.cargo_vcs_info.json` identifies commit `7e1b0322d31d625f81a5656096330934f9cd835d`, repository root. Archive member `r-efi-6.0.0/AUTHORS`, the extracted cache file, and [upstream AUTHORS at that exact commit](https://github.com/r-efi/r-efi/blob/7e1b0322d31d625f81a5656096330934f9cd835d/AUTHORS) contain identical bytes. The whole permissions/attribution/author text is retained, without selecting one of its declared alternatives. | `d027e91dbc9cdbb2f1190068e498bd6b61cff022b6a032b191021ba658d96111` / `d027e91dbc9cdbb2` |
| `valuable 0.1.1` / supplemental upstream repository-root `LICENSE` (1,065 bytes) | The cached published `.crate` matches its locked checksum. Its `.cargo_vcs_info.json` identifies commit `9efc29b6e58cef28f6566a47aa7e142a55fead77`, `path_in_vcs: valuable`. The archive and extracted package have no top-level `LICENSE`. The actual [repository-root LICENSE at that exact recorded commit](https://github.com/tokio-rs/valuable/blob/9efc29b6e58cef28f6566a47aa7e142a55fead77/LICENSE) was fetched with GitHub's read-only contents API, decoded and copied verbatim. This is supplemental upstream collection, not a claim that the file was in the crate archive. | `ed60d479b8fd1f64e9cbc3de449a16a53ac1b3d1b6aeb9bf9d190a8e93061b44` / `ed60d479b8fd1f64` |

The exact published archive checksums matched `Cargo.lock`:

| Published archive | SHA-256 |
| --- | --- |
| `r-efi-6.0.0.crate` | `f8dcc9c7d52a811697d2151c701e0d08956f92b0e24136cf4cf27b57a6a0d9bf` |
| `valuable-0.1.1.crate` | `ba73ea9cf16a25df0c8caa16c51acb937d5712a8429db78a3ee29d5dcacd3a65` |

No current-HEAD substitution, generic license template or invented copyright statement was used. The raw files, supplemental source URLs/digests, original artifact, verification summary and narrowly scoped repeatable collector are retained under ignored `work/m8c/notice-resolution/`. Running the old filename-only generator alone would omit these exceptions; retain/reapply the verified supplements when regenerating this artifact. Any future regeneration must preserve this provenance and reconcile the final lockfile again.

These steps close two **technical collection gaps** only. They do not establish final distribution obligations, copyright ownership, license compatibility, relicensing permission or legal approval. ANVILYN's current root license remains MIT.

## P1.4: winapi GNU0.4.0 supplements

Both published target crates declare `MIT/Apache-2.0`, but omit root licenses and `.cargo_vcs_info.json`. Their build-script headers refer to repository-root LICENSE-MIT/LICENSE-APACHE. The verified snapshot is [winapi-rs9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa](https://github.com/retep998/winapi-rs/tree/9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa), dated2018-02-05. Both target manifests remain0.4.0. The commit API identifies actual Git tree `8146a2db00f01713763b925d8b5a8f13bf917f7a`; the recursive-tree response requested by commit retains that commit alias in its own sha field, distinguished in the provenance record. Every original member, including import libraries and original manifests, matches its pinned upstream Git blob. Cargo's generated normalized Cargo.toml is separately checked for name/version/license/repository identity. These are supplemental upstream files, not files claimed present in the crates.

| Published archive | Cargo.lock-matching SHA-256 | Original members matched / total |
| --- | --- | --- |
| winapi-i686-pc-windows-gnu0.4.0 | `ac3b87c63620426dd9b991e5ce0329eff545bccbbb34f3be09ff6fb6ab51b7b6` |1390 /1391 |
| winapi-x86_64-pc-windows-gnu0.4.0 | `712e227841d057c1ee1cd2fb22fa7e5a5461ae8e48fa2ca79ec42cfc1931183f` |1419 /1420 |

| Supplemental raw file | Bytes | SHA-256 / notice block |
| --- | ---: | --- |
| [LICENSE-APACHE](https://github.com/retep998/winapi-rs/blob/9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa/LICENSE-APACHE) |11357 | `b40930bbcf80744c86c46a12bc9da056641d722716c378f5659b9e555ef833e1` / `b40930bbcf80744c86` |
| [LICENSE-MIT](https://github.com/retep998/winapi-rs/blob/9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa/LICENSE-MIT) |1068 | `5b19674a1db628a475850a131956ed49521b744e3dda8f5a94141f9aba681219` / `5b19674a1db628a4` |

The MIT file carries the upstream2015 copyright verbatim. [Upstream's2018-06-07 packaging fix](https://github.com/retep998/winapi-rs/commit/fa4e2c5a6dc495c71e6031bdde2e52870ebf6fdf) confirms missing target-crate license packaging, but its later2015–2018 copyright text was not substituted. An earlier2017-12-28 snapshotce77bee was rejected because manifests and library members did not match.

**Limitation:** the matching snapshot postdates the2018-01-18 publication, and neither crate identifies a VCS checkout. Complete original-member equivalence supports the supplemental source selection; it does not identify a unique publishing commit, prove copyright ownership or grant distribution clearance. No current HEAD, generic template or separate winapi0.3.9 license was substituted.

[Versioned provenance](third-party/winapi-gnu-0.4.0/provenance.json), [member fingerprints](third-party/winapi-gnu-0.4.0/source-members.json) and both raw files accompany candidate archives. An owner can independently fetch the pinned public tree and replay comparison against the checksum-verified Cargo cache, without extracting or executing archive content:

```sh
gh api repos/retep998/winapi-rs/git/trees/9497609ef44cc9bcd16cd2411c0ee6ccaf5483aa --field recursive=1 --method GET > tree-949.json
python3 scripts/verify_winapi_notice_sources.py --archives /absolute/path/to/cargo/registry/cache/index-directory --tree tree-949.json
cargo metadata --format-version 1 --locked --offline > metadata.json
python3 scripts/check_notices.py --metadata metadata.json
```

The tree API must return a complete, untruncated tree with the pinned canonical-response hash. The offline verifier reads bounded regular files/archives only, compares locked archive SHA-256 and every original Git blob, validates both manifest identities and raw license digests, rejects traversal/links/duplicates/size overflow and performs no network, extraction or execution. It exits1 on mismatch,0 on technical equivalence. Its always-false legal/unique-publishing-checkout fields are intentional.

## Technical notice gate and human review

The shared inventory now validates the actual referenced raw text blocks and16-hex SHA-256 prefix identifiers, not just package rows. It rejects malformed, dangling, duplicate, empty, tampered and orphan blocks. Raw CRLF is preserved; only zero to two legacy framing LF bytes are considered when matching an identifier. `check_notices.py` exits1 for explicit gaps as well as malformed/inconsistent inventories, and0 only for full technical coverage/integrity. There is no ignore/approval switch. Block IDs are inventory integrity markers, not publisher signatures; full SHA-256 hashes and immutable primary source pointers accompany these supplements. Review source authenticity separately.

Remaining human review:

1. Map exact shipped source/binary targets/features and non-Cargo bundled components. The full158-package inventory includes dev/platform dependencies and is not a per-binary SBOM.
2. Review all supplemental provenance, source-equivalence limitations and applicable text in the final distribution. Do not infer legal approval from zero collection gaps.
3. Record treatment of alternatives/combined declarations, Unicode/BSD/LLVM-exception obligations, ANVILYN attribution and contribution permissions in [MAINTAINER_DECISIONS.md](MAINTAINER_DECISIONS.md).
4. Review extracted target archives and retain exact input/payload hashes with the human decision. Root MIT remains unchanged; `legal_approval` remainsfalse.

## P1.5 validation tools

The production Cargo graph/notices remain unchanged. Installed Codex/Claude/OpenCode and the workspace-only Gemini CLI0.72.0 bootstrap are external validation tools, not binaries redistributed in ANVILYN candidates. Their entrypoint/package fingerprints and scoped checks are distinct from this158-package Cargo inventory. The declared Gemini test-tool npm tree audit reported no vulnerabilities, but optional keytar deprecation remains an unresolved tooling maintenance concern and bundled-client dependencies are not completely assessed. No client supply-chain, distribution or legal approval is inferred.
