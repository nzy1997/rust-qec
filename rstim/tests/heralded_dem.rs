use rstim::dem::{DemInstruction, DemTarget};
use rstim::error_analyzer::{AnalyzeOptions, ErrorAnalyzer};
use rstim::parser::parse_lines;

const ERASE_WITH_TWO_DETECTORS: &str =
    "R 0\nHERALDED_ERASE(0.1) 0\nM 0\nDETECTOR rec[-2]\nDETECTOR rec[-1]";

fn error_terms(
    circuit: &str,
    approximate_disjoint_errors: bool,
) -> Result<Vec<(f64, Vec<DemTarget>)>, String> {
    let instructions = parse_lines(circuit).unwrap();
    let dem = ErrorAnalyzer::circuit_to_dem_with_options(
        &instructions,
        AnalyzeOptions {
            approximate_disjoint_errors,
            ..Default::default()
        },
    )?;
    Ok(dem
        .instructions()
        .iter()
        .filter_map(|instruction| match instruction {
            DemInstruction::Error {
                probability,
                targets,
            } => Some((*probability, targets.clone())),
            _ => None,
        })
        .collect())
}

#[test]
fn erasure_preserves_the_flag_in_each_error_mechanism() {
    use DemTarget::Detector;
    let expected = vec![
        (0.05, vec![Detector(0)]),
        (0.05, vec![Detector(0), Detector(1)]),
    ];
    assert_eq!(
        error_terms(ERASE_WITH_TWO_DETECTORS, true).unwrap(),
        expected
    );

    let removed_flag = ERASE_WITH_TWO_DETECTORS.replace("DETECTOR rec[-2]", "DETECTOR");
    assert_eq!(
        error_terms(&removed_flag, true).unwrap(),
        vec![(0.05, vec![Detector(1)])]
    );
    let folded_flag = removed_flag.replace("DETECTOR rec[-1]", "DETECTOR rec[-1] rec[-2]");
    assert_eq!(
        error_terms(&folded_flag, true).unwrap(),
        vec![(0.05, vec![Detector(1)])]
    );
}

#[test]
fn heralded_identity_flips_only_the_flag_without_approximation() {
    let circuit =
        "R 0\nHERALDED_PAULI_CHANNEL_1(0.1,0,0,0) 0\nM 0\nDETECTOR rec[-2]\nDETECTOR rec[-1]";
    assert_eq!(
        error_terms(circuit, false).unwrap(),
        vec![(0.1, vec![DemTarget::Detector(0)])]
    );
}

#[test]
fn zero_probability_heralds_have_no_error_mechanism() {
    for channel in ["HERALDED_ERASE(0)", "HERALDED_PAULI_CHANNEL_1(0,0,0,0)"] {
        let circuit = format!("R 0\n{channel} 0\nDETECTOR rec[-1]");
        assert!(error_terms(&circuit, true).unwrap().is_empty());
    }
}

#[test]
fn heralded_pauli_branches_use_their_own_target_record_and_xor_symptoms() {
    use DemTarget::{Detector, Observable};
    let circuit = "R 0 1\nHERALDED_PAULI_CHANNEL_1(0.01,0.02,0.04,0.08) 1 0\nM 0 1\nDETECTOR rec[-4] rec[-1]\nDETECTOR rec[-3]\nOBSERVABLE_INCLUDE(0) rec[-2]";
    let terms = error_terms(circuit, true).unwrap();
    let expected = [
        (0.09, vec![Detector(0)]),
        (0.09, vec![Detector(1)]),
        (0.06, vec![Detector(1), Observable(0)]),
    ];
    assert_eq!(terms.len(), expected.len());
    for ((probability, targets), (expected_probability, expected_targets)) in
        terms.iter().zip(expected)
    {
        assert_eq!(targets, &expected_targets);
        assert!((probability - expected_probability).abs() < 1e-12);
    }
}

#[test]
fn observed_herald_with_multiple_branches_requires_approximation() {
    for circuit in [
        ERASE_WITH_TWO_DETECTORS,
        "R 0\nHERALDED_PAULI_CHANNEL_1(0.1,0.2,0,0) 0\nM 0\nDETECTOR rec[-2]\nDETECTOR rec[-1]",
    ] {
        let error = error_terms(circuit, false).unwrap_err();
        assert!(error.contains("approximate_disjoint_errors"), "{error}");
    }
}

#[test]
fn unobserved_herald_preserves_data_only_decomposition() {
    let circuit = parse_lines(
        "R 0 1\nH 0\nCX 0 1\nHERALDED_PAULI_CHANNEL_1(0,0,0.1,0) 0\nMPP Z0*Z1 X0*X1\nDETECTOR rec[-2]\nDETECTOR rec[-1]",
    )
    .unwrap();
    let dem = ErrorAnalyzer::circuit_to_dem_decomposed(&circuit).unwrap();
    assert_eq!(
        dem.instructions(),
        &[DemInstruction::Error {
            probability: 0.1,
            targets: vec![DemTarget::Detector(0), DemTarget::Detector(1)],
        }],
    );
}

#[test]
fn decomposing_a_heralded_error_preserves_logical_parity() {
    let circuit = parse_lines(
        "R 0 1\nH 0\nCX 0 1\nHERALDED_PAULI_CHANNEL_1(0,0,0,0.1) 0\nMPP Z0*Z1 X0*X1\nDETECTOR rec[-2] rec[-1]\nDETECTOR rec[-2] rec[-3]\nOBSERVABLE_INCLUDE(0) rec[-2]",
    )
    .unwrap();
    let dem = ErrorAnalyzer::circuit_to_dem_decomposed(&circuit).unwrap();
    assert_eq!(
        dem.instructions(),
        &[DemInstruction::Error {
            probability: 0.1,
            targets: vec![DemTarget::Detector(0), DemTarget::Detector(1)],
        }],
    );
}
