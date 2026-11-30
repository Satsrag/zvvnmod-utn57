# Changelog

All notable changes to this project are documented here.

## [0.5.0] - 2026-11-30

### Changed

- Upgrade the normalization and shaping backend from `mongol-norm` 0.4.2 (`mng-canonical/5`) to `mongol-norm` 0.5.0 (`mng-canonical/6`).
- Align the reviewed mapping contract (`Satsrag/satsrag.github.io@0d8e512ccdcf7f440ec33a37949ef16e0ce8ffb4`, 146 relations) and derived reverse table with `mongol-norm` 0.5.0's single-pass expansion (`E1–E9`, including `G:fina → I+Aa`, `B2 → O+Aa`, `<bowed> [Zwj*] Aa:fina → <bowed> [Zwj*] A+Aa`, and `A:isol → A+Aa`): remove `context:A_MEDI_AA_FINA` on the forward path (preserving medial teeth in non-bowed sequences like `N_INIT A_MEDI AA_FINA` → `ᠨᠠᠠ᠋` `[n, a, a, fvs1]`) and derive `unit:Aa:fina → AA_FINA` (`U+E00D`) on the reverse path so `convert_utn57_run_to_zvvnmod` consumes the expanded stream (`[B:init, A:medi, Aa:fina]` → `[B_A_INIT, AA_FINA]`).
- Standalone `‍ᠭ᠌` `[zwj, g, fvs2]` and `‍ᠪ᠋` `[zwj, b, fvs1]` now spell `I_INIT AA_FINA` (`U+E04D U+E00D`) and `O_INIT AA_FINA` (`U+E001 U+E00D`) in reverse conversion; on the forward path, `convert_zvvnmod_to_utn57_with_warnings` counts invented joiners from `Shaper::canonical_positioned_units`, exempting `U+200D` synthesized solely by `mng-canonical/6` C3/C4 standalone tail contraction while still reporting genuine open-edge joiners.
- Document `mng-canonical/6` Z-Keep (`<bowed> + ZWNJ + Aa:fina`) behavior: `A_INIT B_FINA AA_FINA` preserves `ZWNJ` (`ᠠ᠋ᠪ‌ᠠ᠌` `[a, fvs1, b, zwnj, a, fvs2]`), `B_INIT AA_FINA` normalizes to `ᠪᠠ᠋` `[b, a, fvs1]`, and the `PositionedWrittenUnit` boundary cannot distinguish explicit `ZWNJ` from `MVS` before `Aa:isol`.

## [0.4.1] - 2026-11-15

### Changed

- Upgrade the normalization and shaping backend from `mongol-norm` 0.4.1 to `mongol-norm` 0.4.2.
- Align the positioned written-unit contract and reviewed mapping tables (`Satsrag/satsrag.github.io@2f544dc4a63028eaa270054c99ad67df15e1cae3`) with `mongol-norm` 0.4.2's implicit chachlag `MVS` synthesis: omit redundant `MVS` before `Aa:isol` in all ten chachlag forward/reverse mapping rows (`X:fina Aa:isol` / `I:isol Aa:isol`), absorb `WrittenUnit::Mvs` immediately preceding isolated `Aa` into `Aa:isol` in `shape_utn57_positioned_written_units`, and encode standalone `AA_FINA` (`U+E00D` → `Aa:isol`) as `\u{180E}\u{1820}` (`᠎ᠠ`) so standalone chachlag round-trips cleanly. Explicit `MVS` records before `Aa:isol` are rejected with `mongol_norm::Error::RedundantChachlagMvs`, leaving `UTN57_MVS_CONTROL` exclusively for detached-suffix boundaries (`U+202F` in ZVVNMOD).
- Non-joining `Nirugu` boundaries (`[Nirugu:control, X:init, ...]`, `[..., X:fina, Nirugu:control]`, `[Aa:isol, Nirugu:control]`) now synthesize `ZWNJ` during `normalize_positioned_written_units` instead of failing with `Error::ChainPositionMismatch`, round-tripping cleanly with ZVVNMOD's `U+E0E5` `NIRUGU`.

## [0.4.0] - 2026-11-08

### Changed

- Upgrade the normalization and shaping backend from `mongol-norm` 0.2.1 to `mongol-norm` 0.4.1 (`mng-canonical/5`).
- Handle `WrittenUnit::Zwnj` (`U+200C ZERO WIDTH NON-JOINER`) as a structural non-joining break: just like `ZWJ`, `ZWNJ` determines the joining positions (`init` / `medi` / `fina` / `isol`) of adjacent letters without emitting a `U+200C` control into the ZVVNMOD stream, and `mongol-norm` 0.4.1 synthesizes `ZWNJ` across sub-chain boundaries when converting back to UTN #57 (omitting redundant `ZWNJ`s automatically).
- Consecutive `MVS` controls in UTN #57 input now collapse into a single `WrittenUnit::Mvs` during shaping under `mongol-norm` 0.4.1, so `convert_utn57_to_zvvnmod` emits one `U+202F` boundary just as `convert_zvvnmod_to_utn57` emits one `MVS` for repeated `U+202F`.
- Expand `Cr` (`U+1842`) to `O + O` in every position (`isol`, `init`, `medi`, `fina`).
- Under `mng-canonical/5`'s redundant-ZWJ rules, edge joiners whose joined and unjoined forms are reviewed as equivalent (such as `G_O_FINA` `U+E09C`, `G_O_MEDI` `U+E09B`, `U_FINA` `U+E011`, `I_FINA` `U+E00E`, and lone medial consonants like `B_MEDI` `U+E02A`) are dropped during normalization and no longer trigger `Utn57ConversionWarning::InventedZwj`; runs whose joined form differs from the unjoined form (such as `A_INIT` `U+E000`, `O_INIT` `U+E001`, `I_INIT` `U+E04D`, `A_MEDI` `U+E005`, `O_FINA` `U+E00F`, and `B_FINA` `U+E02B`) retain their invented ZWJ and warning.

## [0.3.2] - 2026-09-15

### Fixed

- A lone initial A or I (`U+E000`, `U+E04D`) converts to UTN #57 with a trailing ZWJ and reads back as the same glyph; written bare it read back as the isolated form (`A:isol` is `U+E000 U+E00D`, `I:isol` is `U+E01A`). The spelling comes from `mongol-norm` 0.2.1, now the minimum version, which gives a lone `A:init` / `I:init` the trailing ZWJ it already gave `O:init`; a lone initial consonant stays bare, since its isolated form is the initial unit (Satsrag/meco-rust#45).

## [0.3.1] - 2026-09-12

### Fixed

- Two or more `U+202F` in a row mark one detached-suffix boundary and are written as one `MVS`; `convert_zvvnmod_to_utn57_with_warnings` reports the repetition as `Utn57ConversionWarning::CollapsedSuffixSeparators`. Previously every separator became an `MVS`, which UTN #57 does not allow (Satsrag/meco-rust#40).

## [0.3.0] - 2026-09-12

### Added

- `U+E096` (`G i O f`, `G_O_ISOL`): the word-initial G + O-final ligature the font-derived inventory lacked. It decomposes to `G_INIT O_FINA`, converts to `ᠭ᠌ᠥ᠌` without an invented ZWJ, and the reverse direction recomposes `G:init O:fina` into it (Satsrag/meco-rust#32).
- `convert_zvvnmod_to_utn57_with_warnings`, returning the converted text together with a `Utn57ConversionWarning::InventedZwj` for every run the normalizer could only spell by inventing a ZWJ — the signature of a hub inventory gap. `convert_zvvnmod_to_utn57` is unchanged. The `zvvnmod-to-utn57` binary prints each warning to stderr.

### Changed

- The formal ZVVNMOD shape inventory is 140 codes; the decomposition map has 60 entries.

## [0.2.0] - 2026-09-06

### Changed

- Upgrade the normalization and shaping backend to `mongol-norm` 0.2.0.
- Consume `mongol-norm`'s public duplicate-free written-unit stream when shaping Mongolian text for ZVVNMOD output.
- Expand the three conformant composite collisions (`Dd:medi`, `Dd:fina`, and `H:medi`) to their canonical two-unit readings.
- Contract final `A + Aa` only when an immediately preceding bowed written unit licenses the shared glyph; intervening, structural, and non-bowed contexts remain decomposed.
- Preserve the reverse ZVVNMOD spelling contract: duplicate unit streams still recompose to the same shared ZVVNMOD glyphs.

### Testing

- Add regressions for all three conformant collisions and the bowed/non-bowed `A + Aa` boundary.
- Keep the generated-source, reverse-row, Rust, Python, documentation, package, and wasm gates release-blocking.

[0.5.0]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.5.0
[0.4.1]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.4.1
[0.4.0]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.4.0
[0.3.2]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.3.2
[0.3.1]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.3.1
[0.3.0]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.3.0
[0.2.0]: https://github.com/Satsrag/zvvnmod-utn57/releases/tag/v0.2.0
