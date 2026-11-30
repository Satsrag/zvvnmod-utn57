use zvvnmod_utn57::{
    convert_zvvnmod_run, convert_zvvnmod_run_with_options, IrFinaReplacementError,
    Utn57ConversionError, Utn57ConversionOptions, Utn57KVariant, Utn57MappingError, Utn57Position,
    Utn57PositionedWrittenUnit, Utn57WrittenUnit, ZvvnmodCode, AA_FINA, A_FINA, A_INIT, A_MEDI,
    B_A_INIT, B_INIT, B_I_INIT, CH_MEDI, D_INIT, G_MEDI, HX_AA_FINA, IR_FINA, I_MEDI, K_FINA,
    K_INIT, K_MEDI, NIRUGU, N_AA_FINA, N_INIT, N_MEDI, O_INIT, O_MEDI, R_FINA, S_FINA, S_INIT,
    UE_FINA,
};

#[test]
fn direct_zvvnmod_code_maps_to_positioned_utn57_written_unit() {
    assert_eq!(
        convert_zvvnmod_run(&[B_INIT]).unwrap(),
        vec![Utn57PositionedWrittenUnit::new(
            Utn57WrittenUnit::B,
            Utn57Position::Init
        )],
    );
}

#[test]
fn k_is_the_default_for_the_shared_k_and_k2_shape() {
    for (source, position) in [
        (K_INIT, Utn57Position::Init),
        (K_MEDI, Utn57Position::Medi),
        (K_FINA, Utn57Position::Fina),
    ] {
        assert_eq!(
            convert_zvvnmod_run(&[source]).unwrap(),
            vec![Utn57PositionedWrittenUnit::new(
                Utn57WrittenUnit::K,
                position
            )],
        );
    }
}

#[test]
fn caller_can_explicitly_select_k2_for_the_shared_shape() {
    let options = Utn57ConversionOptions {
        k_variant: Utn57KVariant::K2,
    };
    for (source, position) in [
        (K_INIT, Utn57Position::Init),
        (K_MEDI, Utn57Position::Medi),
        (K_FINA, Utn57Position::Fina),
    ] {
        assert_eq!(
            convert_zvvnmod_run_with_options(&[source], options).unwrap(),
            vec![Utn57PositionedWrittenUnit::new(
                Utn57WrittenUnit::K2,
                position
            )],
        );
    }
}

#[test]
fn k_variant_option_is_independent_of_actual_match_position() {
    let cases = [
        vec![K_INIT, A_FINA],
        vec![B_INIT, K_MEDI, A_FINA],
        vec![B_INIT, K_FINA],
    ];
    for input in cases {
        let default = convert_zvvnmod_run(&input).unwrap();
        assert!(default
            .iter()
            .any(|target| target.written_unit == Utn57WrittenUnit::K));
        assert!(!default
            .iter()
            .any(|target| target.written_unit == Utn57WrittenUnit::K2));

        let k2 = convert_zvvnmod_run_with_options(
            &input,
            Utn57ConversionOptions {
                k_variant: Utn57KVariant::K2,
            },
        )
        .unwrap();
        assert!(k2
            .iter()
            .any(|target| target.written_unit == Utn57WrittenUnit::K2));
        assert!(!k2
            .iter()
            .any(|target| target.written_unit == Utn57WrittenUnit::K));
    }
}

#[test]
fn aa_fina_uses_the_isolated_candidate_for_a_whole_run() {
    assert_eq!(
        convert_zvvnmod_run(&[AA_FINA]).unwrap(),
        vec![Utn57PositionedWrittenUnit::new(
            Utn57WrittenUnit::Aa,
            Utn57Position::Isol,
        )],
    );
}

#[test]
fn connected_aa_fina_uses_the_actual_final_position_candidate() {
    assert_eq!(
        convert_zvvnmod_run(&[S_INIT, AA_FINA]).unwrap(),
        vec![
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::S, Utn57Position::Init),
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Fina),
        ],
    );
}

#[test]
fn bowed_merged_code_before_aa_fina_preserves_its_decomposed_medial_tooth() {
    let expected = vec![
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::B, Utn57Position::Init),
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::A, Utn57Position::Medi),
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Fina),
    ];
    assert_eq!(convert_zvvnmod_run(&[B_A_INIT, AA_FINA]).unwrap(), expected);
    assert_eq!(
        convert_zvvnmod_run(&[B_INIT, A_MEDI, AA_FINA]).unwrap(),
        expected,
    );
}

#[test]
fn non_bowed_medial_a_before_aa_fina_preserves_its_tooth() {
    // Regression: removing context:A_MEDI_AA_FINA keeps N_INIT A_MEDI AA_FINA
    // distinct from N_INIT AA_FINA so non-bowed words preserve their medial tooth.
    let expected = vec![
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::N, Utn57Position::Init),
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::A, Utn57Position::Medi),
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Fina),
    ];
    assert_eq!(
        convert_zvvnmod_run(&[N_INIT, A_MEDI, AA_FINA]).unwrap(),
        expected
    );
    let zvvnmod = format!(
        "{}{}{}",
        N_INIT.as_char().unwrap(),
        A_MEDI.as_char().unwrap(),
        AA_FINA.as_char().unwrap(),
    );
    assert_eq!(
        zvvnmod_utn57::convert_zvvnmod_to_utn57(&zvvnmod).unwrap(),
        "\u{1828}\u{1820}\u{1820}\u{180B}"
    );
}

#[test]
fn reviewed_chachlag_long_rule_still_wins_over_aa_candidates() {
    assert_eq!(
        convert_zvvnmod_run(&[S_FINA, AA_FINA]).unwrap(),
        vec![
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::S, Utn57Position::Fina),
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Isol),
        ],
    );
}

#[test]
fn merged_code_is_decomposed_before_reviewed_mapping() {
    assert_eq!(
        convert_zvvnmod_run(&[B_I_INIT]).unwrap(),
        convert_zvvnmod_run(&[B_INIT, I_MEDI]).unwrap(),
    );
}

#[test]
fn ir_fina_is_replaced_before_decomposition_and_mapping() {
    assert_eq!(
        convert_zvvnmod_run(&[O_MEDI, IR_FINA]).unwrap(),
        convert_zvvnmod_run(&[UE_FINA]).unwrap(),
    );
}

#[test]
fn legacy_controls_are_discarded_before_all_conversion_stages() {
    assert_eq!(
        convert_zvvnmod_run(&[
            ZvvnmodCode(0xE140),
            B_INIT,
            ZvvnmodCode(0xE143),
            ZvvnmodCode(0xE144),
        ])
        .unwrap(),
        convert_zvvnmod_run(&[B_INIT]).unwrap(),
    );
}

#[test]
fn reviewed_multi_code_rule_wins_over_single_code_prefixes() {
    assert_eq!(
        convert_zvvnmod_run(&[A_INIT, AA_FINA]).unwrap(),
        vec![Utn57PositionedWrittenUnit::new(
            Utn57WrittenUnit::A,
            Utn57Position::Isol
        )],
    );
}

#[test]
fn connected_aa_without_a_longer_rule_uses_the_final_candidate() {
    assert_eq!(
        convert_zvvnmod_run(&[B_INIT, AA_FINA]).unwrap(),
        vec![
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::B, Utn57Position::Init),
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Fina),
        ],
    );
}

#[test]
fn retained_chachlag_codes_emit_aa_isol_without_decomposition_or_redundant_mvs() {
    assert_eq!(
        convert_zvvnmod_run(&[N_AA_FINA]).unwrap(),
        vec![
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::N, Utn57Position::Fina),
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Isol),
        ],
    );
    assert_eq!(
        convert_zvvnmod_run(&[HX_AA_FINA]).unwrap(),
        vec![
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Hx, Utn57Position::Fina),
            Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::Aa, Utn57Position::Isol),
        ],
    );
}

#[test]
fn reviewed_particle_corrections_win_over_direct_code_mappings() {
    let u = Utn57PositionedWrittenUnit::new;
    let cases = [
        (
            vec![A_INIT, CH_MEDI, A_MEDI, N_MEDI, N_MEDI, A_MEDI, A_FINA],
            vec![
                u(Utn57WrittenUnit::A, Utn57Position::Init),
                u(Utn57WrittenUnit::Ch, Utn57Position::Medi),
                u(Utn57WrittenUnit::A, Utn57Position::Medi),
                u(Utn57WrittenUnit::Hx, Utn57Position::Medi),
                u(Utn57WrittenUnit::A, Utn57Position::Medi),
                u(Utn57WrittenUnit::A, Utn57Position::Fina),
            ],
        ),
        (
            vec![O_INIT, O_MEDI, A_FINA],
            vec![
                u(Utn57WrittenUnit::O, Utn57Position::Init),
                u(Utn57WrittenUnit::Dd, Utn57Position::Fina),
            ],
        ),
        (
            vec![N_INIT, O_MEDI, G_MEDI, O_MEDI, A_FINA],
            vec![
                u(Utn57WrittenUnit::N, Utn57Position::Init),
                u(Utn57WrittenUnit::O, Utn57Position::Medi),
                u(Utn57WrittenUnit::G, Utn57Position::Medi),
                u(Utn57WrittenUnit::O, Utn57Position::Medi),
                u(Utn57WrittenUnit::Dd, Utn57Position::Fina),
            ],
        ),
        (
            vec![D_INIT, A_MEDI, N_MEDI, N_MEDI, A_MEDI, A_FINA],
            vec![
                u(Utn57WrittenUnit::D, Utn57Position::Init),
                u(Utn57WrittenUnit::A, Utn57Position::Medi),
                u(Utn57WrittenUnit::Hx, Utn57Position::Medi),
                u(Utn57WrittenUnit::A, Utn57Position::Medi),
                u(Utn57WrittenUnit::A, Utn57Position::Fina),
            ],
        ),
        (
            vec![D_INIT, A_MEDI, I_MEDI, AA_FINA],
            vec![
                u(Utn57WrittenUnit::D, Utn57Position::Init),
                u(Utn57WrittenUnit::A, Utn57Position::Medi),
                u(Utn57WrittenUnit::G, Utn57Position::Fina),
            ],
        ),
        (
            vec![D_INIT, O_MEDI, N_MEDI, N_MEDI, A_MEDI, R_FINA],
            vec![
                u(Utn57WrittenUnit::D, Utn57Position::Init),
                u(Utn57WrittenUnit::O, Utn57Position::Medi),
                u(Utn57WrittenUnit::Hx, Utn57Position::Medi),
                u(Utn57WrittenUnit::A, Utn57Position::Medi),
                u(Utn57WrittenUnit::R, Utn57Position::Fina),
            ],
        ),
    ];
    for (sources, expected) in cases {
        assert_eq!(convert_zvvnmod_run(&sources).unwrap(), expected);
    }
}

#[test]
fn nirugu_maps_to_a_non_positional_utn57_control() {
    assert_eq!(
        convert_zvvnmod_run(&[NIRUGU]).unwrap(),
        vec![Utn57PositionedWrittenUnit::new(
            Utn57WrittenUnit::Nirugu,
            Utn57Position::Control,
        )],
    );
}

#[test]
fn errors_preserve_the_failing_conversion_stage() {
    assert_eq!(
        convert_zvvnmod_run(&[IR_FINA]),
        Err(Utn57ConversionError::IrFina(IrFinaReplacementError {
            index: 0,
            preceding: None,
        })),
    );
    let unknown = ZvvnmodCode(0x10FFFF);
    assert_eq!(
        convert_zvvnmod_run(&[unknown]),
        Err(Utn57ConversionError::Mapping(Utn57MappingError {
            index: 0,
            code: unknown,
        })),
    );
}
