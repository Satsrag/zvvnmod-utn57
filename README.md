# zvvnmod-utn57

[简体中文](README.zh-CN.md)

A standalone Rust library for ZVVNMOD ↔ UTN #57 conversion.

The current first milestone includes:

- reproducible code generation from the user-supplied name table;
- semantic Rust constants for ZVVNMOD codes;
- a `merged ZVVNMOD code → component ZVVNMOD code sequence` decomposition map;
- legacy FVS1/FVS2/FVS3/MVS/FVS4 removal from input streams;
- 30 user-confirmed `Ir_fina` replacement rules;
- a typed, generated relation containing 97 positioned UTN #57 written units and 146 non-empty reviewed mapping rows (99 main + 47 particle);
- executable longest-match replacement from one ZVVNMOD shape run to positioned UTN #57 written units;
- complete-text orchestration that converts only formal ZVVNMOD shape codes, retains Nirugu/MVS as structural input, translates the detached-suffix boundary, and passes input ZWJ and all other characters through unchanged;
- canonical Unicode normalization of positioned UTN #57 written units through the pure-Rust [`mongol-norm`](https://crates.io/crates/mongol-norm) crate, linked directly into the library.
- the reverse direction: shaping Mongolian text into positioned UTN #57 written units and spelling them in ZVVNMOD, with merged-glyph recomposition.

The data flow is:

```text
complete text containing ZVVNMOD shapes
→ classify formal ZVVNMOD runs and passthrough spans
→ convert each ZVVNMOD run to `Utn57PositionedWrittenUnit` values
→ normalize each run with mongol-norm, in process
→ interleave the unchanged passthrough spans
```

Passthrough text never reaches the normalizer; the crate keeps its original code points and source
boundaries and restores it after normalization. Everything runs in process: no subprocess, no
interpreter, no filesystem or network access at run time, so the library builds and runs anywhere
Rust does, `wasm32-unknown-unknown` included. The reverse direction is described below;
unreviewed structural inference remains out of scope.

## Layout

```text
.
├── Cargo.toml
├── LICENSE
├── README.md
├── README.zh-CN.md
├── data/
│   ├── ir-fina-replacements.csv
│   ├── utn57-written-units.csv
│   ├── utn57-zvvnmod-map.csv
│   ├── zvvnmod-unicode-names.csv
│   └── zvvnmod-utn57-map.csv
├── scripts/
│   ├── check_website_contract.py
│   ├── derive_utn57_zvvnmod_map.py
│   ├── generate_ir_fina.py
│   ├── generate_utn57_mapping.py
│   ├── generate_zvvnmod.py
│   ├── generate_zvvnmod_codes.py
│   ├── generate_code_decomposition_map.py
│   └── strict_csv.py
├── src/
│   ├── lib.rs
│   ├── normalize.rs
│   ├── reverse.rs
│   ├── conversion.rs
│   ├── preprocess.rs
│   ├── text.rs
│   └── generated/
│       ├── code_decomposition_map.rs
│       ├── ir_fina.rs
│       ├── utn57_mapping.rs
│       └── zvvnmod_codes.rs
└── tests/
    ├── generated.rs
    └── test_generator.py
```

## Naming rules

CSV names consist of `written-unit + position` pairs.

```text
i    → INIT
m    → MEDI
f    → FINA
isol → ISOL
```

Single-shape examples:

```text
A i    → A_INIT
A m    → A_MEDI
Ir f   → IR_FINA
```

For a multi-part ZVVNMOD code, the unit names are merged.

```text
B i I f → B_I_ISOL
B i I m → B_I_INIT
B m I m → B_I_MEDI
B m I f → B_I_FINA
```

Overall position rules for a multi-part shape:

1. `i ... f` → `ISOL`
2. `i ... m` → `INIT`
3. `m ... m` → `MEDI`
4. `m ... f` → `FINA`
5. `f ... f` → `FINA`

`ZvvnmodCode` is the only generated Rust identity; there is no separate `ZvvnmodShape` object. A multi-part code such as `B_I_INIT` already identifies its glyph shape.

The generated decomposition Map uses a merged ZVVNMOD code as its key and its component code sequence as its value:

```text
B_I_INIT   → [B_INIT, I_MEDI]
B_I_MEDI   → [B_MEDI, I_MEDI]
G_O_I_INIT → [G_INIT, O_MEDI, I_MEDI]
```

This Map expands a merged ZVVNMOD code before conversion to UTN #57 written units. Its component-oriented output stays close to the UTN #57 representation. `Ir_fina` helper replacement must run before decomposition because it consumes the helper and changes the preceding merged code. If a required component code is absent from the CSV, no decomposition is invented.

The formal inventory contains only explicit ZVVNMOD shapes from the font, plus one
code the font-derived list lacked: `U+E096` (`G i O f`, `G_O_ISOL`), the word-initial
G + O-final ligature. Every other bowed consonant carries both a `X i O f` and a
`X m O f` glyph; G had only `G m O f` (`U+E09C`), so a whole word such as ᠬᠦ reached
the hub as a medial glyph and could only be spelled back with an invented ZWJ
(Satsrag/meco-rust#32). Legacy
FVS1/FVS2/FVS3/MVS/FVS4 values are not ZVVNMOD codes and are therefore not emitted as
Rust constants. `discard_legacy_controls()` removes U+E140 through U+E144 from an
input stream before `Ir_fina` replacement. Later mapping stages will reconstruct
required UTN #57 MVS units from ZVVNMOD written-unit patterns.

## Legacy control removal

Legacy control values are discarded as the first conversion stage:

```text
[A_INIT, U+E140, A_MEDI, U+E144]
→ [A_INIT, A_MEDI]
```

The operation preserves all other codes and their order. It must run before
`replace_ir_fina()`.

## `Ir_fina` replacement

`Ir_fina` is a ZVVNMOD helper with no standalone UTN written-unit counterpart. It indicates that the preceding ZVVNMOD form must be replaced with a specific final form. The replacement therefore runs before code decomposition and later written-form or UTN conversion: it consumes `IR_FINA` together with the preceding code instead of emitting `IR_FINA` as an independent unit.

Examples:

```text
O_MEDI + IR_FINA   → UE_FINA
T_MEDI + IR_FINA   → T_FINA
B_I_INIT + IR_FINA → B_I_ISOL
B_O_MEDI + IR_FINA → B_UE_FINA
```

The 30 authoritative rules are stored in `data/ir-fina-replacements.csv` with readable generated names such as `O_MEDI`, `IR_FINA`, and `UE_FINA`. The generator resolves and validates every name against the model derived from `data/zvvnmod-unicode-names.csv`; raw hexadecimal code references are not used in the replacement table.

`replace_ir_fina()` scans a complete code stream from left to right. A supported `preceding + IR_FINA` helper sequence is replaced with its specific final-form code. An unmatched `IR_FINA` returns `IrFinaReplacementError` instead of being silently retained or dropped.

## Reviewed mapping replacement

The merged website contract at `Satsrag/satsrag.github.io@0d8e512ccdcf7f440ec33a37949ef16e0ce8ffb4` is consumed directly as CSV:

- `data/utn57-written-units.csv` is byte-for-byte identical to the website catalogue of the same name. It defines 97 positioned UTN #57 written units, including `MVS` (`U+180E`) as a control; its locked SHA-256 is `2b924e3baeaab7582793585b5911a672037b05b5b65daa2771521839c3e088f6`.
- `data/zvvnmod-utn57-map.csv` is byte-for-byte identical to the website download artifact. It contains a canonical metadata comment followed by the `id,sources,targets,note` CSV header and 146 non-empty reviewed sequence relations: 99 main mappings plus all 47 particle mappings. Its locked SHA-256 is `6b98bc871f61b65e3b8064134b6ae8922d9947232c675efbc8263d5d01d8bcfa`; the independently locked reviewed baseline is `sha256:ba68de4e892c945abd92e11892343835902d84e720dcedf226a7b8f89b421096`.

The generator validates canonical metadata, exact CSV schemas, row widths, quote transitions, ordered single-space sequences, stable row-ID syntax, and the reviewed ambiguity set. `python3 scripts/check_website_contract.py --website-root ../satsrag-site-mapping-editor` reads the merged website Git blobs, proves byte identity, and runs those copied bytes through the actual generator.

ZVVNMOD source identifiers in the relation are resolved against `data/zvvnmod-unicode-names.csv`; source and target catalogues are not duplicated in the mapping CSV.

The generated relation preserves all reviewed non-empty rows. `convert_zvvnmod_run()`
applies these stages in order:

1. discard legacy `U+E140..=U+E144`;
2. replace `Ir_fina` helpers;
3. decompose general merged codes while retaining reviewed chachlag forms;
4. apply longest-match, preserving every equal-longest candidate;
5. select a candidate with the position and registered semantic resolvers.

For equal-longest positional candidates, the unique target whose overall position
matches the source sequence's intrinsic position is the fallback. A unique target
matching the normalized run's actual matched-span position overrides it; if no
such target exists, the fallback remains selected. Target sequence position uses
the left edge of the first and right edge of the last position-bearing unit, so
controls such as `MVS` and Nirugu do not bear an edge. K/K2 remains a separate
caller-selected semantic ambiguity. Any other non-unique family returns typed
`Utn57ConversionError::UnresolvedAmbiguity` with sorted stable candidate row IDs;
CSV order never selects a semantic result.

The reviewed relation contains both `AA_FINA → Aa:isol` and
`AA_FINA → Aa:fina`. Consequently, `AA_FINA` alone selects `Aa:isol`, while a
matched final span selects `Aa:fina` directly (without collapsing a preceding
`A_MEDI`, so bowed ligatures like `B_A_INIT AA_FINA` decompose to
`[B:init, A:medi, Aa:fina]` and contract inside `mongol-norm` 0.5.0 via C2,
while non-bowed `N_INIT A_MEDI AA_FINA` preserves its medial tooth). The ten
reviewed chachlag relations still win by longest match and emit their
final/isolated onset followed directly by `Aa:isol` (whose leading `MVS` is
synthesized during canonical normalization by `mongol-norm` 0.5.0); no
additional chachlag relation is inferred. ZVVNMOD uses the same shapes for UTN K
and K2: default conversion emits K, while callers with nominal or other context
can explicitly select K2 with `Utn57ConversionOptions`.

Nirugu is emitted as `Utn57WrittenUnit::Nirugu` with `Utn57Position::Control`; no
positional Nirugu form is invented.

## Generation

Generate code definitions, the decomposition map, and replacements separately:

```bash
python3 scripts/generate_zvvnmod_codes.py
python3 scripts/generate_code_decomposition_map.py
python3 scripts/generate_ir_fina.py
python3 scripts/generate_utn57_mapping.py
```

All outputs can also be generated at once:

```bash
python3 scripts/generate_zvvnmod.py
```

## Rust API

```rust
use zvvnmod_utn57::{
    convert_zvvnmod_run, convert_zvvnmod_run_with_options, Utn57ConversionOptions,
    Utn57KVariant, Utn57Position, Utn57WrittenUnit, Utn57PositionedWrittenUnit, B_I_INIT, K_INIT,
};

assert_eq!(
    convert_zvvnmod_run(&[B_I_INIT]).unwrap(),
    vec![
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::B, Utn57Position::Init),
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::I, Utn57Position::Medi),
    ],
);

let options = Utn57ConversionOptions { k_variant: Utn57KVariant::K2 };
assert_eq!(convert_zvvnmod_run_with_options(&[K_INIT], options).unwrap()[0].written_unit, Utn57WrittenUnit::K2);
```

For complete text conversion, Rust callers and the CLI share the same API:

```rust
use zvvnmod_utn57::convert_zvvnmod_to_utn57;

let output = convert_zvvnmod_to_utn57(zvvnmod_text)?;
```

`convert_zvvnmod_to_utn57` is the stable public boundary. It normalizes through the `mongol-norm`
crate described below, and needs no setup step of any kind.

The complete-text classifier converts only the formal 140-code ZVVNMOD shape inventory,
which includes ZVVNMOD's own Nirugu code. Standard Unicode `U+180A` Nirugu, `U+180E` MVS,
input `U+200D` ZWJ, and `U+200C` ZWNJ have no ZVVNMOD shaping semantics: they pass through
unchanged and delimit adjacent shape runs. `U+202F` also delimits adjacent runs, but it is
not passthrough: it is the [detached-suffix boundary](#the-detached-suffix-boundary) and is
read back as UTN #57 `MVS`.
The normalizer may independently emit ZWJ while encoding positioned written units;
that output is preserved without consuming or deduplicating input ZWJ. When a
joiner remains in the run's canonical written-unit shape (`Shaper::canonical_positioned_units`),
it is an invented edge-padding joiner — input ZWJ never enters a run — marking a
run that begins or ends with a joined-form glyph ZVVNMOD has no unjoined form of,
and whose joined and unjoined forms are not reviewed as equivalent under
`mongol-norm` 0.5.0's canonical control policy (`mng-canonical/6`). A `U+200D`
synthesized solely by `mongol-norm` 0.5.0's C3/C4 standalone tail contraction
(encoding closed `O_INIT AA_FINA` / `I_INIT AA_FINA` as `‍ᠪ᠋` `[zwj, b, fvs1]` /
`‍ᠭ᠌` `[zwj, g, fvs2]`) does not appear in the canonical shape and does not trigger
`InventedZwj`. `convert_zvvnmod_to_utn57_with_warnings` returns the same text
together with one `Utn57ConversionWarning::InventedZwj` per run requiring an
invented edge-padding joiner, naming the run's codes; the `zvvnmod-to-utn57`
binary prints them to stderr. That is how the missing `G i O f`
(Satsrag/meco-rust#32) showed up, and how the next gap will. Every other character outside the formal shape inventory—including Unicode
punctuation, digits, whitespace, ordinary mixed text, emoji, and non-ZVVNMOD private-use
values—preserves its original code point and order. Source-specific aliases such as MenkShape
`U+E23F..=U+E242` belong to an upstream source converter and are not interpreted here. Legacy
ZVVNMOD `U+E140..=U+E144` FVS1-FVS4/MVS controls are explicitly excluded.

## Reverse conversion: Mongolian text → ZVVNMOD

```rust
use zvvnmod_utn57::convert_utn57_to_zvvnmod;

let output = convert_utn57_to_zvvnmod(mongolian_text)?;
```

```bash
utn57-to-zvvnmod '<mongolian-text>'
```

The data flow mirrors the forward direction:

```text
complete text containing Mongolian words
→ split word runs from passthrough spans
→ shape each run with mongol-norm's public duplicate-free written-unit stream and recover each unit's joining position
→ replace positioned units with ZVVNMOD codes by reviewed longest match
→ recompose component runs into merged ZVVNMOD glyphs
→ interleave the unchanged passthrough spans
```

`data/utn57-zvvnmod-map.csv` holds the reviewed relation: one row per positioned
written unit, plus the ten `X:fina Aa:isol` / `I:isol Aa:isol` chachlag pairs that
map to their merged or component ZVVNMOD codes. `scripts/derive_utn57_zvvnmod_map.py`
derives it from the forward map, and its `baseline` pins the forward map's digest
so the two cannot drift apart.

### The detached-suffix boundary

UTN #57 writes the boundary between a stem and its detached suffix as `MVS`.
ZVVNMOD writes it as `U+202F`, and an ordinary word space as `U+0020`:

| | UTN #57 | ZVVNMOD |
|---|---|---|
| detached suffix | `MVS` (`U+180E`), or `U+202F` on input | `U+202F` |
| word space | `U+0020` | `U+0020` |

Both directions translate it. ᠲᠠᠯ᠎ᠠ ᠶᠢᠨ — `1832 1820 182F 180E 1820 202F 1836
1822 1828` — converts to `E042 E005 E03B E00D 202F E04D E006 E00C` and reads
back with its `MVS` intact. The two spaces have to stay apart for that: spelling
both `U+0020` would leave the reverse direction guessing which spaces separate
words and which separate a stem from its suffix.

A boundary before a chachlag ᠠ/ᠡ needs no `U+202F` separator — `Aa:isol` carries
its own implicit leading `MVS` in `mongol-norm` 0.5.0 (so explicit `MVS` before
`Aa:isol` is rejected with `Error::RedundantChachlagMvs`), shaping absorbs a
chachlag `Mvs` into `Aa:isol`, and `E03B E00D` above matches one of the ten
chachlag pair rows. Every `MVS` record in `Utn57PositionedWrittenUnit` is
therefore exclusively a detached-suffix boundary.
`U+202F` is a boundary, not a shape, so it carries no formal inventory code; the
classifier reports it as `ZvvnmodTextCharacterKind::SuffixSeparator`.

Through 0.1.1 the boundary reached ZVVNMOD as a raw `U+180E`, which is a UTN #57
control rather than a ZVVNMOD one, and every downstream spoke rendered it as a
stray control ([meco-rust#22](https://github.com/Satsrag/meco-rust/issues/22)).
`U+180E` in ZVVNMOD input still passes through onto the same `MVS`, so text
written by an earlier release keeps its boundary.

A boundary can only be crossed once, and `MVS` can stand only once between the
stem's final letter and the suffix's first. So two or more `U+202F` in a row
still mark one boundary — there is nothing between them to separate — and are
written as one `MVS`; `convert_zvvnmod_to_utn57_with_warnings` reports the
repetition as `Utn57ConversionWarning::CollapsedSuffixSeparators`, in case it
was not a slip ([meco-rust#40](https://github.com/Satsrag/meco-rust/issues/40)).
Under `mongol-norm` 0.5.0 (`mng-canonical/6`), consecutive `MVS` controls in
UTN #57 input also collapse into a single `Mvs` unit during shaping, so both
directions fold a repeated boundary into one.

### Non-joining breaks (`ZWNJ`, `U+200C`)

In `mongol-norm` 0.5.0 (`mng-canonical/6`), `U+200C ZERO WIDTH NON-JOINER` is a
Mongolian word character that breaks the cursive joining chain while remaining
transparent to contextual shaping rules (such as vowel harmony). Redundant ZWNJs
are dropped when the break does not change either adjacent letter's glyph form,
while Z-Keep preserves a tooth-preventing `ZWNJ` in `<bowed> + ZWNJ + Aa:fina`
(such as `ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]`).
Just like `ZWJ`, `ZWNJ` only determines the joining positions (`init` / `medi` /
`fina` / `isol`) of adjacent units and is not emitted into the ZVVNMOD stream;
when converting back to UTN #57, `mongol-norm` 0.5.0 synthesizes `ZWNJ` across
non-joining sub-chain and `Nirugu` boundaries (for example, `A_INIT B_FINA AA_FINA`
normalizes to `ᠠ᠋ᠪ‌ᠠ᠌` `[a, fvs1, b, zwnj, a, fvs2]`), keeping `U+200C` only where
required to realize the target glyph shapes. Note that at the `PositionedWrittenUnit`
boundary, `Aa:isol` always synthesizes `MVS` and explicit `ZWNJ` is rejected, so
a standalone Z-Keep break (`ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]` → `[B:init, Aa:isol]` →
`B_INIT AA_FINA`) cannot distinguish explicit `ZWNJ` from `MVS` or connected
`B_INIT AA_FINA` (`ᠪᠠ᠋` `[b, a, fvs1]`).

### Merged glyphs are recomposed, not stored

The table spells every unit in components; `recompose_zvvnmod_codes` merges them
afterwards, so `B:medi A:medi Aa:fina` becomes `B_A_MEDI AA_FINA` rather than
`B_MEDI A_MEDI AA_FINA`. This is not cosmetic — downstream converters key on the
merged codes, and the split spelling picks up a stray MVS:

| ZVVNMOD for the ᠪᠠ suffix | through meco-core → Delehi |
|---|---|
| `B_A_MEDI AA_FINA` (merged) | ᠪᠠ |
| `B_MEDI A_MEDI AA_FINA` (split) | ᠪᠠ᠎ᠠ |

Across every entry of the decomposition map, alone and followed by `AA_FINA`,
merged and split reach different text in 86 of 118 cases.

### Units with no ZVVNMOD glyph are reported, not replaced

Seven positioned units have no glyph in the 140-code ZVVNMOD inventory:
`Gx:init`, `Gx:medi`, `Hx:fina`, `Ix:isol`, `N:fina`, `Sz:fina` and `Ux:isol`.
`Hx:fina` and `N:fina` remain reachable inside their chachlag rows, which
longest match finds first; a bare one returns
`Utn57ReverseError::Unrepresentable` carrying the offending record's index.
Substituting a near glyph would change the text silently, which is what
`convert_zvvnmod_to_utn57`'s counterpart in other converters does.

### What the reverse direction cannot recover

ZVVNMOD encodes glyph shapes, so it merges distinctions UTN #57 keeps: `K` and
`K2` share one glyph outright, and `Dd:medi`, `Dd:fina`, `H:medi`, `Hx:medi`,
`Cr`, `G:fina`, `B2`, and `A:isol` are each written the same way as a two-unit
sequence. `mongol-norm` 0.5.0 (`mng-canonical/6`) supplies one duplicate-free
public written-unit stream via pure single-pass expansion (`E1–E9`):
`Dd:medi → O:medi A:medi`, `Dd:fina → O:medi A:fina`, `H:medi → A:medi A:medi`,
`Hx:medi → N:medi N:medi`, `Cr → O + O` in every position, `G:fina → I + Aa`,
`B2 → O + Aa`, `<bowed> [Zwj*] Aa:fina → <bowed> [Zwj*] A + Aa` (for the seven
bowed units `B`, `P`, `F`, `G`, `Gx`, `K`, `K2`), and `A:isol → A + Aa`,
followed by control canonicalization. The four chain-tail contractions (`C1–C4`,
including standalone `O + Aa → ‍ᠪ᠋` `[zwj, b, fvs1]` and `I + Aa → ‍ᠭ᠌`
`[zwj, g, fvs2]`) run only inside normalization. Because `Aa:fina` now maps
directly to `AA_FINA` (`U+E00D`), reverse conversion emits the same shared
ZVVNMOD spellings for words (with standalone `‍ᠪ᠋` / `‍ᠭ᠌` spelling as
`O_INIT AA_FINA` / `I_INIT AA_FINA`), and recomposes `<bowed> + A:medi` into
its merged ZVVNMOD glyph.

For the same reason, `Unicode → ZVVNMOD → Unicode` is not lossless and is not a
correctness metric here. The property the table owes is
`positioned units → ZVVNMOD → positioned units`, which `tests/reverse_round_trip.rs`
checks for every row.

## The `mongol-norm` normalization backend

Normalization is the pure-Rust [`mongol-norm`](https://crates.io/crates/mongol-norm) crate, linked
as an ordinary Cargo dependency. It has no dependencies of its own, no Python, and no data files to
install:

```toml
[dependencies]
zvvnmod-utn57 = "0.5"
```

```bash
cargo install zvvnmod-utn57
zvvnmod-to-utn57 '<zvvnmod-text>'
utn57-to-zvvnmod '<mongolian-text>'
```

`src/normalize.rs` maps each reviewed `Utn57PositionedWrittenUnit` onto the backend's
`PositionedWrittenUnit` and calls:

```rust
Shaper::new(Locale::Mng).normalize_positioned_written_units(&records)
```

The unit and position mappings are exhaustive `match` expressions rather than lookups through
`contract_name`. `src/generated/utn57_mapping.rs` is generated, so a written unit added by the
generator fails this crate's build instead of only failing at run time. The `MNG` shaper is built
once per process behind a `OnceLock` and shared by every run.

Because the backend's errors are the useful ones, they are not wrapped away.
`Utn57TextConversionError::Normalize` carries `mongol_norm::Error` verbatim, and the crate
re-exports `mongol_norm`, so a caller can match `UnsupportedPositionedUnit`,
`RedundantChachlagMvs`, `ExplicitZwnj`, `ChainPositionMismatch`, and friends without declaring
the dependency separately:

```rust
use zvvnmod_utn57::{convert_zvvnmod_to_utn57, mongol_norm, Utn57TextConversionError};

match convert_zvvnmod_to_utn57(text) {
    Ok(output) => println!("{output}"),
    Err(Utn57TextConversionError::Normalize(mongol_norm::Error::ChainPositionMismatch)) => { /* … */ }
    Err(error) => eprintln!("{error}"),
}
```

The `mongol-norm = "0.5.0"` dependency provides the duplicate-free public written-unit stream
used by reverse conversion. `Cargo.lock` records the exact resolved release for
reproducible application and CLI builds.

## Validation

```bash
python3 -m unittest discover -s tests -v
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown --lib
cargo package
```

The reverse relation is checked two ways: `tests/reverse_round_trip.rs` runs every row
back through the forward converter, and `tests/reverse_api.rs` covers the public surface.

The Python here is only the build-time generator suite under `scripts/`; the library itself has no
Python at run time. No test is `#[ignore]`d and none needs an install step.

## License

Licensed under the [Apache License, Version 2.0](LICENSE), matching the `meco` and `meco-rust` upstream projects.
