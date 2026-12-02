# Dependency license inventory review

This is a technical inventory snapshot from 2026-12-03. It records package declarations, collected notice coverage and unresolved review work. It does not provide license clearance or select a legal interpretation for a distribution.

## Inputs and reconciliation

The review compared `Cargo.lock`, `THIRD_PARTY_NOTICES.txt`, fresh locked metadata in `work/current-notice-metadata.json`, and its regenerated summary in `work/current-notice-inventory.json`.

- `Cargo.lock` contains 166 package records: eight ANVILYN workspace crates and 158 registry package/version pairs.
- The notice inventory contains exactly those 158 registry package/version pairs, with no missing or extra registry pair after excluding its table header.
- It collects 93 distinct notice-text blocks, deduplicated by the identifiers shown in the notice file.
- Four packages have a declared license but no collected top-level notice file.

The inventory deliberately includes development and platform-specific dependencies. It does not prove that all 158 packages are linked into each binary. It also does not cover every toolchain, operating-system, Git executable or platform-SDK component that might be involved in a build/distribution.

Input SHA-256 values for this snapshot:

| Input | SHA-256 |
| --- | --- |
| `Cargo.lock` | `405b9708b30b3248eaafdf2274f5ab544b094dda188c873c1d438753f2ea1d6c` |
| `THIRD_PARTY_NOTICES.txt` | `fdca85ad3dcd9e2c454cedb3ab059b234f98702ce55ce65c24c19a9474d56660` |
| `work/current-notice-inventory.json` | `0883df6c551469eaff725759baab87691081c9d7e7fa0ff697ed5282a0ff576f` |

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

## Four notice gaps

| Package | Declared license | Observed gap and source pointer |
| --- | --- | --- |
| `r-efi 6.0.0` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | Cached crate has no normal license/notice text; declared upstream is [r-efi/r-efi](https://github.com/r-efi/r-efi). Crate VCS metadata identifies commit `7e1b0322d31d625f81a5656096330934f9cd835d`. |
| `valuable 0.1.1` | `MIT` | Cached crate has no normal license/notice text; declared upstream is [tokio-rs/valuable](https://github.com/tokio-rs/valuable). Crate VCS metadata identifies commit `9efc29b6e58cef28f6566a47aa7e142a55fead77`, subdirectory `valuable`. |
| `winapi-i686-pc-windows-gnu 0.4.0` | `MIT/Apache-2.0` | Cached crate has no top-level notice text; declared upstream is [retep998/winapi-rs](https://github.com/retep998/winapi-rs). A nested `libwinapi_oemlicense.a` filename denotes a binary archive, not a collected license text. |
| `winapi-x86_64-pc-windows-gnu 0.4.0` | `MIT/Apache-2.0` | Same notice-text gap and declared upstream as the i686 package; no package VCS metadata file was available in the cached crate inspected. |

Upstream pointers above come from cached package metadata, not a claim that an upstream license text has already been retrieved and matched. Do not substitute current repository HEAD, another package's copyright line, or a generic license template without checking the corresponding published source.

## Remaining maintainer review

1. Determine the exact source/binary distributions and target dependency graphs, including the features actually built. Use locked target-specific Cargo metadata/tree output to separate development/platform packages from shipped components; retain the conservative full inventory until that mapping is reviewed.
2. Resolve each of the four notice gaps against the matching published crate/upstream revision. Record provenance and any applicable copyright/notice text, then regenerate/reconcile the notice artifact. Missing collected text is an unresolved review item, not evidence that no text is required.
3. Review alternative/combined declarations, exception texts, the two Unicode-bearing packages and the BSD-bearing `encoding_rs` declaration. Record the distribution's selected license treatment through the maintainer's review process; this document makes no such selection.
4. Confirm ANVILYN's own MIT attribution and contribution permissions, plus any bundled non-Cargo assets or platform components. The root MIT license does not replace third-party declarations.
5. Check the final extracted Linux/Windows/macOS archives for the approved notice material and preserve the reviewed inventory/hash snapshot with the exact release bytes.

Collected notice texts were copied from actual current crate files; no missing text was invented. Only top-level regular notice candidates of at most 256 KiB per file were collected, with no oversized candidates encountered in this refresh. Native CI execution, a successful build and a signing result do not close these notice gaps by themselves.
