use rand::{SeedableRng, rngs::StdRng};
use rstim::executor::Executor;
use rstim::herald_conditioned_decode::{CompiledHeraldDecoder, HeraldDecodeError};
use rstim::m2d::measurements_to_detections;
use rstim::parser::parse_lines;
use rstim::sampler::{SampleOptions, SampleOutputMode, sample_batch, sample_batch_with_options};

const TWO_SITES: &str = concat!(
    "R 0 1\n",
    "X 0\n",
    "X_ERROR(0.4375) 0\n",
    "X_ERROR(0.125) 1\n",
    "MPAD 0\n",
    "HERALDED_ERASE(0.4) 1 0\n",
    "M 0 1\n",
    "DETECTOR rec[-2] rec[-1]\n",
    "OBSERVABLE_INCLUDE(0) rec[-1]\n",
);

// In this Z-basis circuit I and Z preserve the data bit, while X and Y toggle it.
// Each flagged site contributes exactly one of the four equally likely Pauli draws.
fn pauli_draws(flag: bool) -> &'static [(bool, f64)] {
    if flag {
        &[(false, 0.25), (true, 0.25), (true, 0.25), (false, 0.25)]
    } else {
        &[(false, 1.0)]
    }
}

fn likelihoods(
    detector: bool,
    on_wire_one: &[(bool, f64)],
    on_wire_zero: &[(bool, f64)],
) -> [f64; 2] {
    let mut weights = [0.0; 2];
    for (noise_zero, p_zero) in [(false, 9.0 / 16.0), (true, 7.0 / 16.0)] {
        for (noise_one, p_one) in [(false, 7.0 / 8.0), (true, 1.0 / 8.0)] {
            for &(erase_one, p_erase_one) in on_wire_one {
                for &(erase_zero, p_erase_zero) in on_wire_zero {
                    let measurement_zero = noise_zero ^ erase_zero;
                    let measurement_one = noise_one ^ erase_one;
                    if measurement_zero ^ measurement_one == detector {
                        weights[usize::from(measurement_one)] +=
                            p_zero * p_one * p_erase_zero * p_erase_one;
                    }
                }
            }
        }
    }
    weights
}

fn expected_prediction(detector: bool, flags: [bool; 2]) -> bool {
    let [zero, one] = likelihoods(detector, pauli_draws(flags[0]), pauli_draws(flags[1]));
    one > zero
}

#[test]
fn matches_exhaustive_categorical_likelihood_with_zero_one_or_two_active_sites() {
    let circuit = parse_lines(TWO_SITES).unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    assert_eq!(decoder.herald_measurement_indices(), [1, 2]);

    for first in [false, true] {
        for second in [false, true] {
            let flags = [first, second];
            for detector in [false, true] {
                let actual = decoder.decode(&[detector], &flags).unwrap();
                assert_eq!(
                    actual,
                    [expected_prediction(detector, flags)],
                    "detector={detector} heralds={flags:?}",
                );
            }
        }
    }
}

#[test]
fn the_same_syndrome_rejects_dropped_heralds_and_independent_pauli_alternatives() {
    let circuit = parse_lines(TWO_SITES).unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    let syndrome = [true];
    let active = [true, false];
    let cleared = [false, false];

    assert!(expected_prediction(true, active));
    assert!(!expected_prediction(true, cleared));
    assert_eq!(decoder.decode(&syndrome, &active).unwrap(), [true]);
    assert_eq!(decoder.decode(&syndrome, &cleared).unwrap(), [false]);

    // Negative control: allow any subset of I/X/Y/Z to occur independently.
    let mut independent = [0.0; 2];
    for subset in 0u32..16 {
        let mass = 0.25f64.powi(subset.count_ones() as i32)
            * 0.75f64.powi((4 - subset.count_ones()) as i32);
        let data_flip = (subset & 0b0110).count_ones() % 2;
        independent[data_flip as usize] += mass;
    }
    let [zero, one] = likelihoods(
        true,
        &[(false, independent[0]), (true, independent[1])],
        pauli_draws(false),
    );
    assert!(
        zero > one,
        "independent alternatives must prefer the wrong logical"
    );
}

#[test]
fn uses_herald_records_from_direct_circuit_samples() {
    let circuit = parse_lines(TWO_SITES).unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    let mut rng = StdRng::seed_from_u64(1329);
    let samples = sample_batch_with_options(
        &circuit,
        256,
        &mut rng,
        SampleOptions {
            output_mode: SampleOutputMode::MeasurementsOnly,
            ..Default::default()
        },
    )
    .unwrap();
    let flips = measurements_to_detections(&circuit, &samples.measurements).unwrap();
    let mut seen = [false; 4];
    for shot in 0..256 {
        let [rec_one, rec_zero] = decoder.herald_measurement_indices() else {
            panic!("expected two herald records");
        };
        let flags = [
            samples.measurements.get(*rec_one, shot),
            samples.measurements.get(*rec_zero, shot),
        ];
        let detector = flips.detections.get(0, shot);
        let observed_logical = usize::from(flips.observable_flips.get(0, shot));
        let masses = likelihoods(detector, pauli_draws(flags[0]), pauli_draws(flags[1]));
        assert!(masses[observed_logical] > 0.0);
        assert_eq!(
            decoder.decode(&[detector], &flags).unwrap(),
            [expected_prediction(detector, flags)],
        );
        seen[usize::from(flags[0]) + 2 * usize::from(flags[1])] = true;
    }
    assert_eq!(seen, [true; 4]);
}

#[test]
fn biased_herald_sums_fault_paths_and_applies_direct_flag_parity() {
    let circuit = parse_lines(
        "R 0\nHERALDED_PAULI_CHANNEL_1(0.124,0.116,0.104,0.056) 0\nM 0\n\
         DETECTOR rec[-2]\nOBSERVABLE_INCLUDE(0) rec[-1]\nOBSERVABLE_INCLUDE(1) rec[-2]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    // The I branch is most likely individually. X and Y together are more likely than I and Z.
    assert_eq!(decoder.decode(&[true], &[true]).unwrap(), [true, true]);
    assert_eq!(decoder.decode(&[false], &[false]).unwrap(), [false, false]);
    assert_eq!(
        decoder.decode(&[false], &[true]),
        Err(HeraldDecodeError::ImpossibleSyndrome),
    );
}

#[test]
fn rejects_impossible_heralds_and_misaligned_inputs() {
    let circuit =
        parse_lines("R 0 1\nHERALDED_ERASE(0) 0\nHERALDED_ERASE(1) 1\nM 0 1\nDETECTOR rec[-2]")
            .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    assert!(matches!(
        decoder.decode(&[], &[false, true]),
        Err(HeraldDecodeError::InvalidShot(_)),
    ));
    assert!(matches!(
        decoder.decode(&[false], &[false]),
        Err(HeraldDecodeError::InvalidShot(_)),
    ));
    assert_eq!(
        decoder.decode(&[false], &[true, true]),
        Err(HeraldDecodeError::ImpossibleHerald { site: 0 }),
    );
    assert_eq!(
        decoder.decode(&[false], &[false, false]),
        Err(HeraldDecodeError::ImpossibleHerald { site: 1 }),
    );
    assert!(decoder.decode(&[false], &[false, true]).unwrap().is_empty());
}

#[test]
fn includes_two_qubit_pauli_faults_and_readout_noise() {
    let circuit = parse_lines(
        "R 0 1\nPAULI_CHANNEL_2(0,0,0,1,0,0,0,0,0,0,0,0,0,0,0) 0 1\nM(1) 0 1\n\
         DETECTOR rec[-2]\nOBSERVABLE_INCLUDE(0) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    let mut rng = StdRng::seed_from_u64(1330);
    let output = sample_batch(&circuit, 1, &mut rng).unwrap();
    assert!(!output.detections.get(0, 0));
    assert!(output.observable_flips.get(0, 0));
    assert_eq!(decoder.decode(&[false], &[]).unwrap(), [true]);
    assert_eq!(
        decoder.decode(&[true], &[]),
        Err(HeraldDecodeError::ImpossibleSyndrome),
    );
}

#[test]
fn extremely_rare_positive_mass_is_still_decodable() {
    let circuit = parse_lines(
        "R 0 1\nX_ERROR(1e-200) 0 1\nM 0 1\nDETECTOR rec[-2]\nDETECTOR rec[-1]\n\
         OBSERVABLE_INCLUDE(0) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    assert_eq!(decoder.decode(&[true, true], &[]).unwrap(), [true]);

    let subnormal = parse_lines(
        "R 0\nDEPOLARIZE1(5e-324) 0\nM 0\nDETECTOR rec[-1]\nOBSERVABLE_INCLUDE(0) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&subnormal).unwrap();
    assert_eq!(decoder.decode(&[true], &[]).unwrap(), [true]);
}

#[test]
fn exhausts_distinct_pauli_effects_on_a_bell_pair() {
    let circuit = parse_lines(
        "R 0 1\nH 0\nCX 0 1\nHERALDED_PAULI_CHANNEL_1(0.03125,0.0625,0.125,0.28125) 0\n\
         HERALDED_ERASE(0.5) 1\nMPP Z0*Z1 X0*X1\nDETECTOR rec[-2]\nOBSERVABLE_INCLUDE(0) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();

    // Each entry gives the eigenvalue signs a Pauli toggles in the two Bell checks.
    let effects = [(false, false), (true, false), (true, true), (false, true)];
    for first in [false, true] {
        for second in [false, true] {
            let biased = if first { [1, 2, 4, 9] } else { [16, 0, 0, 0] };
            let uniform = if second { [4; 4] } else { [16, 0, 0, 0] };
            let mut mass = [[0; 2]; 2];
            for (a, &(d_a, l_a)) in effects.iter().enumerate() {
                for (b, &(d_b, l_b)) in effects.iter().enumerate() {
                    mass[usize::from(d_a ^ d_b)][usize::from(l_a ^ l_b)] += biased[a] * uniform[b];
                }
            }
            for detector in [false, true] {
                let [zero, one] = mass[usize::from(detector)];
                let expected = if zero + one == 0 {
                    Err(HeraldDecodeError::ImpossibleSyndrome)
                } else {
                    Ok(vec![one > zero])
                };
                assert_eq!(
                    decoder.decode(&[detector], &[first, second]),
                    expected,
                    "detector={detector} heralds={:?}",
                    [first, second],
                );
            }
        }
    }
}

#[test]
fn rejects_feedback_and_nondeterministic_logical_parities() {
    for text in [
        "R 0 1\nHERALDED_ERASE(0.5) 0\nCX rec[-1] 1\nM 1\nDETECTOR rec[-1]",
        "H 0\nM 0\nOBSERVABLE_INCLUDE(0) rec[-1]",
        "R 0\nMPP X0 Z0\nOBSERVABLE_INCLUDE(0) rec[-1]",
    ] {
        let circuit = parse_lines(text).unwrap();
        assert!(matches!(
            CompiledHeraldDecoder::compile(&circuit),
            Err(HeraldDecodeError::InvalidCircuit(_)),
        ));
    }
}

#[test]
fn follows_paired_gate_and_measurement_order_seen_by_the_tableau() {
    let mut rng = StdRng::seed_from_u64(1329);
    for (suffix, expected) in [
        (
            "CX 0 1 1 2\nM 2\nOBSERVABLE_INCLUDE(0) rec[-1]",
            &[true][..],
        ),
        (
            "CXSWAP 0 1\nM 0\nOBSERVABLE_INCLUDE(0) rec[-1]",
            &[true][..],
        ),
        (
            "SWAPCX 0 1\nM 0\nOBSERVABLE_INCLUDE(0) rec[-1]",
            &[false][..],
        ),
        (
            "MZZ 0 1 2 3\nOBSERVABLE_INCLUDE(0) rec[-2]\nOBSERVABLE_INCLUDE(1) rec[-1]",
            &[true, false][..],
        ),
    ] {
        let circuit = parse_lines(&format!(
            "R 0 1 2 3\nHERALDED_PAULI_CHANNEL_1(0,1,0,0) 0\n{suffix}"
        ))
        .unwrap();
        let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
        let shot = Executor::from_instrs(circuit)
            .unwrap()
            .run(&mut rng)
            .unwrap();
        let flags: Vec<_> = decoder
            .herald_measurement_indices()
            .iter()
            .map(|&record| shot.measurements[record])
            .collect();
        assert_eq!(flags, [true]);
        let observed: Vec<_> = shot.observables.into_iter().map(|(_, bit)| bit).collect();
        assert_eq!(observed, expected, "{suffix}");
        assert_eq!(decoder.decode(&[], &flags).unwrap(), observed, "{suffix}");
    }
}

#[test]
fn ties_use_the_lexicographically_first_logical_signature() {
    let circuit = parse_lines(
        "R 0\nHERALDED_PAULI_CHANNEL_1(0.25,0.125,0.375,0.25) 0\nM 0\nOBSERVABLE_INCLUDE(0) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    assert_eq!(decoder.decode(&[], &[true]).unwrap(), [false]);
}

#[test]
fn a_rare_observed_herald_does_not_round_away_another_sites_preference() {
    let circuit = parse_lines(
        "R 0 1\nHERALDED_PAULI_CHANNEL_1(0.49999999999999,0.50000000000001,0,0) 0\n\
         HERALDED_PAULI_CHANNEL_1(1e-200,0,0,0) 1\nM 0\n\
         DETECTOR rec[-2]\nOBSERVABLE_INCLUDE(0) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    assert_eq!(decoder.decode(&[true], &[true, true]).unwrap(), [true]);
}

#[test]
fn maximizes_joint_logical_likelihood_instead_of_individual_bits() {
    let circuit = parse_lines(
        "R 0 1\nH 0\nCX 0 1\nHERALDED_PAULI_CHANNEL_1(0.1875,0.03125,0.125,0.15625) 0\n\
         MPP Z0*Z1 X0*X1\nOBSERVABLE_INCLUDE(0) rec[-2]\nOBSERVABLE_INCLUDE(1) rec[-1]",
    )
    .unwrap();
    let decoder = CompiledHeraldDecoder::compile(&circuit).unwrap();
    // Conditional masses by signature are 00=.375, 10=.0625, 11=.25, 01=.3125.
    assert_eq!(decoder.decode(&[], &[true]).unwrap(), [false, false]);
}

#[test]
fn bounds_reverse_analysis_even_without_pauli_probes() {
    let text = format!("R 5000\nM 5000\n{}", "DETECTOR rec[-1]\n".repeat(1001));
    let circuit = parse_lines(&text).unwrap();
    assert!(matches!(
        CompiledHeraldDecoder::compile(&circuit),
        Err(HeraldDecodeError::WorkLimitExceeded),
    ));
}
