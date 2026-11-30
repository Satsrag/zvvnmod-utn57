//! A ZWJ the normalizer invents is a gap in the hub inventory, not a spelling
//! the source asked for: the run began or ended with a joined-form glyph that
//! ZVVNMOD has no unjoined form for (Satsrag/meco-rust#32). The conversion
//! still succeeds — the ink is right — but the caller is told.

use zvvnmod_utn57::{
    convert_zvvnmod_to_utn57, convert_zvvnmod_to_utn57_with_warnings, Utn57ConversionWarning,
    AA_FINA, A_FINA, A_INIT, A_MEDI, B_FINA, B_MEDI, G_O_FINA, G_O_MEDI, I_FINA, I_INIT, I_MEDI,
    M_INIT, O_FINA, O_INIT, O_MEDI, U_FINA,
};

#[test]
fn a_run_spelled_with_an_invented_zwj_is_reported() {
    let conversion = convert_zvvnmod_to_utn57_with_warnings("\u{E00F}").unwrap();

    assert_eq!(conversion.text, "\u{200D}\u{1823}\u{180B}");
    assert_eq!(
        conversion.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![O_FINA],
            count: 1,
        }]
    );
}

#[test]
fn a_run_the_inventory_can_spell_raises_no_warning() {
    let conversion = convert_zvvnmod_to_utn57_with_warnings("\u{E096} \u{E000}\u{E00C}").unwrap();

    assert!(conversion.warnings.is_empty(), "{:?}", conversion.warnings);
    assert_eq!(
        conversion.text,
        convert_zvvnmod_to_utn57("\u{E096} \u{E000}\u{E00C}").unwrap()
    );
}

#[test]
fn input_zwj_is_passthrough_and_never_counted() {
    assert!(convert_zvvnmod_to_utn57_with_warnings("a\u{200D}b")
        .unwrap()
        .warnings
        .is_empty());
}

#[test]
fn runs_are_numbered_in_input_order_across_passthrough_text() {
    // Run 0 is a lone O:init, which mongol-norm spells with a trailing ZWJ;
    // run 1 (E000 E00C) is a whole word. Only run 0 is reported.
    let conversion = convert_zvvnmod_to_utn57_with_warnings("\u{E001}, \u{E000}\u{E00C}").unwrap();

    assert_eq!(
        conversion.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![O_INIT],
            count: 1,
        }]
    );
}

#[test]
fn the_warning_names_the_run_by_its_codes() {
    let conversion = convert_zvvnmod_to_utn57_with_warnings("\u{E00F}").unwrap();
    let message = conversion.warnings[0].to_string();

    assert!(message.contains("U+E00F"), "{message}");
    assert!(message.contains("ZWJ"), "{message}");
}

#[test]
fn the_text_only_entry_point_is_the_same_conversion() {
    for input in [
        "\u{E00F}",
        "\u{E09C}",
        "\u{E096}",
        "\u{E001}\u{202F}\u{E00D}",
        "plain",
    ] {
        assert_eq!(
            convert_zvvnmod_to_utn57(input).unwrap(),
            convert_zvvnmod_to_utn57_with_warnings(input).unwrap().text
        );
    }
}

#[test]
fn lone_glyph_zwj_warnings_follow_mng_canonical_6_equivalence_tables() {
    // Under mongol-norm 0.5.0 (mng-canonical/6), edge ZWJs that produce the
    // same ink as the unjoined form are dropped by `drop_redundant_zwj`, so
    // those runs do not emit `InventedZwj`:
    // - G_O_FINA (U+E09C, G:medi O:fina): G is in INITIAL_BEFORE_LETTER (G:medi ≡ G:init).
    // - G_O_MEDI (U+E09B, G:medi O:medi): G is in INITIAL_BEFORE_LETTER and O is in FINAL_AFTER_LETTER.
    // - U_FINA (U+E011, U:fina) & I_FINA (U+E00E, I:fina): U and I are in INITIAL_ALONE (fina ≡ isol).
    // - B_MEDI (U+E02A, B:medi): Zwj B Zwj drops leading (B:medi ≡ B:init) then trailing (B:init ≡ B:isol).
    for equivalent_code in [G_O_FINA, G_O_MEDI, U_FINA, I_FINA, B_MEDI] {
        let equivalent_input = equivalent_code.as_char().unwrap().to_string();
        let conversion = convert_zvvnmod_to_utn57_with_warnings(&equivalent_input).unwrap();
        assert!(
            !conversion.text.contains('\u{200D}'),
            "{equivalent_code:?} unexpectedly kept ZWJ: {:?}",
            conversion.text
        );
        assert!(
            conversion.warnings.is_empty(),
            "{equivalent_code:?} unexpectedly warned: {:?}",
            conversion.warnings
        );
    }

    // By contrast, glyphs whose joined and unjoined forms differ keep their
    // invented ZWJ(s) and continue to report `InventedZwj`:
    // - U+E005 (A_MEDI, A:medi): A is in neither INITIAL_BEFORE_LETTER nor FINAL_ALONE (2 ZWJs).
    // - U+E02B (B_FINA, B:fina): lone B is not in INITIAL_ALONE (1 leading ZWJ).
    // - U+E001 (O_INIT, O:init): lone O is not in FINAL_ALONE (1 trailing ZWJ).
    let a_medi = convert_zvvnmod_to_utn57_with_warnings("\u{E005}").unwrap();
    assert_eq!(a_medi.text, "\u{200D}\u{1820}\u{200D}");
    assert_eq!(
        a_medi.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![A_MEDI],
            count: 2,
        }]
    );

    let b_fina = convert_zvvnmod_to_utn57_with_warnings("\u{E02B}").unwrap();
    assert_eq!(b_fina.text, "\u{200D}\u{182A}");
    assert_eq!(
        b_fina.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![B_FINA],
            count: 1,
        }]
    );
}

#[test]
fn c3_c4_standalone_tail_contractions_are_exempt_from_invented_zwj_warnings() {
    // Closed standalone runs `I_INIT AA_FINA` (E04D E00D) and `O_INIT AA_FINA`
    // (E001 E00D) contract under mng-canonical/6 C4/C3 into `‍ᠭ᠌` [zwj, g, fvs2]
    // and `‍ᠪ᠋` [zwj, b, fvs1]. Because the canonical written-unit shape
    // `[I, Aa]` / `[O, Aa]` needs no edge-padding ZWJ, neither run warns.
    let i_aa = convert_zvvnmod_to_utn57_with_warnings("\u{E04D}\u{E00D}").unwrap();
    assert_eq!(i_aa.text, "\u{200D}\u{182D}\u{180C}");
    assert!(i_aa.warnings.is_empty(), "{:?}", i_aa.warnings);

    let o_aa = convert_zvvnmod_to_utn57_with_warnings("\u{E001}\u{E00D}").unwrap();
    assert_eq!(o_aa.text, "\u{200D}\u{182A}\u{180B}");
    assert!(o_aa.warnings.is_empty(), "{:?}", o_aa.warnings);

    // `I_MEDI AA_FINA` (G:fina -> [I, Aa]) and `O_MEDI AA_FINA` (B2:fina -> [O, Aa])
    // also have zero canonical ZWJs under mng-canonical/6 (I:medi ≡ I:init, O:medi ≡ O:init).
    let g_fina = convert_zvvnmod_to_utn57_with_warnings(&format!(
        "{}{}",
        I_MEDI.as_char().unwrap(),
        AA_FINA.as_char().unwrap()
    ))
    .unwrap();
    assert_eq!(g_fina.text, "\u{200D}\u{182D}\u{180C}");
    assert!(g_fina.warnings.is_empty(), "{:?}", g_fina.warnings);

    let b2_fina = convert_zvvnmod_to_utn57_with_warnings(&format!(
        "{}{}",
        O_MEDI.as_char().unwrap(),
        AA_FINA.as_char().unwrap()
    ))
    .unwrap();
    assert_eq!(b2_fina.text, "\u{200D}\u{182A}\u{180B}");
    assert!(b2_fina.warnings.is_empty(), "{:?}", b2_fina.warnings);

    // Multi-subchain closed runs with a C4/C3 tail after an implicit ZWNJ break
    // (no open edge anywhere) remain warning-free.
    let closed_multi = convert_zvvnmod_to_utn57_with_warnings(&format!(
        "{}{}{}{}",
        A_INIT.as_char().unwrap(),
        A_FINA.as_char().unwrap(),
        I_INIT.as_char().unwrap(),
        AA_FINA.as_char().unwrap(),
    ))
    .unwrap();
    assert_eq!(
        closed_multi.text,
        "\u{1820}\u{180B}\u{1820}\u{180C}\u{200C}\u{200D}\u{182D}\u{180C}"
    );
    assert!(
        closed_multi.warnings.is_empty(),
        "{:?}",
        closed_multi.warnings
    );

    let closed_multi_o = convert_zvvnmod_to_utn57_with_warnings(&format!(
        "{}{}{}{}",
        M_INIT.as_char().unwrap(),
        A_FINA.as_char().unwrap(),
        O_INIT.as_char().unwrap(),
        AA_FINA.as_char().unwrap(),
    ))
    .unwrap();
    assert_eq!(
        closed_multi_o.text,
        "\u{182E}\u{1820}\u{180C}\u{200C}\u{200D}\u{182A}\u{180B}"
    );
    assert!(
        closed_multi_o.warnings.is_empty(),
        "{:?}",
        closed_multi_o.warnings
    );

    // Detached suffix boundary (`U+202F`) before a C4 tail stays warning-free.
    let detached_c4 =
        convert_zvvnmod_to_utn57_with_warnings("\u{E000}\u{E00C}\u{202F}\u{E04D}\u{E00D}").unwrap();
    assert_eq!(
        detached_c4.text,
        "\u{1820}\u{180B}\u{1820}\u{180C}\u{180E}\u{200D}\u{182D}\u{180C}"
    );
    assert!(
        detached_c4.warnings.is_empty(),
        "{:?}",
        detached_c4.warnings
    );

    // Mixed run containing BOTH a genuine open-edge glyph and a C4/C3 tail:
    // both produce U+200D in the text, yet `count` reports ONLY the genuine
    // open-edge joiner (1, not 2).
    let open_left_and_c4 =
        convert_zvvnmod_to_utn57_with_warnings("\u{E00C}\u{E04D}\u{E00D}").unwrap();
    assert_eq!(
        open_left_and_c4.text,
        "\u{200D}\u{1820}\u{180C}\u{200C}\u{200D}\u{182D}\u{180C}"
    );
    assert_eq!(
        open_left_and_c4.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![A_FINA, I_INIT, AA_FINA],
            count: 1,
        }]
    );

    let c3_and_open_right =
        convert_zvvnmod_to_utn57_with_warnings("\u{E001}\u{E00D}\u{E000}").unwrap();
    assert_eq!(
        c3_and_open_right.text,
        "\u{200D}\u{182A}\u{180B}\u{200C}\u{1820}\u{180B}\u{200D}"
    );
    assert_eq!(
        c3_and_open_right.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![O_INIT, AA_FINA, A_INIT],
            count: 1,
        }]
    );

    // Mixed multi-run text: only the genuinely open run (run 0: O_FINA) warns;
    // run 1 (I_INIT AA_FINA) and run 2 (O_INIT AA_FINA) do not.
    let mixed_runs =
        convert_zvvnmod_to_utn57_with_warnings("\u{E00F}, \u{E04D}\u{E00D}, \u{E001}\u{E00D}")
            .unwrap();
    assert_eq!(
        mixed_runs.warnings,
        vec![Utn57ConversionWarning::InventedZwj {
            run: 0,
            codes: vec![O_FINA],
            count: 1,
        }]
    );
}
