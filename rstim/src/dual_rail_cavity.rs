//! Circuit-level, native-CZ model of superconducting dual-rail cavities.
//!
//! Each simulator wire is one encoded qubit. Loss traces out its state and leaves
//! a vacuum until an explicit reset or a scheduled replenishment. This is a
//! discrete circuit model of the skipped-gate effect demonstrated by Mehta et al.,
//! [An entangling gate for dual-rail erasure qubits](https://doi.org/10.1038/s41586-026-10822-y).

use std::collections::BTreeSet;

use rand::Rng;

use crate::data_path::{ReferenceSampleMode, build_reference_sample};
use crate::executor::Executor;
use crate::ir::{StimInstr, StimTarget};
use crate::measurement_transform::{CheckedMeasurementLayout, MeasurementTransformLimits};
use crate::validation::validate_circuit;

mod decoder;
pub use decoder::DualRailDecoder;

const MAX_WIRES: usize = 4_096;
const MAX_TRAJECTORY_WORK: usize = 1_000_000;

/// Loss and residual Pauli probabilities for an applied gate on one endpoint.
#[derive(Debug, Clone, Copy, Default)]
pub struct EndpointNoise {
    /// Probability of entering vacuum after the ideal gate.
    pub erasure: f64,
    /// Conditional X, Y, and Z probabilities on a surviving endpoint.
    /// The remaining mass is identity.
    pub pauli: [f64; 3],
}

/// Device probabilities per circuit operation. The default has no noise.
#[derive(Debug, Clone, Copy, Default)]
pub struct DualRailParameters {
    /// Storage erasure per TICK on each present wire, including wires used in the preceding layer.
    pub tick_erasure: f64,
    /// Noise after each applied single-qubit Clifford.
    pub single: EndpointNoise,
    /// Noise at the first endpoint of an applied CZ. CZ target order matters here.
    pub cz_first: EndpointNoise,
    /// Noise at the second endpoint of an applied CZ.
    pub cz_second: EndpointNoise,
    /// Probability of an additional ZZ fault when both endpoints survive an applied CZ.
    pub cz_joint_z: f64,
    /// Probability that a present wire is reported erased by a check.
    pub check_false_positive: f64,
    /// Probability that an erased wire is reported present by a check.
    pub check_false_negative: f64,
}

impl DualRailParameters {
    /// CZ-only circuit model with the rounded endpoint rates used in the paper's
    /// surface-code illustration. Other device mechanisms retain their zero rates.
    pub fn published_cz_profile() -> Self {
        Self {
            cz_first: EndpointNoise {
                erasure: 0.004,
                pauli: [0.000003, 0.0, 0.0004],
            },
            cz_second: EndpointNoise {
                erasure: 0.001,
                pauli: [0.0000005, 0.0, 0.0001],
            },
            cz_joint_z: 0.0001,
            ..Self::default()
        }
    }

    fn validate(self) -> Result<(), String> {
        fn probability(name: &str, value: f64) -> Result<(), String> {
            if (0.0..=1.0).contains(&value) {
                Ok(())
            } else {
                Err(format!("{name} probability must be finite and in [0, 1]"))
            }
        }
        probability("tick erasure", self.tick_erasure)?;
        probability("joint CZ Z", self.cz_joint_z)?;
        probability("check false positive", self.check_false_positive)?;
        probability("check false negative", self.check_false_negative)?;
        for (label, endpoint) in [
            ("single-qubit", self.single),
            ("first CZ endpoint", self.cz_first),
            ("second CZ endpoint", self.cz_second),
        ] {
            probability(label, endpoint.erasure)?;
            for p in endpoint.pauli {
                probability(label, p)?;
            }
            if endpoint.pauli.into_iter().sum::<f64>() > 1.0 {
                return Err(format!("{label} Pauli probabilities sum above one"));
            }
        }
        Ok(())
    }
}

/// A check immediately before an instruction of the flat input schedule.
/// Index `schedule.len()` checks after the last instruction. Checks sharing a
/// boundary run in input order. A reported erasure can trigger a `|0_L>` reset.
#[derive(Debug, Clone, Copy)]
pub struct ErasureCheck {
    pub before_instruction: usize,
    pub qubit: u32,
    pub replenish_on_flag: bool,
}

/// One directly sampled shot. Checks are separate from the Stim measurement record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualRailShot {
    pub measurements: Vec<bool>,
    /// Detector flips relative to the noiseless circuit.
    pub detectors: Vec<bool>,
    /// Observed check flags in the input check schedule's order.
    pub heralds: Vec<bool>,
    /// Joint logical flips relative to the noiseless circuit.
    pub observables: Vec<bool>,
}

#[derive(Clone, Copy)]
enum Kind {
    Keep,
    Tick,
    ExplicitLoss,
    Reset,
    Measure,
    Single,
    Cz,
    PauliNoise(usize),
}

impl Kind {
    fn classify(name: &str) -> Result<Self, String> {
        Ok(match name {
            "DETECTOR" | "OBSERVABLE_INCLUDE" | "QUBIT_COORDS" | "SHIFT_COORDS" | "MPAD"
            | "I_ERROR" | "II_ERROR" => Self::Keep,
            "TICK" => Self::Tick,
            "LOSS" => Self::ExplicitLoss,
            "R" | "RZ" | "RX" | "RY" => Self::Reset,
            "M" | "MZ" | "MX" | "MY" | "MR" | "MRZ" | "MRX" | "MRY" => Self::Measure,
            "I" | "X" | "Y" | "Z" | "H" | "H_XY" | "H_YZ" | "H_NXY" | "H_NXZ" | "H_NYZ" | "S"
            | "S_DAG" | "SQRT_X" | "SQRT_X_DAG" | "SQRT_Y" | "SQRT_Y_DAG" | "SQRT_Z"
            | "SQRT_Z_DAG" | "C_XYZ" | "C_ZYX" | "C_NXYZ" | "C_NZYX" | "C_XNYZ" | "C_XYNZ"
            | "C_ZNYX" | "C_ZYNX" => Self::Single,
            "CZ" | "ZCZ" => Self::Cz,
            "X_ERROR" | "Y_ERROR" | "Z_ERROR" | "DEPOLARIZE1" | "PAULI_CHANNEL_1" => {
                Self::PauliNoise(1)
            }
            "DEPOLARIZE2" | "PAULI_CHANNEL_2" => Self::PauliNoise(2),
            _ => {
                return Err(format!(
                    "{name} is outside the dual-rail native-CZ schedule"
                ));
            }
        })
    }
}

/// Reusable simulator for a flat native-CZ Clifford schedule.
///
/// The model applies the full ideal CZ if both endpoints are present at the
/// start, then runs independent endpoint loss trials. A CZ that starts with
/// either endpoint in vacuum acts as identity on both and incurs no CZ noise.
/// A loss resets the hidden tableau wire to trace it out. The wire then stays
/// in vacuum and readout returns a fair placeholder until physical reset.
/// Additional Pauli noise in the schedule acts only on occupied target groups.
/// Scheduled checks do not occupy measurement-record indices.
pub struct CompiledDualRailCavity {
    parameters: DualRailParameters,
    steps: Vec<(Kind, StimInstr)>,
    checks: Vec<(usize, ErasureCheck)>,
    wires: BTreeSet<usize>,
    layout: CheckedMeasurementLayout,
    reference: Vec<bool>,
}

impl CompiledDualRailCavity {
    pub fn compile(
        schedule: &[StimInstr],
        checks: &[ErasureCheck],
        parameters: DualRailParameters,
    ) -> Result<Self, String> {
        parameters.validate()?;
        if schedule
            .iter()
            .any(|instr| matches!(instr, StimInstr::Repeat { .. }))
        {
            return Err(
                "expand REPEAT blocks before assigning dual-rail check indices".to_string(),
            );
        }
        let scheduled_work = schedule.iter().fold(checks.len(), |work, instr| {
            work.saturating_add(1)
                .saturating_add(instr.args().map_or(0, <[_]>::len))
                // A target can produce an operation, a noise or reset, and a joint fault.
                .saturating_add(3usize.saturating_mul(instr.targets().map_or(0, <[_]>::len)))
        });
        if scheduled_work > MAX_TRAJECTORY_WORK {
            return Err("dual-rail schedule exceeds the trajectory work limit".to_string());
        }
        validate_circuit(schedule)?;
        let mut wires = BTreeSet::new();
        let mut kinds = Vec::with_capacity(schedule.len());
        for instr in schedule {
            let StimInstr::Op { name, targets, .. } = instr else {
                unreachable!("flat schedule");
            };
            let kind = Kind::classify(name)?;
            if !matches!(name.as_str(), "DETECTOR" | "OBSERVABLE_INCLUDE")
                && targets
                    .iter()
                    .any(|target| matches!(target, StimTarget::Rec(_) | StimTarget::Sweep(_)))
            {
                return Err(
                    "record feedback and sweep controls are unsupported in dual-rail schedules"
                        .to_string(),
                );
            }
            if matches!(kind, Kind::Cz) && targets.chunks_exact(2).any(|pair| pair[0] == pair[1]) {
                return Err("CZ endpoints must be distinct".to_string());
            }
            if name != "MPAD" {
                for qubit in targets.iter().filter_map(StimTarget::qubit_index) {
                    if qubit as usize >= MAX_WIRES {
                        return Err(format!(
                            "qubit index {qubit} exceeds the dual-rail tableau limit"
                        ));
                    }
                    wires.insert(qubit as usize);
                }
            }
            kinds.push(kind);
        }
        if parameters.tick_erasure > 0.0 {
            let ticks = kinds
                .iter()
                .filter(|kind| matches!(kind, Kind::Tick))
                .count();
            if scheduled_work.saturating_add(ticks.saturating_mul(wires.len()))
                > MAX_TRAJECTORY_WORK
            {
                return Err("dual-rail storage trials exceed the trajectory work limit".to_string());
            }
        }
        for check in checks {
            if check.before_instruction > schedule.len() || !wires.contains(&(check.qubit as usize))
            {
                return Err(format!(
                    "invalid dual-rail check on qubit {} at boundary {}",
                    check.qubit, check.before_instruction
                ));
            }
        }
        let mut checks: Vec<_> = checks.iter().copied().enumerate().collect();
        checks.sort_by_key(|(_, check)| check.before_instruction);
        let layout = CheckedMeasurementLayout::from_circuit_with_limits(
            schedule,
            MeasurementTransformLimits::default(),
        )
        .map_err(|error| error.to_string())?;
        let reference = build_reference_sample(schedule, ReferenceSampleMode::SimulateNoiseless)?;
        let steps = kinds.into_iter().zip(schedule.iter().cloned()).collect();
        Ok(Self {
            parameters,
            steps,
            checks,
            wires,
            layout,
            reference,
        })
    }

    /// Sample the occupancy and circuit together and fold the original parity annotations.
    pub fn sample(&self, rng: &mut impl Rng) -> Result<DualRailShot, String> {
        let mut trajectory = Trajectory {
            vacant: vec![false; self.wires.last().map_or(0, |q| q + 1)],
            operations: Vec::new(),
        };
        let mut checks = self.checks.iter().peekable();
        let mut heralds = vec![false; self.checks.len()];
        for boundary in 0..=self.steps.len() {
            while let Some((index, check)) =
                checks.next_if(|(_, check)| check.before_instruction == boundary)
            {
                let q = check.qubit as usize;
                let probability = if trajectory.vacant[q] {
                    self.parameters.check_false_negative
                } else {
                    self.parameters.check_false_positive
                };
                let reported = trajectory.vacant[q] ^ bernoulli(probability, rng);
                heralds[*index] = reported;
                if reported && check.replenish_on_flag {
                    trajectory.reset(q, "R");
                }
            }
            if let Some((kind, instr)) = self.steps.get(boundary) {
                trajectory.step(*kind, instr, &self.wires, self.parameters, rng);
            }
        }
        let measurements = Executor::from_instrs(trajectory.operations)?
            .run(rng)?
            .measurements;
        if measurements.len() != self.reference.len() {
            return Err("dual-rail trajectory changed the original measurement count".to_string());
        }
        let fold = |rows: &[Vec<usize>]| {
            rows.iter()
                .map(|row| {
                    row.iter().fold(false, |parity, &index| {
                        parity ^ measurements[index] ^ self.reference[index]
                    })
                })
                .collect()
        };
        Ok(DualRailShot {
            detectors: fold(self.layout.detector_rows()),
            observables: fold(self.layout.observable_rows()),
            heralds,
            measurements,
        })
    }

    /// Fit a joint logical decoder on labeled shots from this schedule and device.
    pub fn fit_decoder(&self, training: &[DualRailShot]) -> Result<DualRailDecoder, String> {
        DualRailDecoder::fit(
            self.layout.num_detectors(),
            self.checks.len(),
            self.layout.num_observables(),
            training,
        )
    }
}

struct Trajectory {
    vacant: Vec<bool>,
    operations: Vec<StimInstr>,
}

impl Trajectory {
    fn emit(&mut self, name: &str, q: usize) {
        self.operations.push(StimInstr::new(
            name,
            Vec::new(),
            vec![StimTarget::Qubit(q as u32)],
        ));
    }

    fn reset(&mut self, q: usize, name: &str) {
        self.vacant[q] = false;
        self.emit(name, q);
    }

    fn erase(&mut self, q: usize, p: f64, rng: &mut impl Rng) {
        if !self.vacant[q] && bernoulli(p, rng) {
            // Resetting and discarding the outcome is a trace over the old cavity state.
            self.emit("R", q);
            self.vacant[q] = true;
        }
    }

    fn endpoint(&mut self, q: usize, noise: EndpointNoise, rng: &mut impl Rng) {
        self.erase(q, noise.erasure, rng);
        if self.vacant[q] || noise.pauli == [0.0; 3] {
            return;
        }
        let draw = rng.r#gen::<f64>();
        let mut cumulative = 0.0;
        for (gate, probability) in ["X", "Y", "Z"].into_iter().zip(noise.pauli) {
            cumulative += probability;
            if draw < cumulative {
                self.emit(gate, q);
                break;
            }
        }
    }

    fn step(
        &mut self,
        kind: Kind,
        instr: &StimInstr,
        wires: &BTreeSet<usize>,
        parameters: DualRailParameters,
        rng: &mut impl Rng,
    ) {
        let name = instr.name().expect("flat operation");
        let targets = instr.targets().expect("flat operation");
        let qubit = |target: &StimTarget| target.qubit_index().expect("validated wire") as usize;
        match kind {
            Kind::Keep => self.operations.push(instr.clone()),
            Kind::Tick if parameters.tick_erasure > 0.0 => {
                for &q in wires {
                    self.erase(q, parameters.tick_erasure, rng);
                }
            }
            Kind::Tick => {}
            Kind::ExplicitLoss => {
                for target in targets {
                    self.erase(qubit(target), instr.args().expect("validated LOSS")[0], rng);
                }
            }
            Kind::Reset => {
                for target in targets {
                    self.vacant[qubit(target)] = false;
                }
                self.operations.push(instr.clone());
            }
            Kind::Single => {
                for target in targets {
                    let q = qubit(target);
                    if !self.vacant[q] {
                        self.emit(name, q);
                        self.endpoint(q, parameters.single, rng);
                    }
                }
            }
            Kind::Cz => {
                for pair in targets.chunks_exact(2) {
                    let (a, b) = (qubit(&pair[0]), qubit(&pair[1]));
                    if self.vacant[a] || self.vacant[b] {
                        continue;
                    }
                    self.operations
                        .push(StimInstr::new("CZ", Vec::new(), pair.to_vec()));
                    self.endpoint(a, parameters.cz_first, rng);
                    self.endpoint(b, parameters.cz_second, rng);
                    if !self.vacant[a] && !self.vacant[b] && bernoulli(parameters.cz_joint_z, rng) {
                        self.emit("Z", a);
                        self.emit("Z", b);
                    }
                }
            }
            Kind::Measure => {
                let args = instr.args().expect("flat operation");
                for target in targets {
                    let q = qubit(target);
                    if self.vacant[q] {
                        let bit = rng.r#gen::<bool>() ^ matches!(target, StimTarget::QubitInv(_));
                        self.operations.push(StimInstr::new(
                            "MPAD",
                            Vec::new(),
                            vec![StimTarget::Qubit(u32::from(bit))],
                        ));
                        if let Some(basis) = match name {
                            "MR" | "MRZ" => Some("R"),
                            "MRX" => Some("RX"),
                            "MRY" => Some("RY"),
                            _ => None,
                        } {
                            self.reset(q, basis);
                        }
                    } else {
                        self.operations.push(StimInstr::new(
                            name,
                            args.to_vec(),
                            vec![target.clone()],
                        ));
                    }
                }
            }
            Kind::PauliNoise(arity) => {
                let args = instr.args().expect("flat operation");
                for group in targets.chunks_exact(arity) {
                    if group.iter().all(|target| !self.vacant[qubit(target)]) {
                        self.operations
                            .push(StimInstr::new(name, args.to_vec(), group.to_vec()));
                    }
                }
            }
        }
    }
}

fn bernoulli(p: f64, rng: &mut impl Rng) -> bool {
    p == 1.0 || (p > 0.0 && rng.r#gen::<f64>() < p)
}
