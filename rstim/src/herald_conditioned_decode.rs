use std::{collections::BTreeMap, error::Error, fmt};

use crate::dem::DemTarget;
use crate::error_analyzer::{ErrorAnalyzer, PauliEffect, PauliEffectProbe};
use crate::ir::{PauliBasis, StimInstr, StimTarget};
use crate::measurement_transform::{CheckedMeasurementLayout, MeasurementTransformLimits};
use crate::{stats, validation};

const MAX_CIRCUIT_ITEMS: usize = 100_000;
const MAX_PROBES: usize = 100_000;
const MAX_EFFECT_TERMS: usize = 10_000_000;
const MAX_STATES: usize = 100_000;
const MAX_WORK: usize = 10_000_000;

// Each key is a sorted set of detector and logical flips. Values are log weights.
type Distribution = BTreeMap<Vec<DemTarget>, f64>;

/// Failure to compile a circuit or decode a detector and herald row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeraldDecodeError {
    InvalidCircuit(String),
    InvalidShot(String),
    ImpossibleHerald { site: usize },
    ImpossibleSyndrome,
    WorkLimitExceeded,
}

impl fmt::Display for HeraldDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCircuit(message) => write!(f, "invalid herald decoder circuit: {message}"),
            Self::InvalidShot(message) => write!(f, "invalid herald decoder shot: {message}"),
            Self::ImpossibleHerald { site } => {
                write!(f, "herald at site {site} has zero probability")
            }
            Self::ImpossibleSyndrome => {
                write!(f, "syndrome has zero probability given the heralds")
            }
            Self::WorkLimitExceeded => write!(f, "exact herald decoding work limit exceeded"),
        }
    }
}

impl Error for HeraldDecodeError {}

/// Exact, bounded posterior decoder for instantaneous heralded Pauli faults.
///
/// Supports flat Clifford circuits with deterministic detector and observable parities
/// in the noiseless reference, without classical feedback or sweep bits. Noise can include
/// `HERALDED_ERASE`, `HERALDED_PAULI_CHANNEL_1`, single- and two-qubit Pauli channels,
/// and independent measurement readout flips. Persistent loss and correlated-error
/// instructions are outside this circuit subset.
///
/// Equal computed likelihoods favor the lexicographically first list of flipped observable indices.
#[derive(Debug)]
pub struct CompiledHeraldDecoder {
    num_detectors: usize,
    num_observables: usize,
    herald_measurements: Vec<usize>,
    herald_channels: Vec<(f64, Distribution)>,
    background: Distribution,
}

impl CompiledHeraldDecoder {
    /// Compile the circuit once and reuse its effects for detector and herald rows.
    pub fn compile(instrs: &[StimInstr]) -> Result<Self, HeraldDecodeError> {
        if instrs
            .iter()
            .any(|instr| matches!(instr, StimInstr::Repeat { .. }))
        {
            return Err(invalid_circuit(
                "REPEAT blocks must be expanded before compilation",
            ));
        }
        validation::validate_circuit(instrs).map_err(HeraldDecodeError::InvalidCircuit)?;
        let layout = CheckedMeasurementLayout::from_circuit_with_limits(
            instrs,
            MeasurementTransformLimits {
                max_expanded_instructions: MAX_CIRCUIT_ITEMS as u64,
                max_measurements: MAX_CIRCUIT_ITEMS as u64,
                max_detectors: MAX_CIRCUIT_ITEMS as u64,
                max_observables: MAX_CIRCUIT_ITEMS as u64,
                max_parity_terms: MAX_EFFECT_TERMS as u64,
                ..Default::default()
            },
        )
        .map_err(|error| invalid_circuit(error.to_string()))?;

        let max_qubit = instrs
            .iter()
            .filter_map(StimInstr::targets)
            .flatten()
            .filter_map(StimTarget::qubit_index)
            .max();
        if max_qubit.is_some_and(|qubit| qubit as usize >= MAX_CIRCUIT_ITEMS) {
            return Err(invalid_circuit(
                "qubit index exceeds the herald analysis limit",
            ));
        }

        // Check live reverse-analysis storage as well as the output probe budget. Each
        // qubit has two sensitivity sets and each measurement has one record set.
        let qubits = max_qubit.map_or(0, |qubit| qubit as usize + 1);
        let sensitivity_slots = 2 * qubits + layout.num_measurements();
        let symptoms = instrs
            .iter()
            .filter(|instr| {
                matches!(instr.name(), Some("DETECTOR" | "OBSERVABLE_INCLUDE"))
                    && instr.targets().is_some_and(|targets| !targets.is_empty())
            })
            .count();
        if sensitivity_slots.saturating_mul(symptoms) > MAX_EFFECT_TERMS {
            return Err(HeraldDecodeError::WorkLimitExceeded);
        }

        let record_effects = record_effects(&layout);
        let mut noiseless = Vec::new();
        let mut plans = Vec::new();
        let mut probes = Vec::new();
        let mut background = BTreeMap::from([(Vec::new(), 0.0)]);
        let mut work = 0;
        let mut record = 0;
        for instr in instrs {
            let StimInstr::Op {
                name,
                args,
                targets,
                ..
            } = instr
            else {
                unreachable!("repeat blocks were rejected");
            };
            let name = name.as_str();
            if !matches!(name, "DETECTOR" | "OBSERVABLE_INCLUDE")
                && targets
                    .iter()
                    .any(|target| matches!(target, StimTarget::Rec(_) | StimTarget::Sweep(_)))
            {
                return Err(invalid_circuit(
                    "classical feedback and sweep bits are unsupported",
                ));
            }
            let measurement_count = stats::num_measurements(std::slice::from_ref(instr));
            if let Some(law) = pauli_law(name, args) {
                for (slot, qubits) in targets.chunks_exact(law.arity).enumerate() {
                    if law.herald_probability.is_none()
                        && !law.weights[1..].iter().any(|&p| p > 0.0)
                    {
                        continue;
                    }
                    if probes.len() + 3 * qubits.len() > MAX_PROBES {
                        return Err(HeraldDecodeError::WorkLimitExceeded);
                    }
                    let probe_start = probes.len();
                    for qubit in qubits {
                        for basis in [PauliBasis::X, PauliBasis::Y, PauliBasis::Z] {
                            probes.push(PauliEffectProbe {
                                insertion: noiseless.len(),
                                qubit: qubit.qubit_index().expect("validated noise target"),
                                basis,
                            });
                        }
                    }
                    plans.push(ChannelPlan {
                        weights: law.weights.clone(),
                        probe_start,
                        herald: law
                            .herald_probability
                            .map(|probability| (record + slot, probability)),
                    });
                }
                if law.herald_probability.is_some() {
                    let bits = vec![StimTarget::Qubit(0); measurement_count];
                    noiseless.push(StimInstr::new("MPAD", Vec::new(), bits));
                }
            } else {
                if matches!(
                    name,
                    "LOSS" | "E" | "CORRELATED_ERROR" | "ELSE_CORRELATED_ERROR"
                ) || matches!(
                    name,
                    "ML" | "MXL" | "MYL" | "MZL" | "MRL" | "MRXL" | "MRYL" | "MRZL"
                ) {
                    return Err(invalid_circuit(format!("unsupported instruction {name}")));
                }
                let p = args.first().copied().unwrap_or(0.0);
                if name == "MPAD" && p > 0.0 {
                    return Err(invalid_circuit("noisy MPAD is unsupported"));
                }
                if is_readout(name) && p > 0.0 {
                    for effects in &record_effects[record..record + measurement_count] {
                        let mut channel = Distribution::new();
                        add_probability(&mut channel, Vec::new(), 1.0 - p);
                        add_probability(&mut channel, effects.clone(), p);
                        apply(&mut background, &channel, &mut work)?;
                    }
                    noiseless.push(StimInstr::new(name, Vec::new(), targets.clone()));
                } else {
                    noiseless.push(instr.clone());
                }
            }
            record += measurement_count;
        }
        // Probes can target a wire that occurs only in a removed noise instruction.
        if let Some(qubit) = max_qubit {
            noiseless.push(StimInstr::new(
                "I",
                Vec::new(),
                vec![StimTarget::Qubit(qubit)],
            ));
        }
        let effects = ErrorAnalyzer::circuit_pauli_effects_with_target_limit(
            &noiseless,
            &probes,
            MAX_EFFECT_TERMS,
        )
        .map_err(|error| match error {
            crate::error_analyzer::PauliEffectAnalysisError::Circuit(message) => {
                invalid_circuit(message)
            }
            crate::error_analyzer::PauliEffectAnalysisError::TargetTermLimitExceeded { .. } => {
                HeraldDecodeError::WorkLimitExceeded
            }
        })?;
        let mut decoder = Self {
            num_detectors: layout.num_detectors(),
            num_observables: layout.num_observables(),
            herald_measurements: Vec::new(),
            herald_channels: Vec::new(),
            background,
        };
        for plan in plans {
            let flag_effect = plan
                .herald
                .map(|(record, _)| record_effects[record].as_slice())
                .unwrap_or(&[]);
            let channel = plan.resolve(&effects, flag_effect);
            if let Some((record, probability)) = plan.herald {
                decoder.herald_measurements.push(record);
                decoder.herald_channels.push((probability, channel));
            } else {
                apply(&mut decoder.background, &channel, &mut work)?;
            }
        }
        Ok(decoder)
    }

    /// Zero-based measurement-record indices, in circuit and target order.
    /// Pass the sampled bits at these indices to [`Self::decode`] in this order.
    pub fn herald_measurement_indices(&self) -> &[usize] {
        &self.herald_measurements
    }

    /// Predict the joint logical-flip vector relative to the noiseless reference.
    /// The detector input contains reference-relative flips at the circuit's full
    /// detector width, including detectors on flag records. Use
    /// [`crate::m2d::measurements_to_detections`] to obtain these flips from raw samples.
    /// The herald input contains the raw measured flag bits.
    pub fn decode(
        &self,
        detectors: &[bool],
        heralds: &[bool],
    ) -> Result<Vec<bool>, HeraldDecodeError> {
        for (name, actual, expected) in [
            ("detector", detectors.len(), self.num_detectors),
            ("herald", heralds.len(), self.herald_channels.len()),
        ] {
            if actual != expected {
                return Err(HeraldDecodeError::InvalidShot(format!(
                    "expected {expected} {name} bits, got {actual}"
                )));
            }
        }
        let mut posterior = None;
        let mut work = 0;
        for (site, (&observed, (probability, channel))) in
            heralds.iter().zip(&self.herald_channels).enumerate()
        {
            if (observed && *probability == 0.0) || (!observed && *probability == 1.0) {
                return Err(HeraldDecodeError::ImpossibleHerald { site });
            }
            if observed && !identity_channel(channel) {
                posterior = Some(convolve(
                    posterior.as_ref().unwrap_or(&self.background),
                    channel,
                    &mut work,
                )?);
            }
        }
        let syndrome: Vec<_> = detectors
            .iter()
            .enumerate()
            .filter_map(|(index, &bit)| bit.then_some(DemTarget::Detector(index)))
            .collect();
        let candidates = posterior
            .as_ref()
            .unwrap_or(&self.background)
            .iter()
            .filter_map(|(effects, &log_probability)| {
                let detector_count =
                    effects.partition_point(|effect| matches!(effect, DemTarget::Detector(_)));
                (effects[..detector_count] == syndrome)
                    .then_some((&effects[detector_count..], log_probability))
            });
        let effects = most_likely(candidates).ok_or(HeraldDecodeError::ImpossibleSyndrome)?;
        let mut prediction = vec![false; self.num_observables];
        for effect in effects {
            let DemTarget::Observable(index) = *effect else {
                unreachable!("Pauli probes return detector and observable targets");
            };
            prediction[index] = true;
        }
        Ok(prediction)
    }
}

// Callers enumerate logical signatures in sorted order so ties are deterministic.
pub(crate) fn most_likely<K, W: PartialOrd>(candidates: impl Iterator<Item = (K, W)>) -> Option<K> {
    candidates
        .reduce(|best, candidate| {
            if candidate.1 > best.1 {
                candidate
            } else {
                best
            }
        })
        .map(|(logical, _)| logical)
}

fn invalid_circuit(message: impl Into<String>) -> HeraldDecodeError {
    HeraldDecodeError::InvalidCircuit(message.into())
}

fn is_readout(name: &str) -> bool {
    matches!(
        name,
        "M" | "MX" | "MY" | "MZ" | "MR" | "MRX" | "MRY" | "MRZ" | "MPP" | "MXX" | "MYY" | "MZZ"
    )
}

fn record_effects(layout: &CheckedMeasurementLayout) -> Vec<Vec<DemTarget>> {
    let mut result = vec![Vec::new(); layout.num_measurements()];
    for (index, terms) in layout.detector_rows().iter().enumerate() {
        for &record in terms {
            result[record].push(DemTarget::Detector(index));
        }
    }
    for (index, terms) in layout.observable_rows().iter().enumerate() {
        for &record in terms {
            result[record].push(DemTarget::Observable(index));
        }
    }
    result
}

struct PauliLaw {
    arity: usize,
    weights: Vec<f64>,
    herald_probability: Option<f64>,
}

fn pauli_law(name: &str, args: &[f64]) -> Option<PauliLaw> {
    let weights = match name {
        "X_ERROR" => vec![1.0 - args[0], args[0], 0.0, 0.0],
        "Y_ERROR" => vec![1.0 - args[0], 0.0, args[0], 0.0],
        "Z_ERROR" => vec![1.0 - args[0], 0.0, 0.0, args[0]],
        // A common scale cancels in every posterior comparison. Keeping the nonidentity
        // weights undivided avoids rounding a positive subnormal noise rate down to zero.
        "DEPOLARIZE1" => std::iter::once(3.0 * (1.0 - args[0]))
            .chain([args[0]; 3])
            .collect(),
        "DEPOLARIZE2" => std::iter::once(15.0 * (1.0 - args[0]))
            .chain([args[0]; 15])
            .collect(),
        "PAULI_CHANNEL_1" | "PAULI_CHANNEL_2" => {
            std::iter::once((1.0 - args.iter().sum::<f64>()).max(0.0))
                .chain(args.iter().copied())
                .collect()
        }
        "HERALDED_ERASE" => {
            return Some(PauliLaw {
                arity: 1,
                weights: vec![0.25; 4],
                herald_probability: Some(args[0]),
            });
        }
        "HERALDED_PAULI_CHANNEL_1" => {
            let total = args.iter().sum::<f64>();
            return Some(PauliLaw {
                arity: 1,
                weights: args.to_vec(),
                herald_probability: Some(total.min(1.0)),
            });
        }
        _ => return None,
    };
    Some(PauliLaw {
        arity: if weights.len() == 16 { 2 } else { 1 },
        weights,
        herald_probability: None,
    })
}

struct ChannelPlan {
    weights: Vec<f64>,
    probe_start: usize,
    herald: Option<(usize, f64)>,
}

impl ChannelPlan {
    fn resolve(&self, effects: &[PauliEffect], flag_effect: &[DemTarget]) -> Distribution {
        let mut masses = BTreeMap::<_, f64>::new();
        let qubit_count = if self.weights.len() == 16 { 2 } else { 1 };
        for (branch, &probability) in self.weights.iter().enumerate() {
            if probability == 0.0 {
                continue;
            }
            let mut symptoms = flag_effect.to_vec();
            // PAULI_CHANNEL_2 uses II, IX, IY, IZ, XI, ..., ZZ order.
            for target in 0..qubit_count {
                let basis = (branch >> (2 * (qubit_count - target - 1))) & 3;
                if basis != 0 {
                    let probe = self.probe_start + 3 * target + basis - 1;
                    symptoms =
                        ErrorAnalyzer::xor_sorted_targets(&symptoms, &effects[probe].targets);
                }
            }
            *masses.entry(symptoms).or_default() += probability;
        }
        // The branches at this location are disjoint. Group them before taking logs and
        // cancel their common scale, including the probability of an observed herald.
        let largest = masses.values().copied().fold(0.0, f64::max);
        masses
            .into_iter()
            .map(|(symptoms, mass)| {
                let relative = mass / largest;
                let weight = if relative.is_normal() {
                    relative.ln()
                } else {
                    // Avoid rounding away a positive branch when the ratio is subnormal.
                    mass.ln() - largest.ln()
                };
                (symptoms, weight)
            })
            .collect()
    }
}

fn add_probability(channel: &mut Distribution, symptoms: Vec<DemTarget>, probability: f64) {
    if probability > 0.0 {
        add_log_probability(channel, symptoms, probability.ln());
    }
}

fn add_log_probability(channel: &mut Distribution, symptoms: Vec<DemTarget>, log_probability: f64) {
    channel
        .entry(symptoms)
        .and_modify(|existing| {
            let high = existing.max(log_probability);
            let low = existing.min(log_probability);
            *existing = high + (low - high).exp().ln_1p();
        })
        .or_insert(log_probability);
}

fn identity_channel(channel: &Distribution) -> bool {
    channel.len() == 1
        && channel
            .first_key_value()
            .is_some_and(|(key, _)| key.is_empty())
}

fn apply(
    distribution: &mut Distribution,
    channel: &Distribution,
    work: &mut usize,
) -> Result<(), HeraldDecodeError> {
    if !identity_channel(channel) {
        *distribution = convolve(distribution, channel, work)?;
    }
    Ok(())
}

fn convolve(
    left: &Distribution,
    right: &Distribution,
    work: &mut usize,
) -> Result<Distribution, HeraldDecodeError> {
    let mut result = Distribution::new();
    for (left_effect, &left_log_probability) in left {
        for (right_effect, &right_log_probability) in right {
            *work += 1 + left_effect.len() + right_effect.len();
            if *work > MAX_WORK {
                return Err(HeraldDecodeError::WorkLimitExceeded);
            }
            let effect = ErrorAnalyzer::xor_sorted_targets(left_effect, right_effect);
            add_log_probability(
                &mut result,
                effect,
                left_log_probability + right_log_probability,
            );
            if result.len() > MAX_STATES {
                return Err(HeraldDecodeError::WorkLimitExceeded);
            }
        }
    }
    Ok(result)
}
