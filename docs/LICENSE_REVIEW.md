# Dependency license inventory review

This is a technical inventory snapshot from 2026-12-03. It records package declarations, collected notice coverage and unresolved review work. It does not provide license clearance or select a legal interpretation for a distribution.

## Inputs and reconciliation

The review compared `Cargo.lock`, `THIRD_PARTY_NOTICES.txt`, fresh locked/offline metadata in `work/m8c/notice-resolution/metadata.json`, and its verified summary in `work/m8c/notice-resolution/inventory.json`. The local Windows security helper adds one internal workspace package; no registry package/version pair changed in this follow-up.

- `Cargo.lock` contains 167 package records: nine ANVILYN workspace crates and 158 registry package/version pairs.
- The notice inventory contains exactly those 158 registry package/version pairs, with no missing or extra registry pair after excluding its table header.
- It collects 95 distinct notice-text blocks, deduplicated by the identifiers shown in the notice file. The original 93 raw text blocks are preserved byte-for-byte; two verified supplemental collections are appended below them.
- Two packages still have declared licenses but no collected notice text. Two previous collection gaps were resolved technically as described below; no license option or legal conclusion was selected.

The inventory deliberately includes development and platform-specific dependencies. It does not prove that all 158 packages are linked into each binary. It also does not cover every toolchain, operating-system, Git executable or platform-SDK component that might be involved in a build/distribution.

Input SHA-256 values for this snapshot:

| Input | SHA-256 |
| --- | --- |
| `Cargo.lock` | `3eaa2839a3c876854197ecb9eecba9862f17be96eab2b213dba1d9025efe7b1c` |
| `THIRD_PARTY_NOTICES.txt` | `295568fed178c20d5b8e17e152b6a1eba833cd019718987024cab68e01683ee0` |
| `work/m8c/notice-resolution/metadata.json` | `90448a11e99418cfb496d953cd07d2ea44435ad301ab25970bc653c13271c366` |
| `work/m8c/notice-resolution/inventory.json` | `cc2e8b974f488e59909e6d9f39ed00dfe30319ecf97281900113ec966afad773` |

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

## Two remaining notice gaps

| Package | Declared license | Observed gap and source pointer |
| --- | --- | --- |
| `winapi-i686-pc-windows-gnu 0.4.0` | `MIT/Apache-2.0` | Cached crate has no top-level notice text; declared upstream is [retep998/winapi-rs](https://github.com/retep998/winapi-rs). A nested `libwinapi_oemlicense.a` filename denotes a binary archive, not collected license text. Exact published-source/revision provenance for a supplemental license file has not been established. |
| `winapi-x86_64-pc-windows-gnu 0.4.0` | `MIT/Apache-2.0` | Same notice-text gap and declared upstream as the i686 package; no package VCS metadata file was available in the cached crate inspected. Exact published-source/revision provenance remains unresolved. |

Do not substitute the current upstream HEAD, the separate `winapi 0.3.9` package/tag, another package's copyright line or a generic template for these target crates. Their declared expressions and unresolved rows remain unchanged. Missing collected text is not evidence that no text is required.

## Remaining maintainer review

1. Determine the exact source/binary distributions and target dependency graphs, including the features actually built. Use locked target-specific Cargo metadata/tree output to separate development/platform packages from shipped components; retain the conservative full inventory until that mapping is reviewed.
2. Resolve the two remaining winapi GNU notice gaps against matching published crate/upstream provenance and review the two newly collected supplements in the final distribution context. Record provenance and any applicable copyright/notice text, then regenerate/reconcile the notice artifact. Missing collected text is an unresolved review item, not evidence that no text is required.
3. Review alternative/combined declarations, exception texts, the two Unicode-bearing packages and the BSD-bearing `encoding_rs` declaration. Record the distribution's selected license treatment through the maintainer's review process; this document makes no such selection.
4. Confirm ANVILYN's own MIT attribution and contribution permissions, plus any bundled non-Cargo assets or platform components. The root MIT license does not replace third-party declarations.
5. Check the final extracted Linux/Windows/macOS archives for the approved notice material and preserve the reviewed inventory/hash snapshot with the exact release bytes.

The original collected texts come from actual current crate files. The follow-up adds the verified published `AUTHORS` and exact-revision upstream `LICENSE` described above; each is a regular UTF-8 file below 256 KiB and its raw bytes are retained. No missing text was invented. Native CI execution, a successful build and a signing result do not close the two remaining collection gaps or the separate human/legal review by themselves. The inventory continues to record `legal_approval: false`.
