use std::collections::HashSet;

use rand::{SeedableRng, rngs::StdRng};
use rstim::codegen::surface_code::rotated_memory_z_si1000;
use rstim::dual_rail_cavity::{
    CompiledDualRailCavity, DualRailParameters, DualRailShot, EndpointNoise, ErasureCheck,
};
use rstim::executor::Executor;
use rstim::ir::StimInstr;
use rstim::parser::parse_lines;
use rstim::transforms::flattened;

fn check(before_instruction: usize, qubit: u32, replenish_on_flag: bool) -> ErasureCheck {
    ErasureCheck {
        before_instruction,
        qubit,
        replenish_on_flag,
    }
}

#[test]
fn exhausts_erasure_before_and_after_cz_with_delayed_checks_and_reset() {
    let mut rng = StdRng::seed_from_u64(1330);
    for before in [false, true] {
        for after in [false, true] {
            for reset in [false, true] {
                let p_before = u8::from(before);
                let p_after = u8::from(after);
                let recovery = if reset { "R 0\nX 0" } else { "I 0\nI 0" };
                let circuit = parse_lines(&format!(
                    "R 0 1\nX 0\nH 1\nLOSS({p_before}) 0\nCZ 0 1\nLOSS({p_after}) 0\n\
                     MX 1\nCZ 0 1\nMX 1\n{recovery}\nCZ 0 1\nMX 1\n\
                     DETECTOR rec[-3]\nDETECTOR rec[-2]\nOBSERVABLE_INCLUDE(0) rec[-1]"
                ))
                .unwrap();
                // Input order differs from execution order. Checks remain out of the rec[] stream.
                let checks = [
                    check(11, 0, false),
                    check(4, 0, false),
                    check(6, 0, false),
                    check(circuit.len(), 0, false),
                ];
                let device =
                    CompiledDualRailCavity::compile(&circuit, &checks, Default::default()).unwrap();
                let shot = device.sample(&mut rng).unwrap();

                // Independent occupancy oracle. Wire 0 controls a phase flip of wire 1
                // precisely when occupied. Its logical state is one before every live CZ.
                let vacant_after_first = before || after;
                let vacant_at_last = vacant_after_first && !reset;
                let first = !before;
                let second = first ^ !vacant_after_first;
                let third = second ^ !vacant_at_last;
                assert_eq!(shot.measurements, [first, second, third]);
                assert_eq!(shot.detectors, [first ^ true, second]);
                assert_eq!(shot.observables, [third ^ true]);
                assert_eq!(
                    shot.heralds,
                    [vacant_at_last, before, vacant_after_first, vacant_at_last],
                );
            }
        }
    }
}

#[test]
fn check_classification_and_replenishment_follow_the_observed_flag() {
    let mut rng = StdRng::seed_from_u64(1331);
    let circuit = parse_lines("R 0 1\nLOSS(1) 0\nX 0\nH 1\nCZ 0 1\nMX 1").unwrap();
    let checks = [
        check(2, 0, false),
        check(2, 1, false),
        check(2, 0, true),
        check(2, 0, false),
    ];
    let perfect = CompiledDualRailCavity::compile(&circuit, &checks, Default::default()).unwrap();
    let imperfect = CompiledDualRailCavity::compile(
        &circuit,
        &checks,
        DualRailParameters {
            check_false_positive: 1.0,
            check_false_negative: 1.0,
            ..Default::default()
        },
    )
    .unwrap();

    let recovered = perfect.sample(&mut rng).unwrap();
    assert_eq!(recovered.heralds, [true, false, true, false]);
    assert_eq!(recovered.measurements, [true]);

    let missed = imperfect.sample(&mut rng).unwrap();
    assert_eq!(missed.heralds, [false, true, false, false]);
    assert_eq!(missed.measurements, [false]);
}

#[test]
fn asymmetric_endpoint_and_residual_noise_follow_cz_target_order() {
    let mut rng = StdRng::seed_from_u64(1332);
    for pair in ["0 1", "1 0"] {
        let circuit = parse_lines(&format!("R 0 1\nCZ {pair}")).unwrap();
        let device = CompiledDualRailCavity::compile(
            &circuit,
            &[check(2, 0, false), check(2, 1, false)],
            DualRailParameters {
                cz_first: EndpointNoise {
                    erasure: 1.0,
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            device.sample(&mut rng).unwrap().heralds,
            [pair == "0 1", pair == "1 0"]
        );
    }

    let circuit = parse_lines("RX 0\nR 1\nCZ 0 1\nMX 0\nM 1").unwrap();
    let device = CompiledDualRailCavity::compile(
        &circuit,
        &[],
        DualRailParameters {
            cz_first: EndpointNoise {
                pauli: [0.0, 0.0, 1.0],
                ..Default::default()
            },
            cz_second: EndpointNoise {
                pauli: [1.0, 0.0, 0.0],
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(device.sample(&mut rng).unwrap().measurements, [true, true]);

    for qubit in [0, 1] {
        let circuit = parse_lines(&format!("R 0 1\nH {qubit}\nCZ 0 1\nMX {qubit}")).unwrap();
        let device = CompiledDualRailCavity::compile(
            &circuit,
            &[],
            DualRailParameters {
                cz_joint_z: 1.0,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(device.sample(&mut rng).unwrap().measurements, [true]);
    }
}

#[test]
fn skipped_cz_does_not_apply_gate_noise_to_the_survivor() {
    let mut rng = StdRng::seed_from_u64(1333);
    let circuit = parse_lines("R 0 1\nLOSS(1) 0\nCZ 0 1\nM 1").unwrap();
    let device = CompiledDualRailCavity::compile(
        &circuit,
        &[check(3, 1, false)],
        DualRailParameters {
            cz_second: EndpointNoise {
                erasure: 1.0,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .unwrap();
    let shot = device.sample(&mut rng).unwrap();
    assert_eq!(shot.heralds, [false]);
    assert_eq!(shot.measurements, [false]);
}

#[test]
fn single_gate_and_tick_losses_precede_later_instruction_checks() {
    let circuit = parse_lines("R 0 1\nH 0\nTICK\nR 0\nM 0").unwrap();
    let checks = [
        check(2, 0, false),
        check(2, 1, false),
        check(3, 1, false),
        check(4, 0, false),
    ];
    let device = CompiledDualRailCavity::compile(
        &circuit,
        &checks,
        DualRailParameters {
            tick_erasure: 1.0,
            single: EndpointNoise {
                erasure: 1.0,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .unwrap();
    let mut rng = StdRng::seed_from_u64(1336);
    let shot = device.sample(&mut rng).unwrap();
    assert_eq!(shot.heralds, [true, false, true, false]);
    assert_eq!(shot.measurements, [false]);
}

#[test]
fn the_conditioned_fit_uses_flags_and_the_blind_fit_marginalizes_them() {
    let circuit =
        parse_lines("R 0 1\nM 0 1\nDETECTOR rec[-1]\nOBSERVABLE_INCLUDE(0) rec[-2]").unwrap();
    let device =
        CompiledDualRailCavity::compile(&circuit, &[check(1, 0, false)], Default::default())
            .unwrap();
    let row = |flag, logical| DualRailShot {
        measurements: vec![logical, false],
        detectors: vec![false],
        heralds: vec![flag],
        observables: vec![logical],
    };
    let training = [
        row(false, false),
        row(false, false),
        row(false, false),
        row(true, true),
        row(true, true),
    ];
    let decoder = device.fit_decoder(&training).unwrap();
    assert_eq!(decoder.predict(&[false], Some(&[true])).unwrap(), [true]);
    assert_eq!(decoder.predict(&[false], None).unwrap(), [false]);
    assert_eq!(decoder.predict(&[true], Some(&[true])).unwrap(), [false]);
}

#[test]
fn fit_decodes_joint_logicals_and_backs_off_from_unseen_checks() {
    let circuit = parse_lines(
        "R 0 1 2\nM 0 1 2\nDETECTOR rec[-1]\nOBSERVABLE_INCLUDE(0) rec[-3]\nOBSERVABLE_INCLUDE(1) rec[-2]",
    )
    .unwrap();
    let device = CompiledDualRailCavity::compile(
        &circuit,
        &[check(1, 0, false), check(1, 1, false)],
        Default::default(),
    )
    .unwrap();
    let mut training = Vec::new();
    for (count, flags, logical) in [
        (3, [true, false], [false, false]),
        (2, [true, false], [false, true]),
        (2, [true, false], [true, true]),
        (8, [false, false], [true, true]),
    ] {
        training.extend((0..count).map(|_| DualRailShot {
            measurements: vec![logical[0], logical[1], false],
            detectors: vec![false],
            heralds: flags.to_vec(),
            observables: logical.to_vec(),
        }));
    }
    let decoder = device.fit_decoder(&training).unwrap();
    // The second bit alone favors true, while the joint conditioned mode is 00.
    assert_eq!(
        decoder.predict(&[false], Some(&[true, false])).unwrap(),
        [false, false]
    );
    let blind = decoder.predict(&[false], None).unwrap();
    assert_eq!(blind, [true, true]);
    assert_eq!(
        decoder.predict(&[false], Some(&[true, true])).unwrap(),
        blind
    );
    assert!(decoder.predict(&[], None).is_err());
    assert!(decoder.predict(&[false], Some(&[])).is_err());
    assert!(device.fit_decoder(&[]).is_err());
}

#[test]
fn rejects_bad_check_locations_probabilities_and_storage_work() {
    let circuit = parse_lines("R 0 1\nCZ 0 1").unwrap();
    for checks in [[check(3, 0, false)], [check(0, 2, false)]] {
        assert!(CompiledDualRailCavity::compile(&circuit, &checks, Default::default()).is_err());
    }
    for bad in [f64::NAN, -0.1, 1.1] {
        let parameters = DualRailParameters {
            check_false_negative: bad,
            ..Default::default()
        };
        assert!(CompiledDualRailCavity::compile(&circuit, &[], parameters).is_err());
    }
    let wires = (0..4_096)
        .map(|q| q.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    let oversized = parse_lines(&format!("R {wires}\n{}", "TICK\n".repeat(256))).unwrap();
    let parameters = DualRailParameters {
        tick_erasure: 0.1,
        ..Default::default()
    };
    let error = CompiledDualRailCavity::compile(&oversized, &[], parameters)
        .err()
        .unwrap();
    assert!(error.contains("storage trials"), "{error}");
}

#[test]
fn loss_traces_entanglement_and_measure_reset_reopens_the_wire() {
    let circuit = parse_lines("R 0 1\nH 0 1\nCZ 0 1\nH 1\nLOSS(1) 0\nMRX 0\nM 1\nMX 0").unwrap();
    let device = CompiledDualRailCavity::compile(
        &circuit,
        &[check(5, 0, false), check(6, 0, false)],
        Default::default(),
    )
    .unwrap();
    let mut rng = StdRng::seed_from_u64(1334);
    let mut outcomes = [0; 4];
    for _ in 0..256 {
        let shot = device.sample(&mut rng).unwrap();
        assert_eq!(shot.heralds, [true, false]);
        assert!(!shot.measurements[2]);
        let index = usize::from(shot.measurements[0]) + 2 * usize::from(shot.measurements[1]);
        outcomes[index] += 1;
    }
    assert!(
        outcomes.into_iter().all(|count| count >= 40 && count <= 88),
        "{outcomes:?}"
    );
}

#[test]
fn zero_cavity_noise_reduces_to_the_underlying_si1000_circuit() {
    for p in [0.0, 0.001] {
        let circuit = flattened(&rotated_memory_z_si1000(3, 3, p).unwrap());
        let device = CompiledDualRailCavity::compile(&circuit, &[], Default::default()).unwrap();
        let mut reference = Executor::from_instrs(circuit).unwrap();
        let mut source_rng = StdRng::seed_from_u64(1335);
        let mut cavity_rng = source_rng.clone();
        for _ in 0..16 {
            let expected = reference.run(&mut source_rng).unwrap();
            let actual = device.sample(&mut cavity_rng).unwrap();
            assert_eq!(actual.measurements, expected.measurements);
            assert_eq!(actual.detectors, expected.detectors);
            assert_eq!(actual.observables, [expected.observables[0].1]);
        }
    }
}

fn sample(device: &CompiledDualRailCavity, count: usize, seed: u64) -> Vec<DualRailShot> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..count)
        .map(|_| device.sample(&mut rng).unwrap())
        .collect()
}

#[test]
fn paired_distance_three_memory_comparison_uses_the_same_evaluation_shots() {
    const TRAIN_SHOTS: usize = 4_096;
    const EVAL_SHOTS: usize = 1_024;
    let mut circuit = flattened(&rotated_memory_z_si1000(3, 3, 0.0).unwrap());
    let ancillas: Vec<_> = circuit
        .iter()
        .find(|instr| instr.name() == Some("M"))
        .unwrap()
        .targets()
        .unwrap()
        .iter()
        .map(|target| target.qubit_index().unwrap())
        .collect();
    assert_eq!(ancillas.len(), 8);
    let mut checks = Vec::new();
    for (index, instr) in circuit.iter_mut().enumerate() {
        let StimInstr::Op { name, targets, .. } = instr else {
            unreachable!("flattened circuit");
        };
        if name == "CZ" {
            // CZ is symmetric ideally. Put syndrome ancillas at the noisy first endpoint.
            for pair in targets.chunks_exact_mut(2) {
                if ancillas.contains(&pair[1].qubit_index().unwrap()) {
                    pair.swap(0, 1);
                }
                assert!(ancillas.contains(&pair[0].qubit_index().unwrap()));
                assert!(!ancillas.contains(&pair[1].qubit_index().unwrap()));
            }
        }
        if name == "M" {
            let is_round_readout = targets.len() == ancillas.len();
            for q in 0..17 {
                checks.push(check(index, q, is_round_readout && !ancillas.contains(&q)));
            }
        }
    }
    assert_eq!(checks.len(), 4 * 17);
    let paper = DualRailParameters::published_cz_profile();
    let mut stress = paper;
    stress.cz_first.erasure *= 5.0;
    stress.cz_second.erasure *= 5.0;
    for (name, parameters) in [("paper", paper), ("erasure-stress", stress)] {
        let device = CompiledDualRailCavity::compile(&circuit, &checks, parameters).unwrap();
        let training = sample(&device, TRAIN_SHOTS, 1_330_001);
        let evaluation = sample(&device, EVAL_SHOTS, 1_330_002);
        let decoder = device.fit_decoder(&training).unwrap();
        let observed_cells: HashSet<_> = training
            .iter()
            .map(|shot| (shot.detectors.as_slice(), shot.heralds.as_slice()))
            .collect();
        let mut both_correct = 0;
        let mut conditioned_only = 0;
        let mut blind_only = 0;
        let mut both_wrong = 0;
        let mut flagged_shots = 0;
        let mut matched_flagged = 0;
        for shot in &evaluation {
            assert_eq!(shot.detectors.len(), 24);
            assert_eq!(shot.heralds.len(), checks.len());
            assert_eq!(shot.observables.len(), 1);
            if shot.heralds.iter().any(|&flag| flag) {
                flagged_shots += 1;
                matched_flagged += usize::from(
                    observed_cells.contains(&(shot.detectors.as_slice(), shot.heralds.as_slice())),
                );
            }
            let conditioned = decoder
                .predict(&shot.detectors, Some(&shot.heralds))
                .unwrap();
            let blind = decoder.predict(&shot.detectors, None).unwrap();
            match (conditioned == shot.observables, blind == shot.observables) {
                (true, true) => both_correct += 1,
                (true, false) => conditioned_only += 1,
                (false, true) => blind_only += 1,
                (false, false) => both_wrong += 1,
            }
        }
        assert_eq!(
            both_correct + conditioned_only + blind_only + both_wrong,
            EVAL_SHOTS
        );
        assert!(flagged_shots > 0);
        assert!(matched_flagged > 0);
        eprintln!(
            "{name}: d=3 rounds=3 train={TRAIN_SHOTS} eval={EVAL_SHOTS} flagged={flagged_shots} matched_flagged={matched_flagged} conditioned_errors={} blind_errors={} conditioned_only={conditioned_only} blind_only={blind_only}",
            blind_only + both_wrong,
            conditioned_only + both_wrong,
        );
    }
}
