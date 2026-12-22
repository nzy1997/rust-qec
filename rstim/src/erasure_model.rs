//! Hardware-separated delayed-erasure models and interactive Dual-Rail SWS session.
//!
//! Neutral-atom loss (`LOSS` / `ML` / `MRL`) and superconducting dual-rail SWS
//! (`PostCzLoss` / non-destructive `CHECK` / delayed `I/2` recovery) have
//! distinct physical semantics and are modeled separately via [`ErasureModel`].

use std::collections::{BTreeMap, BTreeSet};

use rand::{Rng, SeedableRng, rngs::StdRng};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::executor::reference_sample;
use crate::ir::{StimInstr, StimTarget};
use crate::parser::parse_lines;
use crate::qp101::{
    DelayedErasureExtension, Qp101Annotation, Qp101AnnotationStyle, Qp101Display, Qp101Document,
    Qp101Operation, Qp101TargetRef, attach_delayed_erasure_extension,
};
use crate::qp101_svg::{SvgVisibility, render_svg_with_visibility};
use crate::sample_trace::{
    BacktrackWindow, ErasureSpan, ErasureSpanPhase, FeedbackLink, TraceVisibility,
};
use crate::sim::tableau::StabilizerState;

/// Target physical state restored after an erasure recovery event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryTarget {
    /// Fresh computational basis state `|0>` (e.g., neutral-atom reload / reset).
    ResetZero,
    /// Maximally mixed state `I/2` (e.g., dual-rail cavity re-preparation).
    MaximallyMixed,
}

/// Physical behavior when a two-qubit gate touches at least one erased qubit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SkippedTwoQubitPolicy {
    /// Ideal gate is skipped cleanly with no backaction on the live partner (e.g. neutral-atom).
    CleanSkip,
    /// Ideal gate is skipped, and a lone live partner suffers marginal noise (SWS skip model).
    MarginalPartnerNoise { partner_z_rate: f64 },
    /// Gu et al. (arXiv:2408.00829 Sec. III A): baseline Clifford gate remains and every 2Q gate
    /// touching an erased qubit injects full depolarizing `I/2` (50% X + 50% Z) onto the live partner.
    DepolarizingSpread,
}

/// Platform contract distinguishing hardware erasure error models.
pub trait ErasureModel {
    fn platform_id(&self) -> &'static str;
    fn defect_kind(&self) -> &'static str;
    fn defect_label(&self) -> &'static str;
    fn recovery_target(&self) -> RecoveryTarget;
    fn skipped_two_qubit_policy(&self) -> SkippedTwoQubitPolicy;
}

/// Neutral-atom loss model backing `LOSS` / `ML` / `MRL` in `rstim::executor`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NeutralAtomLossModel;

impl ErasureModel for NeutralAtomLossModel {
    fn platform_id(&self) -> &'static str {
        "neutral_atom"
    }

    fn defect_kind(&self) -> &'static str {
        "atom_loss"
    }

    fn defect_label(&self) -> &'static str {
        "atom lost"
    }

    fn recovery_target(&self) -> RecoveryTarget {
        RecoveryTarget::ResetZero
    }

    fn skipped_two_qubit_policy(&self) -> SkippedTwoQubitPolicy {
        SkippedTwoQubitPolicy::CleanSkip
    }
}

/// Placement policy for non-destructive dual-rail erasure checks (`CHECK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DualRailCheckPolicy {
    #[default]
    Round,
    Twice,
    Gate,
    Readout,
}

impl DualRailCheckPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::Twice => "twice",
            Self::Gate => "gate",
            Self::Readout => "readout",
        }
    }
}

/// Declarative hardware error profile for superconducting Dual-Rail / Dual-Cavity SWS.
/// Single-qubit erasure channel (`ERASURE1(p)`): moves a live qubit into the erasure state with probability `prob`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Erasure1Channel {
    pub prob: f64,
}

impl Erasure1Channel {
    pub fn new(prob: f64) -> Result<Self, String> {
        let ch = Self { prob };
        ch.validate()?;
        Ok(ch)
    }

    pub fn validate(&self) -> Result<(), String> {
        if !self.prob.is_finite() || !(0.0..=1.0).contains(&self.prob) {
            return Err(format!("erasure1 prob must be in [0, 1], got {}", self.prob));
        }
        Ok(())
    }

    pub fn sample(&self, rng: &mut impl Rng) -> DualRailOutcome {
        if self.prob > 0.0 && rng.r#gen::<f64>() < self.prob {
            DualRailOutcome::SingleLoss
        } else {
            DualRailOutcome::None
        }
    }
}

/// Two-qubit joint erasure channel (`ERASURE2(p_ctrl, p_targ, p_both)`):
/// supports independent two-cavity decay (`from_independent`), mutually exclusive first-order SWS (`p_both = 0`),
/// and correlated coupler-induced simultaneous two-qubit erasure (`p_both > 0`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Erasure2Channel {
    pub p_ctrl: f64,
    pub p_targ: f64,
    pub p_both: f64,
}

impl Erasure2Channel {
    pub fn new(p_ctrl: f64, p_targ: f64, p_both: f64) -> Result<Self, String> {
        let ch = Self {
            p_ctrl,
            p_targ,
            p_both,
        };
        ch.validate()?;
        Ok(ch)
    }

    /// Construct from independent single-endpoint erasure probabilities `p0` and `p1`.
    pub fn from_independent(p0: f64, p1: f64) -> Result<Self, String> {
        if !p0.is_finite() || !(0.0..=1.0).contains(&p0) {
            return Err(format!("p0 must be in [0, 1], got {p0}"));
        }
        if !p1.is_finite() || !(0.0..=1.0).contains(&p1) {
            return Err(format!("p1 must be in [0, 1], got {p1}"));
        }
        Self::new(p0 * (1.0 - p1), (1.0 - p0) * p1, p0 * p1)
    }

    pub fn validate(&self) -> Result<(), String> {
        for (name, val) in [
            ("control_loss", self.p_ctrl),
            ("target_loss", self.p_targ),
            ("both_loss", self.p_both),
        ] {
            if !val.is_finite() || !(0.0..=1.0).contains(&val) {
                return Err(format!("{name} must be in [0, 1], got {val}"));
            }
        }
        if self.p_ctrl + self.p_targ + self.p_both > 1.0 + 1e-12 {
            return Err(
                "control_loss + target_loss + both_loss must not exceed 1.0".to_string(),
            );
        }
        Ok(())
    }

    pub fn sample(&self, rng: &mut impl Rng) -> DualRailOutcome {
        let total = self.p_ctrl + self.p_targ + self.p_both;
        if total <= 0.0 {
            return DualRailOutcome::None;
        }
        let draw = rng.r#gen::<f64>();
        if draw < self.p_ctrl {
            DualRailOutcome::ControlLoss
        } else if draw < self.p_ctrl + self.p_targ {
            DualRailOutcome::TargetLoss
        } else if draw < total {
            DualRailOutcome::BothLoss
        } else {
            DualRailOutcome::None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualRailSwsProfile {
    #[serde(default)]
    pub check_policy: DualRailCheckPolicy,
    #[serde(default = "default_cz_loss")]
    pub control_loss: f64,
    #[serde(default = "default_cz_loss")]
    pub target_loss: f64,
    #[serde(default = "default_both_loss")]
    pub both_loss: f64,
    #[serde(default = "default_idle_loss")]
    pub idle_loss: f64,
    #[serde(default = "default_true")]
    pub partner_noise: bool,
    #[serde(default = "default_partner_z")]
    pub partner_z_rate: f64,
    #[serde(default = "default_check_fp")]
    pub check_fp: f64,
    #[serde(default = "default_check_fn")]
    pub check_fn: f64,
    #[serde(default)]
    pub check_dephasing: f64,
    #[serde(default = "default_true")]
    pub replace_on_report: bool,
    #[serde(default)]
    pub feedback_delay_ticks: usize,
    #[serde(default)]
    pub reset_failure: f64,
    #[serde(default)]
    pub readout_bit_flip: f64,
    #[serde(default)]
    pub readout_fp: f64,
    #[serde(default)]
    pub readout_fn: f64,
}

fn default_cz_loss() -> f64 {
    0.015
}
fn default_both_loss() -> f64 {
    0.005
}
fn default_idle_loss() -> f64 {
    0.008
}
fn default_partner_z() -> f64 {
    0.25
}
fn default_check_fp() -> f64 {
    0.005
}
fn default_check_fn() -> f64 {
    0.05
}
fn default_true() -> bool {
    true
}

impl Default for DualRailSwsProfile {
    fn default() -> Self {
        Self {
            check_policy: DualRailCheckPolicy::Round,
            control_loss: default_cz_loss(),
            target_loss: default_cz_loss(),
            both_loss: default_both_loss(),
            idle_loss: default_idle_loss(),
            partner_noise: true,
            partner_z_rate: default_partner_z(),
            check_fp: default_check_fp(),
            check_fn: default_check_fn(),
            check_dephasing: 0.0,
            replace_on_report: true,
            feedback_delay_ticks: 0,
            reset_failure: 0.0,
            readout_bit_flip: 0.0,
            readout_fp: 0.0,
            readout_fn: 0.0,
        }
    }
}

impl DualRailSwsProfile {
    pub fn erasure1_channel(&self) -> Erasure1Channel {
        Erasure1Channel {
            prob: self.idle_loss,
        }
    }

    pub fn erasure2_channel(&self) -> Erasure2Channel {
        Erasure2Channel {
            p_ctrl: self.control_loss,
            p_targ: self.target_loss,
            p_both: self.both_loss,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        self.erasure1_channel().validate()?;
        self.erasure2_channel().validate()?;
        let probs = [
            ("partner_z_rate", self.partner_z_rate),
            ("check_fp", self.check_fp),
            ("check_fn", self.check_fn),
            ("check_dephasing", self.check_dephasing),
            ("reset_failure", self.reset_failure),
            ("readout_bit_flip", self.readout_bit_flip),
            ("readout_fp", self.readout_fp),
            ("readout_fn", self.readout_fn),
        ];
        for (name, val) in probs {
            if !val.is_finite() || !(0.0..=1.0).contains(&val) {
                return Err(format!("{name} must be in [0, 1], got {val}"));
            }
        }
        if self.readout_bit_flip + self.readout_fp > 1.0 {
            return Err("readout_bit_flip + readout_fp must not exceed 1.0".to_string());
        }
        Ok(())
    }

    pub fn model_label(&self) -> String {
        format!(
            "Gu Dual-Rail ({}, delay={}t)",
            self.check_policy.as_str(),
            self.feedback_delay_ticks,
        )
    }
}

/// Superconducting Dual-Rail hardware erasure model (Gu et al., arXiv:2408.00829 Sec. III A).
#[derive(Debug, Clone, PartialEq)]
pub struct DualRailSwsModel {
    pub profile: DualRailSwsProfile,
}

impl DualRailSwsModel {
    pub fn new(profile: DualRailSwsProfile) -> Result<Self, String> {
        profile.validate()?;
        Ok(Self { profile })
    }
}

impl ErasureModel for DualRailSwsModel {
    fn platform_id(&self) -> &'static str {
        "dual_rail_gu"
    }

    fn defect_kind(&self) -> &'static str {
        "dual_rail_vacuum"
    }

    fn defect_label(&self) -> &'static str {
        "vacuum |00>"
    }

    fn recovery_target(&self) -> RecoveryTarget {
        RecoveryTarget::MaximallyMixed
    }

    fn skipped_two_qubit_policy(&self) -> SkippedTwoQubitPolicy {
        SkippedTwoQubitPolicy::DepolarizingSpread
    }
}

/// Interactive fault-injection outcomes for Dual-Rail SWS sites (erasure, check, and Pauli).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DualRailOutcome {
    None,
    SingleLoss,
    ControlLoss,
    TargetLoss,
    BothLoss,
    Flag,
    Clean,
    // 1-qubit Pauli outcomes (DEPOLARIZE1)
    X,
    Y,
    Z,
    // 2-qubit Pauli outcomes (DEPOLARIZE2)
    Ix,
    Iy,
    Iz,
    Xi,
    Xx,
    Xy,
    Xz,
    Yi,
    Yx,
    Yy,
    Yz,
    Zi,
    Zx,
    Zy,
    Zz,
}

impl DualRailOutcome {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "none" | "i" | "ii" | "identity" => Ok(Self::None),
            "single_loss" | "lost" | "erased" | "erasure" | "e1" => Ok(Self::SingleLoss),
            "control_loss" | "ctrl" | "control" => Ok(Self::ControlLoss),
            "target_loss" | "targ" | "target" => Ok(Self::TargetLoss),
            "both_loss" | "both" | "joint" | "ctrl_targ" => Ok(Self::BothLoss),
            "flag" | "positive" | "report" => Ok(Self::Flag),
            "clean" | "negative" | "no_flag" => Ok(Self::Clean),
            "x" => Ok(Self::X),
            "y" => Ok(Self::Y),
            "z" => Ok(Self::Z),
            "ix" => Ok(Self::Ix),
            "iy" => Ok(Self::Iy),
            "iz" => Ok(Self::Iz),
            "xi" => Ok(Self::Xi),
            "xx" => Ok(Self::Xx),
            "xy" => Ok(Self::Xy),
            "xz" => Ok(Self::Xz),
            "yi" => Ok(Self::Yi),
            "yx" => Ok(Self::Yx),
            "yy" => Ok(Self::Yy),
            "yz" => Ok(Self::Yz),
            "zi" => Ok(Self::Zi),
            "zx" => Ok(Self::Zx),
            "zy" => Ok(Self::Zy),
            "zz" => Ok(Self::Zz),
            other => Err(format!("unknown dual-rail outcome {other:?}")),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::SingleLoss => "Lost -> |00>",
            Self::ControlLoss => "Ctrl -> |00>",
            Self::TargetLoss => "Targ -> |00>",
            Self::BothLoss => "Both -> |00>",
            Self::Flag => "Force FLAG",
            Self::Clean => "Force Clean",
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Ix => "IX",
            Self::Iy => "IY",
            Self::Iz => "IZ",
            Self::Xi => "XI",
            Self::Xx => "XX",
            Self::Xy => "XY",
            Self::Xz => "XZ",
            Self::Yi => "YI",
            Self::Yx => "YX",
            Self::Yy => "YY",
            Self::Yz => "YZ",
            Self::Zi => "ZI",
            Self::Zx => "ZX",
            Self::Zy => "ZY",
            Self::Zz => "ZZ",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::SingleLoss => "single_loss",
            Self::ControlLoss => "control_loss",
            Self::TargetLoss => "target_loss",
            Self::BothLoss => "both_loss",
            Self::Flag => "flag",
            Self::Clean => "clean",
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
            Self::Ix => "ix",
            Self::Iy => "iy",
            Self::Iz => "iz",
            Self::Xi => "xi",
            Self::Xx => "xx",
            Self::Xy => "xy",
            Self::Xz => "xz",
            Self::Yi => "yi",
            Self::Yx => "yx",
            Self::Yy => "yy",
            Self::Yz => "yz",
            Self::Zi => "zi",
            Self::Zx => "zx",
            Self::Zy => "zy",
            Self::Zz => "zz",
        }
    }

    pub fn is_pauli_1q(self) -> bool {
        matches!(self, Self::None | Self::X | Self::Y | Self::Z)
    }

    pub fn is_pauli_2q(self) -> bool {
        matches!(
            self,
            Self::None
                | Self::Ix
                | Self::Iy
                | Self::Iz
                | Self::Xi
                | Self::Xx
                | Self::Xy
                | Self::Xz
                | Self::Yi
                | Self::Yx
                | Self::Yy
                | Self::Yz
                | Self::Zi
                | Self::Zx
                | Self::Zy
                | Self::Zz
        )
    }

    fn pauli_pair_chars(self) -> (char, char) {
        match self {
            Self::Ix => ('I', 'X'),
            Self::Iy => ('I', 'Y'),
            Self::Iz => ('I', 'Z'),
            Self::Xi => ('X', 'I'),
            Self::Xx => ('X', 'X'),
            Self::Xy => ('X', 'Y'),
            Self::Xz => ('X', 'Z'),
            Self::Yi => ('Y', 'I'),
            Self::Yx => ('Y', 'X'),
            Self::Yy => ('Y', 'Y'),
            Self::Yz => ('Y', 'Z'),
            Self::Zi => ('Z', 'I'),
            Self::Zx => ('Z', 'X'),
            Self::Zy => ('Z', 'Y'),
            Self::Zz => ('Z', 'Z'),
            _ => ('I', 'I'),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DualRailSiteKind {
    Erasure1,
    Erasure2,
    GuSpread,
    Check,
    Depolarize1,
    Depolarize2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualRailInteractiveEvent {
    pub id: String,
    pub kind: DualRailSiteKind,
    pub qubits: Vec<u32>,
    pub tick: usize,
    pub base_outcome: DualRailOutcome,
    pub override_outcome: Option<DualRailOutcome>,
    pub effective_outcome: DualRailOutcome,
    pub allowed_outcomes: Vec<DualRailOutcome>,
    pub classification: Option<String>,
    pub applicable: bool,
    pub span_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DualRailDetectorState {
    pub id: String,
    pub index: usize,
    pub flipped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DualRailObservableState {
    pub id: String,
    pub index: usize,
    pub flipped: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DualRailViewSnapshot {
    pub format_version: String,
    pub revision: u64,
    pub base_sampled: bool,
    pub seed: u64,
    pub visibility: String,
    pub svg: String,
    pub num_qubits: usize,
    pub platform: String,
    pub model_label: String,
    pub profile: DualRailSwsProfile,
    pub events: Vec<DualRailInteractiveEvent>,
    pub spans: Vec<ErasureSpan>,
    pub backtrack_windows: Vec<BacktrackWindow>,
    pub feedback_links: Vec<FeedbackLink>,
    pub detectors: Vec<DualRailDetectorState>,
    pub observables: Vec<DualRailObservableState>,
    pub skipped_gate_count: usize,
    pub spread_gate_count: usize,
    pub can_undo: bool,
    pub can_redo: bool,
    pub source_sha256: String,
}

#[derive(Debug, Clone)]
enum ScheduledStep {
    Tick,
    Gate {
        name: String,
        qubits: Vec<usize>,
        inverted: Vec<bool>,
        spread_event_id: Option<String>,
        tick: usize,
    },
    Depolarize1 {
        qubits: Vec<usize>,
        event_ids: Vec<String>,
        prob: f64,
        tick: usize,
    },
    Depolarize2 {
        event_id: String,
        a: usize,
        b: usize,
        prob: f64,
        tick: usize,
    },
    Erasure1 {
        qubits: Vec<usize>,
        event_ids: Vec<String>,
        tick: usize,
    },
    Erasure2 {
        event_id: String,
        control: usize,
        target: usize,
        tick: usize,
    },
    Check {
        qubits: Vec<usize>,
        event_ids: Vec<String>,
        tick: usize,
    },
    Detector {
        coords: Vec<f64>,
        rec_offsets: Vec<i32>,
    },
    ObservableInclude {
        index: u32,
        rec_offsets: Vec<i32>,
    },
}

#[derive(Debug, Clone)]
struct UndoEntry {
    event_id: String,
    before: Option<DualRailOutcome>,
    after: Option<DualRailOutcome>,
}

/// Interactive single-shot Dual-Rail SWS session for CLI, Rust, and WASM browser lab.
pub struct DualRailSwsSession {
    source: String,
    source_sha256: String,
    num_qubits: usize,
    flat_instrs: Vec<StimInstr>,
    reference_meas: Vec<bool>,
    profile: DualRailSwsProfile,
    schedule: Vec<ScheduledStep>,
    base_sampled: bool,
    seed: u64,
    visibility: SvgVisibility,
    overrides: BTreeMap<String, DualRailOutcome>,
    undo: Vec<UndoEntry>,
    redo: Vec<UndoEntry>,
    revision: u64,
}

impl DualRailSwsSession {
    pub fn open(
        source: &str,
        profile: DualRailSwsProfile,
        seed: u64,
    ) -> Result<Self, String> {
        profile.validate()?;
        let parsed = parse_lines(source)?;
        let flat_instrs = flatten_instructions(&parsed);
        let num_qubits = crate::stats::num_qubits(&flat_instrs);
        if num_qubits == 0 {
            return Err("circuit must reference at least one qubit".to_string());
        }
        let reference_meas = reference_sample(&flat_instrs)?;
        let schedule = build_dual_rail_schedule(&flat_instrs, num_qubits, profile.check_policy)?;
        let digest: [u8; 32] = Sha256::digest(source.as_bytes()).into();
        let source_sha256 = hex_bytes(&digest);
        Ok(Self {
            source: source.to_string(),
            source_sha256,
            num_qubits,
            flat_instrs,
            reference_meas,
            profile,
            schedule,
            base_sampled: false,
            seed,
            visibility: SvgVisibility::Private,
            overrides: BTreeMap::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            revision: 0,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn profile(&self) -> &DualRailSwsProfile {
        &self.profile
    }

    pub fn set_profile(&mut self, profile: DualRailSwsProfile) -> Result<(), String> {
        profile.validate()?;
        let policy_changed = profile.check_policy != self.profile.check_policy;
        self.profile = profile;
        if policy_changed {
            self.schedule = build_dual_rail_schedule(
                &self.flat_instrs,
                self.num_qubits,
                self.profile.check_policy,
            )?;
            // Preserve user-injected erasure/Pauli/spread overrides across check-policy switches
            // so switching round <-> twice <-> readout immediately shows how the check schedule
            // handles the same fault; drop check-site overrides whose positions changed.
            let kept: BTreeMap<String, DualRailOutcome> = self
                .overrides
                .iter()
                .filter(|(id, _)| {
                    matches!(
                        self.find_site_kind(id),
                        Some(
                            DualRailSiteKind::Depolarize1
                                | DualRailSiteKind::Depolarize2
                                | DualRailSiteKind::GuSpread
                                | DualRailSiteKind::Erasure1
                                | DualRailSiteKind::Erasure2
                        )
                    )
                })
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            self.overrides = kept;
            self.undo.clear();
            self.redo.clear();
        }
        self.revision += 1;
        Ok(())
    }

    pub fn set_visibility(&mut self, visibility: SvgVisibility) {
        self.visibility = visibility;
    }

    pub fn sample(&mut self, seed: u64) {
        self.base_sampled = true;
        self.seed = seed;
        self.overrides.clear();
        self.undo.clear();
        self.redo.clear();
        self.revision += 1;
    }

    pub fn clear(&mut self, seed: u64) {
        self.base_sampled = false;
        self.seed = seed;
        self.overrides.clear();
        self.undo.clear();
        self.redo.clear();
        self.revision += 1;
    }

    pub fn set_override(&mut self, event_id: &str, outcome: DualRailOutcome) -> Result<(), String> {
        let kind = self.find_site_kind(event_id).ok_or_else(|| {
            format!("unknown dual-rail interactive site {event_id:?}")
        })?;
        validate_outcome_for_kind(kind, outcome)?;
        let before = self.overrides.insert(event_id.to_string(), outcome);
        self.undo.push(UndoEntry {
            event_id: event_id.to_string(),
            before,
            after: Some(outcome),
        });
        self.redo.clear();
        self.revision += 1;
        Ok(())
    }

    pub fn restore_override(&mut self, event_id: &str) -> Result<(), String> {
        if self.find_site_kind(event_id).is_none() {
            return Err(format!("unknown dual-rail interactive site {event_id:?}"));
        }
        let before = self.overrides.remove(event_id);
        if before.is_some() {
            self.undo.push(UndoEntry {
                event_id: event_id.to_string(),
                before,
                after: None,
            });
            self.redo.clear();
            self.revision += 1;
        }
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let Some(entry) = self.undo.pop() else {
            return false;
        };
        match entry.before {
            Some(prev) => {
                self.overrides.insert(entry.event_id.clone(), prev);
            }
            None => {
                self.overrides.remove(&entry.event_id);
            }
        }
        self.redo.push(entry);
        self.revision += 1;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(entry) = self.redo.pop() else {
            return false;
        };
        match entry.after {
            Some(next) => {
                self.overrides.insert(entry.event_id.clone(), next);
            }
            None => {
                self.overrides.remove(&entry.event_id);
            }
        }
        self.undo.push(entry);
        self.revision += 1;
        true
    }

    fn find_site_kind(&self, event_id: &str) -> Option<DualRailSiteKind> {
        for step in &self.schedule {
            match step {
                ScheduledStep::Depolarize1 { event_ids, .. }
                    if event_ids.iter().any(|id| id == event_id) =>
                {
                    return Some(DualRailSiteKind::Depolarize1);
                }
                ScheduledStep::Depolarize2 { event_id: id, .. } if id == event_id => {
                    return Some(DualRailSiteKind::Depolarize2);
                }
                ScheduledStep::Gate {
                    spread_event_id: Some(id),
                    ..
                } if id == event_id => {
                    return Some(DualRailSiteKind::GuSpread);
                }
                ScheduledStep::Erasure1 { event_ids, .. }
                    if event_ids.iter().any(|id| id == event_id) =>
                {
                    return Some(DualRailSiteKind::Erasure1);
                }
                ScheduledStep::Erasure2 { event_id: id, .. } if id == event_id => {
                    return Some(DualRailSiteKind::Erasure2);
                }
                ScheduledStep::Check { event_ids, .. }
                    if event_ids.iter().any(|id| id == event_id) =>
                {
                    return Some(DualRailSiteKind::Check);
                }
                _ => {}
            }
        }
        None
    }

    /// Execute the scheduled Dual-Rail SWS trajectory and return the full interactive snapshot.
    pub fn view_snapshot(&self) -> Result<DualRailViewSnapshot, String> {
        let (doc, meta) = self.execute_and_export()?;
        let svg = render_svg_with_visibility(&doc, self.visibility)?;
        Ok(DualRailViewSnapshot {
            format_version: "rstim-dual-rail-view-v1".to_string(),
            revision: self.revision,
            base_sampled: self.base_sampled,
            seed: self.seed,
            visibility: match self.visibility {
                SvgVisibility::Private => "private".to_string(),
                SvgVisibility::Public => "public".to_string(),
            },
            svg,
            num_qubits: self.num_qubits,
            platform: "dual_rail_gu".to_string(),
            model_label: self.profile.model_label(),
            profile: self.profile.clone(),
            events: meta.events,
            spans: meta.spans,
            backtrack_windows: meta.backtrack_windows,
            feedback_links: meta.feedback_links,
            detectors: meta.detectors,
            observables: meta.observables,
            skipped_gate_count: meta.skipped_gate_count,
            spread_gate_count: meta.spread_gate_count,
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
            source_sha256: self.source_sha256.clone(),
        })
    }

    /// Export the current shot as a schema-valid QP101-ZY 1.0 document.
    pub fn export_qp101(&self) -> Result<Qp101Document, String> {
        let (doc, _) = self.execute_and_export()?;
        Ok(doc)
    }

    fn execute_and_export(&self) -> Result<(Qp101Document, ExecutionMeta), String> {
        let env_qubit = self.num_qubits;
        let mut state = StabilizerState::new(self.num_qubits + 1);
        let mut leaked = vec![false; self.num_qubits];
        let mut pending_recovery: BTreeMap<usize, PendingRecoveryEntry> = BTreeMap::new();
        let mut active_span: Vec<Option<usize>> = vec![None; self.num_qubits];
        let mut last_public_clear_op: Vec<Option<Vec<usize>>> = vec![None; self.num_qubits];
        let mut first_op_on_qubit: Vec<Option<Vec<usize>>> = vec![None; self.num_qubits];

        let mut measurements: Vec<bool> = Vec::new();
        let mut operations: Vec<Qp101Operation> = Vec::new();
        let mut spans: Vec<ErasureSpan> = Vec::new();
        let mut backtrack_windows: Vec<BacktrackWindow> = Vec::new();
        let mut feedback_links: Vec<FeedbackLink> = Vec::new();
        let mut events: Vec<DualRailInteractiveEvent> = Vec::new();
        let mut detectors: Vec<DualRailDetectorState> = Vec::new();
        let mut observables: Vec<DualRailObservableState> = Vec::new();
        let skipped_gate_count = 0usize;
        let mut spread_gate_count = 0usize;

        for (step_idx, step) in self.schedule.iter().enumerate() {
            // Check for due delayed recoveries at this step's tick
            let current_tick = match step {
                ScheduledStep::Gate { tick, .. }
                | ScheduledStep::Depolarize1 { tick, .. }
                | ScheduledStep::Depolarize2 { tick, .. }
                | ScheduledStep::Erasure1 { tick, .. }
                | ScheduledStep::Erasure2 { tick, .. }
                | ScheduledStep::Check { tick, .. } => Some(*tick),
                _ => None,
            };
            if let Some(tick) = current_tick
                && !pending_recovery.is_empty()
            {
                let due: Vec<usize> = pending_recovery
                    .iter()
                    .filter(|(_, entry)| entry.due_tick <= tick)
                    .map(|(&q, _)| q)
                    .collect();
                if !due.is_empty() {
                    let mut recovered = Vec::new();
                    let mut entries = Vec::new();
                    for q in due {
                        if let Some(entry) = pending_recovery.remove(&q) {
                            let mut rng = step_rng(self.seed, "recovery", step_idx, q);
                            let failed = self.base_sampled
                                && self.profile.reset_failure > 0.0
                                && rng.r#gen::<f64>() < self.profile.reset_failure;
                            if !failed {
                                reprepare_mixed(&mut state, q, env_qubit, &mut rng);
                                leaked[q] = false;
                                recovered.push(q);
                                entries.push(entry);
                            }
                        }
                    }
                    if !recovered.is_empty() {
                        let op_idx = operations.len();
                        let mut rec_annos = Vec::new();
                        for (slot, (&q, entry)) in recovered.iter().zip(entries.iter()).enumerate() {
                            note_first_op(&mut first_op_on_qubit, q, op_idx);
                            let closed_span = close_span_in(
                                &mut active_span,
                                &mut spans,
                                q,
                                op_idx,
                                "reprepare_mixed",
                            );
                            let span_link = closed_span.or_else(|| entry.span_id.clone());
                            let link_id = format!("fb{}", feedback_links.len());
                            feedback_links.push(FeedbackLink {
                                id: link_id,
                                qubit: q as u32,
                                check_op_path: entry.check_op_path.clone(),
                                check_repeat_iterations: Vec::new(),
                                recovery_op_path: vec![op_idx],
                                recovery_repeat_iterations: Vec::new(),
                                is_false_positive: entry.was_fp,
                                delay_ticks: self.profile.feedback_delay_ticks,
                                span_id: span_link.clone(),
                                label: if entry.was_fp {
                                    Some("FP->I/2".to_string())
                                } else if self.profile.feedback_delay_ticks > 0 {
                                    Some(format!("+{}t", self.profile.feedback_delay_ticks))
                                } else {
                                    None
                                },
                            });
                            rec_annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![slot],
                                label: Some(if entry.was_fp {
                                    "FP->I/2!".to_string()
                                } else {
                                    "reset I/2".to_string()
                                }),
                                text: None,
                                style: Some(Qp101AnnotationStyle {
                                    preset: Some(if entry.was_fp { "danger" } else { "info" }.to_string()),
                                    color: Some(if entry.was_fp { "#d97706" } else { "#7c3aed" }.to_string()),
                                    highlight: Some(true),
                                }),
                                tags: vec!["sample-trace".to_string()],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "recovery",
                                    "visibility": if entry.was_fp { "private" } else { "public" },
                                    "public_label": "reset I/2",
                                    "span_id": span_link,
                                })),
                            });
                            last_public_clear_op[q] = Some(vec![op_idx]);
                        }
                        operations.push(Qp101Operation::Gate {
                            gate: "REPREPARE".to_string(),
                            targets: recovered.iter().map(|&q| q as u32).collect(),
                            controls: Vec::new(),
                            control_configs: None,
                            params: Vec::new(),
                            raw_targets: None,
                            display: Some(Qp101Display {
                                label: Some("I/2".to_string()),
                            }),
                            tags: Vec::new(),
                            annotations: rec_annos,
                        });
                    }
                }
            }

            match step {
                ScheduledStep::Tick => {
                    if !matches!(operations.last(), Some(Qp101Operation::Tick { .. })) {
                        operations.push(Qp101Operation::Tick {
                            annotations: Vec::new(),
                        });
                    }
                }
                ScheduledStep::Gate {
                    name,
                    qubits,
                    inverted,
                    spread_event_id,
                    tick,
                } => {
                    let op_idx = operations.len();
                    for &q in qubits {
                        note_first_op(&mut first_op_on_qubit, q, op_idx);
                    }
                    let mut annos: Vec<Qp101Annotation> = Vec::new();
                    match name.as_str() {
                        "R" | "RZ" | "RX" | "RY" => {
                            for &q in qubits {
                                let mut rng = step_rng(self.seed, "reset", step_idx, q);
                                match name.as_str() {
                                    "RX" => state.reset_x(q, &mut rng),
                                    "RY" => state.reset_y(q, &mut rng),
                                    _ => state.reset_z(q, &mut rng),
                                }
                                leaked[q] = false;
                                pending_recovery.remove(&q);
                                close_span_in(&mut active_span, &mut spans, q, op_idx, "reset_0");
                                last_public_clear_op[q] = Some(vec![op_idx]);
                            }
                        }
                        "H" | "X" | "Y" | "Z" | "S" | "S_DAG" => {
                            // Gu et al. Option A: baseline Clifford gate remains; an erased qubit
                            // is overwritten with I/2 upon CHECK recovery or random readout at M.
                            for &q in qubits {
                                apply_1q_gate(&mut state, name, q);
                            }
                        }
                        "CZ" | "CX" => {
                            let a = qubits[0];
                            let b = qubits[1];
                            // Gu et al. Sec. III A (Option A): baseline Clifford 2Q gate remains,
                            // and any erased endpoint injects full depolarizing I/2 (50% X + 50% Z)
                            // onto the surviving live partner!
                            if name == "CZ" {
                                state.cz(a, b);
                            } else {
                                state.cx(a, b);
                            }
                            if leaked[a] ^ leaked[b] {
                                spread_gate_count += 1;
                                let (erased_slot, erased_q, live_slot, live_q) = if leaked[a] {
                                    (0usize, a, 1usize, b)
                                } else {
                                    (1usize, b, 0usize, a)
                                };
                                let cause_span = active_span_id(&active_span, &spans, erased_q);
                                let mut rng = step_rng(self.seed, "gu_spread", step_idx, live_q);
                                let base_outcome = sample_full_depol1(&mut rng);
                                let override_outcome = spread_event_id
                                    .as_deref()
                                    .and_then(|eid| self.overrides.get(eid).copied());
                                let effective = override_outcome.unwrap_or(base_outcome);
                                let pauli_ch = match effective {
                                    DualRailOutcome::X => 'X',
                                    DualRailOutcome::Y => 'Y',
                                    DualRailOutcome::Z => 'Z',
                                    _ => 'I',
                                };
                                apply_pauli_char(&mut state, pauli_ch, live_q);
                                if let Some(eid) = spread_event_id.as_ref() {
                                    annos.push(Qp101Annotation {
                                        kind: "interactive_target".to_string(),
                                        target_slots: vec![0, 1],
                                        label: Some(eid.clone()),
                                        text: None,
                                        style: None,
                                        tags: vec!["interactive-target".to_string()],
                                        context: None,
                                    });
                                    events.push(DualRailInteractiveEvent {
                                        id: eid.clone(),
                                        kind: DualRailSiteKind::GuSpread,
                                        qubits: vec![erased_q as u32, live_q as u32],
                                        tick: *tick,
                                        base_outcome,
                                        override_outcome,
                                        effective_outcome: effective,
                                        allowed_outcomes: vec![
                                            DualRailOutcome::None,
                                            DualRailOutcome::X,
                                            DualRailOutcome::Y,
                                            DualRailOutcome::Z,
                                        ],
                                        classification: Some("depolarizing_spread_i_over_2".to_string()),
                                        applicable: true,
                                        span_id: cause_span.clone(),
                                    });
                                }
                                annos.push(Qp101Annotation {
                                    kind: "marker".to_string(),
                                    target_slots: vec![live_slot],
                                    label: Some(format!("I/2->{pauli_ch}")),
                                    text: None,
                                    style: Some(Qp101AnnotationStyle {
                                        preset: Some("danger".to_string()),
                                        color: Some("#c2410c".to_string()),
                                        highlight: Some(true),
                                    }),
                                    tags: vec![
                                        "sample-trace".to_string(),
                                        "gate-effect".to_string(),
                                        "erasure_spread".to_string(),
                                    ],
                                    context: Some(json!({
                                        "query_kind": "sample_trace",
                                        "annotation_kind": "gate_effect",
                                        "effect": "erasure_spread",
                                        "source_slot": erased_slot,
                                        "live_slot": live_slot,
                                        "pauli": pauli_ch.to_string(),
                                        "caused_by_qubits": [erased_q as u32],
                                        "span_id": cause_span,
                                        "visibility": "private",
                                    })),
                                });
                            } else if leaked[a] && leaked[b] {
                                let cause_span = active_span_id(&active_span, &spans, a)
                                    .or_else(|| active_span_id(&active_span, &spans, b));
                                annos.push(Qp101Annotation {
                                    kind: "marker".to_string(),
                                    target_slots: vec![0, 1],
                                    label: Some("both vac".to_string()),
                                    text: None,
                                    style: Some(Qp101AnnotationStyle {
                                        preset: Some("warning".to_string()),
                                        color: Some("#64748b".to_string()),
                                        highlight: Some(false),
                                    }),
                                    tags: vec![
                                        "sample-trace".to_string(),
                                        "gate-effect".to_string(),
                                        "both_erased".to_string(),
                                    ],
                                    context: Some(json!({
                                        "query_kind": "sample_trace",
                                        "annotation_kind": "gate_effect",
                                        "effect": "both_erased",
                                        "caused_by_qubits": [a as u32, b as u32],
                                        "span_id": cause_span,
                                        "visibility": "private",
                                    })),
                                });
                            }
                        }
                        "M" | "MZ" | "MX" | "MR" | "MRZ" => {
                            let is_reset = matches!(name.as_str(), "MR" | "MRZ");
                            for (slot, &q) in qubits.iter().enumerate() {
                                let inv = inverted.get(slot).copied().unwrap_or(false);
                                let mut rng = step_rng(self.seed, "meas", step_idx, q);
                                let vacant = leaked[q];
                                if vacant {
                                    if name == "MX" {
                                        state.reset_z(q, &mut rng);
                                    } else {
                                        state.reset_x(q, &mut rng);
                                    }
                                }
                                let mut bit = if name == "MX" {
                                    state.h(q);
                                    let b = state.measure_z(q, &mut rng).0 != 0;
                                    state.h(q);
                                    b
                                } else {
                                    state.measure_z(q, &mut rng).0 != 0
                                };
                                if inv {
                                    bit = !bit;
                                }
                                let (invalid, flipped) = classify_readout(
                                    vacant,
                                    &self.profile,
                                    self.base_sampled,
                                    &mut rng,
                                );
                                if flipped {
                                    bit = !bit;
                                }
                                measurements.push(bit);
                                let meas_index = measurements.len();
                                let span_id = active_span_id(&active_span, &spans, q);
                                if invalid {
                                    let win_start = last_public_clear_op[q]
                                        .clone()
                                        .or_else(|| first_op_on_qubit[q].clone())
                                        .unwrap_or_else(|| vec![op_idx]);
                                    backtrack_windows.push(BacktrackWindow {
                                        id: format!("bw{}", backtrack_windows.len()),
                                        qubit: q as u32,
                                        window_start_op_path: win_start,
                                        window_start_repeat_iterations: Vec::new(),
                                        herald_op_path: vec![op_idx],
                                        herald_repeat_iterations: Vec::new(),
                                        label: Some("invalid readout window".to_string()),
                                        causal_span_id: span_id.clone(),
                                    });
                                }
                                let (priv_label, pub_label, style) = if invalid {
                                    (
                                        if vacant { "INVALID" } else { "FP-INV!" },
                                        "INVALID",
                                        Some(Qp101AnnotationStyle {
                                            preset: Some("danger".to_string()),
                                            color: Some("#dc2626".to_string()),
                                            highlight: Some(true),
                                        }),
                                    )
                                } else if vacant {
                                    (
                                        if bit { "1[vac]" } else { "0[vac]" },
                                        if bit { "1" } else { "0" },
                                        Some(Qp101AnnotationStyle {
                                            preset: Some("danger".to_string()),
                                            color: Some("#d97706".to_string()),
                                            highlight: Some(true),
                                        }),
                                    )
                                } else {
                                    (if bit { "1" } else { "0" }, if bit { "1" } else { "0" }, None)
                                };
                                annos.push(Qp101Annotation {
                                    kind: "marker".to_string(),
                                    target_slots: vec![slot],
                                    label: Some(priv_label.to_string()),
                                    text: None,
                                    style,
                                    tags: vec![
                                        "sample-trace".to_string(),
                                        "query-result".to_string(),
                                    ],
                                    context: Some(json!({
                                        "query_kind": "sample_trace",
                                        "annotation_kind": "measurement",
                                        "measurement_index": meas_index,
                                        "bit": bit,
                                        "loss_cause": vacant,
                                        "invalid": invalid,
                                        "public_label": pub_label,
                                        "span_id": span_id,
                                    })),
                                });
                                if is_reset {
                                    state.reset_z(q, &mut rng);
                                    leaked[q] = false;
                                    pending_recovery.remove(&q);
                                    close_span_in(&mut active_span, &mut spans, q, op_idx, "reset_0");
                                    last_public_clear_op[q] = Some(vec![op_idx]);
                                } else if vacant {
                                    close_span_in(
                                        &mut active_span,
                                        &mut spans,
                                        q,
                                        op_idx,
                                        "terminal_readout",
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                    operations.push(Qp101Operation::Gate {
                        gate: name.clone(),
                        targets: qubits.iter().map(|&q| q as u32).collect(),
                        controls: Vec::new(),
                        control_configs: None,
                        params: Vec::new(),
                        raw_targets: None,
                        display: None,
                        tags: Vec::new(),
                        annotations: annos,
                    });
                }
                ScheduledStep::Depolarize1 {
                    qubits,
                    event_ids,
                    prob,
                    tick,
                } => {
                    let op_idx = operations.len();
                    let mut annos = Vec::new();
                    let mut raw_targets = Vec::with_capacity(qubits.len());
                    for (slot, (&q, eid)) in qubits.iter().zip(event_ids.iter()).enumerate() {
                        note_first_op(&mut first_op_on_qubit, q, op_idx);
                        annos.push(Qp101Annotation {
                            kind: "interactive_target".to_string(),
                            target_slots: vec![slot],
                            label: Some(eid.clone()),
                            text: None,
                            style: None,
                            tags: vec!["interactive-target".to_string()],
                            context: None,
                        });
                        let applicable = !leaked[q];
                        let mut rng = step_rng(self.seed, "dep1", step_idx, q);
                        let base_outcome = if self.base_sampled && applicable && *prob > 0.0 {
                            sample_dep1(*prob, &mut rng)
                        } else {
                            DualRailOutcome::None
                        };
                        let override_outcome = self.overrides.get(eid).copied();
                        let requested = override_outcome.unwrap_or(base_outcome);
                        let effective = if applicable {
                            requested
                        } else {
                            DualRailOutcome::None
                        };
                        let span_id = active_span_id(&active_span, &spans, q);
                        if !applicable {
                            annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![slot],
                                label: Some("absorbed".to_string()),
                                text: None,
                                style: Some(Qp101AnnotationStyle {
                                    preset: Some("warning".to_string()),
                                    color: Some("#64748b".to_string()),
                                    highlight: Some(false),
                                }),
                                tags: vec![
                                    "sample-trace".to_string(),
                                    "gate-effect".to_string(),
                                    "absorbed".to_string(),
                                ],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "gate_effect",
                                    "effect": "absorbed",
                                    "caused_by_qubits": [q as u32],
                                    "span_id": span_id,
                                    "visibility": "private",
                                })),
                            });
                        } else if effective != DualRailOutcome::None {
                            apply_pauli_char(&mut state, effective.label().chars().next().unwrap_or('I'), q);
                            annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![slot],
                                label: Some(effective.label().to_string()),
                                text: None,
                                style: Some(Qp101AnnotationStyle {
                                    preset: Some("info".to_string()),
                                    color: Some("#7c3aed".to_string()),
                                    highlight: Some(true),
                                }),
                                tags: vec!["sample-trace".to_string()],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "noise",
                                    "visibility": "private",
                                })),
                            });
                        }
                        events.push(DualRailInteractiveEvent {
                            id: eid.clone(),
                            kind: DualRailSiteKind::Depolarize1,
                            qubits: vec![q as u32],
                            tick: *tick,
                            base_outcome,
                            override_outcome,
                            effective_outcome: effective,
                            allowed_outcomes: vec![
                                DualRailOutcome::None,
                                DualRailOutcome::X,
                                DualRailOutcome::Y,
                                DualRailOutcome::Z,
                            ],
                            classification: if applicable {
                                None
                            } else {
                                Some("absorbed_in_vacuum".to_string())
                            },
                            applicable,
                            span_id,
                        });
                        raw_targets.push(Qp101TargetRef::Qubit {
                            index: q as u32,
                            inverted: None,
                        });
                    }
                    operations.push(Qp101Operation::Noise {
                        gate: "DEPOLARIZE1".to_string(),
                        params: Vec::new(),
                        raw_targets,
                        annotations: annos,
                    });
                }
                ScheduledStep::Depolarize2 {
                    event_id,
                    a,
                    b,
                    prob,
                    tick,
                } => {
                    let op_idx = operations.len();
                    note_first_op(&mut first_op_on_qubit, *a, op_idx);
                    note_first_op(&mut first_op_on_qubit, *b, op_idx);
                    let both_vac = leaked[*a] && leaked[*b];
                    let applicable = !both_vac;
                    let mut rng = step_rng(self.seed, "dep2", step_idx, *a);
                    let base_outcome = if self.base_sampled && applicable && *prob > 0.0 {
                        sample_dep2(*prob, &mut rng)
                    } else {
                        DualRailOutcome::None
                    };
                    let override_outcome = self.overrides.get(event_id).copied();
                    let requested = override_outcome.unwrap_or(base_outcome);
                    let effective = if applicable {
                        requested
                    } else {
                        DualRailOutcome::None
                    };
                    let mut annos = vec![Qp101Annotation {
                        kind: "interactive_target".to_string(),
                        target_slots: vec![0, 1],
                        label: Some(event_id.clone()),
                        text: None,
                        style: None,
                        tags: vec!["interactive-target".to_string()],
                        context: None,
                    }];
                    let span_id = active_span_id(&active_span, &spans, *a)
                        .or_else(|| active_span_id(&active_span, &spans, *b));
                    let classification = if both_vac {
                        annos.push(Qp101Annotation {
                            kind: "marker".to_string(),
                            target_slots: vec![0, 1],
                            label: Some("absorbed".to_string()),
                            text: None,
                            style: Some(Qp101AnnotationStyle {
                                preset: Some("warning".to_string()),
                                color: Some("#64748b".to_string()),
                                highlight: Some(false),
                            }),
                            tags: vec![
                                "sample-trace".to_string(),
                                "gate-effect".to_string(),
                                "absorbed".to_string(),
                            ],
                            context: Some(json!({
                                "query_kind": "sample_trace",
                                "annotation_kind": "gate_effect",
                                "effect": "absorbed",
                                "span_id": span_id,
                                "visibility": "private",
                            })),
                        });
                        Some("absorbed_in_vacuum".to_string())
                    } else {
                        if effective != DualRailOutcome::None {
                            let (pa, pb) = effective.pauli_pair_chars();
                            if !leaked[*a] {
                                apply_pauli_char(&mut state, pa, *a);
                            }
                            if !leaked[*b] {
                                apply_pauli_char(&mut state, pb, *b);
                            }
                            annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![0, 1],
                                label: Some(effective.label().to_string()),
                                text: None,
                                style: Some(Qp101AnnotationStyle {
                                    preset: Some("info".to_string()),
                                    color: Some("#7c3aed".to_string()),
                                    highlight: Some(true),
                                }),
                                tags: vec!["sample-trace".to_string()],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "noise",
                                    "visibility": "private",
                                })),
                            });
                        }
                        None
                    };
                    let mut allowed = vec![
                        DualRailOutcome::None,
                        DualRailOutcome::Zi,
                        DualRailOutcome::Iz,
                        DualRailOutcome::Zz,
                        DualRailOutcome::Xi,
                        DualRailOutcome::Ix,
                        DualRailOutcome::Xx,
                    ];
                    if !allowed.contains(&base_outcome) {
                        allowed.push(base_outcome);
                    }
                    events.push(DualRailInteractiveEvent {
                        id: event_id.clone(),
                        kind: DualRailSiteKind::Depolarize2,
                        qubits: vec![*a as u32, *b as u32],
                        tick: *tick,
                        base_outcome,
                        override_outcome,
                        effective_outcome: effective,
                        allowed_outcomes: allowed,
                        classification,
                        applicable,
                        span_id,
                    });
                    operations.push(Qp101Operation::Noise {
                        gate: "DEPOLARIZE2".to_string(),
                        params: Vec::new(),
                        raw_targets: vec![
                            Qp101TargetRef::Qubit {
                                index: *a as u32,
                                inverted: None,
                            },
                            Qp101TargetRef::Qubit {
                                index: *b as u32,
                                inverted: None,
                            },
                        ],
                        annotations: annos,
                    });
                }
                ScheduledStep::Erasure1 {
                    qubits,
                    event_ids,
                    tick,
                } => {
                    let op_idx = operations.len();
                    let ch1 = self.profile.erasure1_channel();
                    let mut annos = Vec::new();
                    let mut raw_targets = Vec::with_capacity(qubits.len());
                    for (slot, (&q, eid)) in qubits.iter().zip(event_ids.iter()).enumerate() {
                        note_first_op(&mut first_op_on_qubit, q, op_idx);
                        annos.push(Qp101Annotation {
                            kind: "interactive_target".to_string(),
                            target_slots: vec![slot],
                            label: Some(eid.clone()),
                            text: None,
                            style: None,
                            tags: vec!["interactive-target".to_string()],
                            context: None,
                        });
                        let applicable = !leaked[q];
                        let mut rng = step_rng(self.seed, "erasure1", step_idx, q);
                        let base_outcome = if self.base_sampled && applicable {
                            ch1.sample(&mut rng)
                        } else {
                            DualRailOutcome::None
                        };
                        let override_outcome = self.overrides.get(eid).copied();
                        let requested = override_outcome.unwrap_or(base_outcome);
                        let effective = if applicable {
                            requested
                        } else {
                            DualRailOutcome::None
                        };
                        let mut span_id = None;
                        if effective == DualRailOutcome::SingleLoss {
                            // Gu Option A: keep baseline Clifford state; effects enter via 2Q I/2 spread,
                            // CHECK I/2 replacement, and random readout on direct M/MR.
                            leaked[q] = true;
                            let sid = open_span_in(
                                &mut active_span,
                                &mut spans,
                                q,
                                op_idx,
                                ErasureSpanPhase::Latent,
                                "vacuum |00>",
                            );
                            span_id = Some(sid.clone());
                            annos.push(onset_annotation(slot, "loss", sid));
                        }
                        events.push(DualRailInteractiveEvent {
                            id: eid.clone(),
                            kind: DualRailSiteKind::Erasure1,
                            qubits: vec![q as u32],
                            tick: *tick,
                            base_outcome,
                            override_outcome,
                            effective_outcome: effective,
                            allowed_outcomes: vec![
                                DualRailOutcome::None,
                                DualRailOutcome::SingleLoss,
                            ],
                            classification: None,
                            applicable,
                            span_id,
                        });
                        raw_targets.push(Qp101TargetRef::Qubit {
                            index: q as u32,
                            inverted: None,
                        });
                    }
                    operations.push(Qp101Operation::Noise {
                        gate: "ERASURE1".to_string(),
                        params: Vec::new(),
                        raw_targets,
                        annotations: annos,
                    });
                }
                ScheduledStep::Erasure2 {
                    event_id,
                    control,
                    target,
                    tick,
                } => {
                    let op_idx = operations.len();
                    note_first_op(&mut first_op_on_qubit, *control, op_idx);
                    note_first_op(&mut first_op_on_qubit, *target, op_idx);
                    let mut rng = step_rng(self.seed, "erasure2", step_idx, *control);
                    let ch2 = self.profile.erasure2_channel();
                    let ctrl_live = !leaked[*control];
                    let targ_live = !leaked[*target];
                    let applicable = ctrl_live || targ_live;
                    let raw_sampled = if self.base_sampled && applicable {
                        ch2.sample(&mut rng)
                    } else {
                        DualRailOutcome::None
                    };
                    let filter_e2 = |out: DualRailOutcome| -> DualRailOutcome {
                        match out {
                            DualRailOutcome::ControlLoss if ctrl_live => DualRailOutcome::ControlLoss,
                            DualRailOutcome::TargetLoss if targ_live => DualRailOutcome::TargetLoss,
                            DualRailOutcome::BothLoss if ctrl_live && targ_live => DualRailOutcome::BothLoss,
                            DualRailOutcome::BothLoss if ctrl_live => DualRailOutcome::ControlLoss,
                            DualRailOutcome::BothLoss if targ_live => DualRailOutcome::TargetLoss,
                            _ => DualRailOutcome::None,
                        }
                    };
                    let base_outcome = filter_e2(raw_sampled);
                    let override_outcome = self.overrides.get(event_id).copied();
                    let requested = override_outcome.unwrap_or(base_outcome);
                    let effective = if applicable {
                        filter_e2(requested)
                    } else {
                        DualRailOutcome::None
                    };

                    let mut annos = vec![Qp101Annotation {
                        kind: "interactive_target".to_string(),
                        target_slots: vec![0, 1],
                        label: Some(event_id.clone()),
                        text: None,
                        style: None,
                        tags: vec!["interactive-target".to_string()],
                        context: None,
                    }];
                    let mut span_id = None;
                    match effective {
                        DualRailOutcome::ControlLoss => {
                            leaked[*control] = true;
                            let sid = open_span_in(
                                &mut active_span,
                                &mut spans,
                                *control,
                                op_idx,
                                ErasureSpanPhase::Latent,
                                "vacuum |00>",
                            );
                            span_id = Some(sid.clone());
                            annos.push(onset_annotation(0, "ctrl-loss", sid));
                        }
                        DualRailOutcome::TargetLoss => {
                            leaked[*target] = true;
                            let sid = open_span_in(
                                &mut active_span,
                                &mut spans,
                                *target,
                                op_idx,
                                ErasureSpanPhase::Latent,
                                "vacuum |00>",
                            );
                            span_id = Some(sid.clone());
                            annos.push(onset_annotation(1, "targ-loss", sid));
                        }
                        DualRailOutcome::BothLoss => {
                            leaked[*control] = true;
                            let sid_c = open_span_in(
                                &mut active_span,
                                &mut spans,
                                *control,
                                op_idx,
                                ErasureSpanPhase::Latent,
                                "vacuum |00>",
                            );
                            leaked[*target] = true;
                            let sid_t = open_span_in(
                                &mut active_span,
                                &mut spans,
                                *target,
                                op_idx,
                                ErasureSpanPhase::Latent,
                                "vacuum |00>",
                            );
                            span_id = Some(sid_c.clone());
                            annos.push(onset_annotation(0, "both: ctrl", sid_c));
                            annos.push(onset_annotation(1, "both: targ", sid_t));
                        }
                        _ => {}
                    }

                    let mut allowed_e2 = vec![DualRailOutcome::None];
                    if ctrl_live {
                        allowed_e2.push(DualRailOutcome::ControlLoss);
                    }
                    if targ_live {
                        allowed_e2.push(DualRailOutcome::TargetLoss);
                    }
                    if ctrl_live && targ_live {
                        allowed_e2.push(DualRailOutcome::BothLoss);
                    }
                    events.push(DualRailInteractiveEvent {
                        id: event_id.clone(),
                        kind: DualRailSiteKind::Erasure2,
                        qubits: vec![*control as u32, *target as u32],
                        tick: *tick,
                        base_outcome,
                        override_outcome,
                        effective_outcome: effective,
                        allowed_outcomes: allowed_e2,
                        classification: None,
                        applicable,
                        span_id,
                    });

                    operations.push(Qp101Operation::Noise {
                        gate: "ERASURE2".to_string(),
                        params: Vec::new(),
                        raw_targets: vec![
                            Qp101TargetRef::Qubit {
                                index: *control as u32,
                                inverted: None,
                            },
                            Qp101TargetRef::Qubit {
                                index: *target as u32,
                                inverted: None,
                            },
                        ],
                        annotations: annos,
                    });
                }
                ScheduledStep::Check {
                    qubits,
                    event_ids,
                    tick,
                } => {
                    let op_idx = operations.len();
                    let mut annos = Vec::new();
                    let mut immediate_replace: Vec<(usize, bool, Option<String>)> = Vec::new();
                    for (slot, (&q, eid)) in qubits.iter().zip(event_ids.iter()).enumerate() {
                        note_first_op(&mut first_op_on_qubit, q, op_idx);
                        annos.push(Qp101Annotation {
                            kind: "interactive_target".to_string(),
                            target_slots: vec![slot],
                            label: Some(eid.clone()),
                            text: None,
                            style: None,
                            tags: vec!["interactive-target".to_string()],
                            context: None,
                        });
                        let erased = leaked[q];
                        let mut rng = step_rng(self.seed, "check", step_idx, q);
                        let sampled_flag = if self.base_sampled {
                            let err_rate = if erased {
                                self.profile.check_fn
                            } else {
                                self.profile.check_fp
                            };
                            erased ^ (err_rate > 0.0 && rng.r#gen::<f64>() < err_rate)
                        } else {
                            erased
                        };
                        let base_outcome = if sampled_flag {
                            DualRailOutcome::Flag
                        } else {
                            DualRailOutcome::Clean
                        };
                        let override_outcome = self.overrides.get(eid).copied();
                        let effective = override_outcome.unwrap_or(base_outcome);
                        let reported = effective == DualRailOutcome::Flag;

                        let span_id = active_span_id(&active_span, &spans, q);
                        let (classification, label_opt, style_opt) = match (erased, reported) {
                            (true, true) => (
                                "true_positive",
                                Some("TP"),
                                Some(Qp101AnnotationStyle {
                                    preset: Some("info".to_string()),
                                    color: Some("#0284c7".to_string()),
                                    highlight: Some(true),
                                }),
                            ),
                            (false, true) => (
                                "false_positive",
                                Some("FP!"),
                                Some(Qp101AnnotationStyle {
                                    preset: Some("danger".to_string()),
                                    color: Some("#d97706".to_string()),
                                    highlight: Some(true),
                                }),
                            ),
                            (true, false) => (
                                "false_negative",
                                Some("FN!"),
                                Some(Qp101AnnotationStyle {
                                    preset: Some("danger".to_string()),
                                    color: Some("#dc2626".to_string()),
                                    highlight: Some(true),
                                }),
                            ),
                            (false, false) => ("true_negative", None, None),
                        };

                        if let Some(label) = label_opt {
                            annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![slot],
                                label: Some(label.to_string()),
                                text: None,
                                style: style_opt,
                                tags: vec![
                                    "sample-trace".to_string(),
                                    "erasure-herald".to_string(),
                                    classification.to_string(),
                                ],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "erasure_herald",
                                    "classification": classification,
                                    "public_flag": reported,
                                    "private_erased": erased,
                                    "public_label": if reported { Some("FLAG") } else { None },
                                    "span_id": span_id,
                                    "visibility": if reported { "public" } else { "private" },
                                })),
                            });
                        }

                        // Optional check-induced dephasing on healthy qubits
                        if !erased
                            && self.base_sampled
                            && self.profile.check_dephasing > 0.0
                            && rng.r#gen::<f64>() < self.profile.check_dephasing
                        {
                            state.z_gate(q);
                            annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![slot],
                                label: Some("chk Z".to_string()),
                                text: None,
                                style: Some(Qp101AnnotationStyle {
                                    preset: Some("danger".to_string()),
                                    color: Some("#c2410c".to_string()),
                                    highlight: Some(true),
                                }),
                                tags: vec![
                                    "sample-trace".to_string(),
                                    "gate-effect".to_string(),
                                    "backaction".to_string(),
                                ],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "gate_effect",
                                    "effect": "backaction",
                                    "visibility": "private",
                                })),
                            });
                        }

                        if reported {
                            let win_start = last_public_clear_op[q]
                                .clone()
                                .or_else(|| first_op_on_qubit[q].clone())
                                .unwrap_or_else(|| vec![op_idx]);
                            backtrack_windows.push(BacktrackWindow {
                                id: format!("bw{}", backtrack_windows.len()),
                                qubit: q as u32,
                                window_start_op_path: win_start,
                                window_start_repeat_iterations: Vec::new(),
                                herald_op_path: vec![op_idx],
                                herald_repeat_iterations: Vec::new(),
                                label: Some("possible erasure window".to_string()),
                                causal_span_id: span_id.clone(),
                            });
                            if self.profile.replace_on_report {
                                if self.profile.feedback_delay_ticks == 0 {
                                    let failed = self.base_sampled
                                        && self.profile.reset_failure > 0.0
                                        && rng.r#gen::<f64>() < self.profile.reset_failure;
                                    if !failed {
                                        immediate_replace.push((q, !erased, span_id.clone()));
                                    }
                                } else {
                                    let pending_span = if erased {
                                        close_span_in(
                                            &mut active_span,
                                            &mut spans,
                                            q,
                                            op_idx,
                                            "heralded_pending",
                                        );
                                        Some(open_span_in(
                                            &mut active_span,
                                            &mut spans,
                                            q,
                                            op_idx,
                                            ErasureSpanPhase::PendingRecovery,
                                            &format!(
                                                "await reset (+{}t)",
                                                self.profile.feedback_delay_ticks
                                            ),
                                        ))
                                    } else {
                                        span_id.clone()
                                    };
                                    pending_recovery.entry(q).or_insert(PendingRecoveryEntry {
                                        due_tick: *tick + self.profile.feedback_delay_ticks,
                                        check_op_path: vec![op_idx],
                                        was_fp: !erased,
                                        span_id: pending_span,
                                    });
                                }
                            }
                        } else {
                            last_public_clear_op[q] = Some(vec![op_idx]);
                        }

                        events.push(DualRailInteractiveEvent {
                            id: eid.clone(),
                            kind: DualRailSiteKind::Check,
                            qubits: vec![q as u32],
                            tick: *tick,
                            base_outcome,
                            override_outcome,
                            effective_outcome: effective,
                            allowed_outcomes: vec![DualRailOutcome::Clean, DualRailOutcome::Flag],
                            classification: Some(classification.to_string()),
                            applicable: true,
                            span_id,
                        });
                    }

                    operations.push(Qp101Operation::Gate {
                        gate: "CHECK".to_string(),
                        targets: qubits.iter().map(|&q| q as u32).collect(),
                        controls: Vec::new(),
                        control_configs: None,
                        params: Vec::new(),
                        raw_targets: None,
                        display: Some(Qp101Display {
                            label: Some("CHK".to_string()),
                        }),
                        tags: Vec::new(),
                        annotations: annos,
                    });

                    if !immediate_replace.is_empty() {
                        let rep_idx = operations.len();
                        let mut rep_annos = Vec::new();
                        let mut rep_targets = Vec::new();
                        for (slot, (q, was_fp, span_opt)) in immediate_replace.into_iter().enumerate() {
                            let mut rng = step_rng(self.seed, "reprepare", step_idx, q);
                            reprepare_mixed(&mut state, q, env_qubit, &mut rng);
                            leaked[q] = false;
                            let closed_id = close_span_in(
                                &mut active_span,
                                &mut spans,
                                q,
                                rep_idx,
                                "reprepare_mixed",
                            )
                            .or(span_opt);
                            feedback_links.push(FeedbackLink {
                                id: format!("fb{}", feedback_links.len()),
                                qubit: q as u32,
                                check_op_path: vec![op_idx],
                                check_repeat_iterations: Vec::new(),
                                recovery_op_path: vec![rep_idx],
                                recovery_repeat_iterations: Vec::new(),
                                is_false_positive: was_fp,
                                delay_ticks: 0,
                                span_id: closed_id.clone(),
                                label: if was_fp {
                                    Some("FP->I/2".to_string())
                                } else {
                                    None
                                },
                            });
                            rep_annos.push(Qp101Annotation {
                                kind: "marker".to_string(),
                                target_slots: vec![slot],
                                label: Some(if was_fp {
                                    "FP->I/2!".to_string()
                                } else {
                                    "reset I/2".to_string()
                                }),
                                text: None,
                                style: Some(Qp101AnnotationStyle {
                                    preset: Some(if was_fp { "danger" } else { "info" }.to_string()),
                                    color: Some(if was_fp { "#d97706" } else { "#7c3aed" }.to_string()),
                                    highlight: Some(true),
                                }),
                                tags: vec!["sample-trace".to_string()],
                                context: Some(json!({
                                    "query_kind": "sample_trace",
                                    "annotation_kind": "recovery",
                                    "visibility": if was_fp { "private" } else { "public" },
                                    "public_label": "reset I/2",
                                    "span_id": closed_id,
                                })),
                            });
                            last_public_clear_op[q] = Some(vec![rep_idx]);
                            rep_targets.push(q as u32);
                        }
                        operations.push(Qp101Operation::Gate {
                            gate: "REPREPARE".to_string(),
                            targets: rep_targets,
                            controls: Vec::new(),
                            control_configs: None,
                            params: Vec::new(),
                            raw_targets: None,
                            display: Some(Qp101Display {
                                label: Some("I/2".to_string()),
                            }),
                            tags: Vec::new(),
                            annotations: rep_annos,
                        });
                    }
                }
                ScheduledStep::Detector {
                    coords,
                    rec_offsets,
                } => {
                    let det_idx = detectors.len();
                    let flipped = rec_parity_differs(&measurements, &self.reference_meas, rec_offsets);
                    detectors.push(DualRailDetectorState {
                        id: format!("d{det_idx}"),
                        index: det_idx,
                        flipped,
                    });
                    let mut annos = Vec::new();
                    if flipped {
                        annos.push(Qp101Annotation {
                            kind: "marker".to_string(),
                            target_slots: Vec::new(),
                            label: Some(format!("D{det_idx}")),
                            text: None,
                            style: Some(Qp101AnnotationStyle {
                                preset: Some("info".to_string()),
                                color: Some("blue".to_string()),
                                highlight: Some(true),
                            }),
                            tags: vec!["dem-symptom".to_string(), "query-result".to_string()],
                            context: Some(json!({
                                "query_kind": "sample_trace",
                                "annotation_kind": "detector",
                                "detector_index": det_idx,
                                "flipped": true,
                            })),
                        });
                    }
                    operations.push(Qp101Operation::Detector {
                        coords: coords.clone(),
                        sources: rec_offsets
                            .iter()
                            .map(|&offset| Qp101TargetRef::Rec { offset })
                            .collect(),
                        annotations: annos,
                    });
                }
                ScheduledStep::ObservableInclude { index, rec_offsets } => {
                    let flipped = rec_parity_differs(&measurements, &self.reference_meas, rec_offsets);
                    let seq = observables.len();
                    observables.push(DualRailObservableState {
                        id: format!("l{index}-{seq}"),
                        index: *index as usize,
                        flipped,
                    });
                    let mut annos = Vec::new();
                    if flipped {
                        annos.push(Qp101Annotation {
                            kind: "marker".to_string(),
                            target_slots: Vec::new(),
                            label: Some(format!("L{index}")),
                            text: None,
                            style: Some(Qp101AnnotationStyle {
                                preset: Some("danger".to_string()),
                                color: Some("red".to_string()),
                                highlight: Some(true),
                            }),
                            tags: vec!["dem-symptom".to_string(), "query-result".to_string()],
                            context: Some(json!({
                                "query_kind": "sample_trace",
                                "annotation_kind": "observable",
                                "observable_index": index,
                                "flipped": true,
                            })),
                        });
                    }
                    operations.push(Qp101Operation::ObservableInclude {
                        index: *index,
                        sources: rec_offsets
                            .iter()
                            .map(|&offset| Qp101TargetRef::Rec { offset })
                            .collect(),
                        annotations: annos,
                    });
                }
            }
        }

        let mut doc = Qp101Document {
            standard: "QP101-ZY".to_string(),
            version: "1.0".to_string(),
            num_qubits: self.num_qubits,
            operations,
            metadata: Some(json!({
                "framework": "rstim",
                "erasure_model": "dual_rail_gu",
            })),
            extensions: None,
        };
        attach_delayed_erasure_extension(
            &mut doc,
            DelayedErasureExtension {
                version: "1.0".to_string(),
                platform: Some("dual_rail_gu".to_string()),
                model_label: Some(self.profile.model_label()),
                qubit_labels: BTreeMap::new(),
                spans: spans.clone(),
                backtrack_windows: backtrack_windows.clone(),
                feedback_links: feedback_links.clone(),
            },
        )?;
        Ok((
            doc,
            ExecutionMeta {
                events,
                spans,
                backtrack_windows,
                feedback_links,
                detectors,
                observables,
                skipped_gate_count,
                spread_gate_count,
            },
        ))
    }
}

struct PendingRecoveryEntry {
    due_tick: usize,
    check_op_path: Vec<usize>,
    was_fp: bool,
    span_id: Option<String>,
}

struct ExecutionMeta {
    events: Vec<DualRailInteractiveEvent>,
    spans: Vec<ErasureSpan>,
    backtrack_windows: Vec<BacktrackWindow>,
    feedback_links: Vec<FeedbackLink>,
    detectors: Vec<DualRailDetectorState>,
    observables: Vec<DualRailObservableState>,
    skipped_gate_count: usize,
    spread_gate_count: usize,
}

fn validate_outcome_for_kind(kind: DualRailSiteKind, outcome: DualRailOutcome) -> Result<(), String> {
    match (kind, outcome) {
        (DualRailSiteKind::Erasure1, DualRailOutcome::None | DualRailOutcome::SingleLoss) => Ok(()),
        (
            DualRailSiteKind::Erasure2,
            DualRailOutcome::None
            | DualRailOutcome::ControlLoss
            | DualRailOutcome::TargetLoss
            | DualRailOutcome::BothLoss,
        ) => Ok(()),
        (DualRailSiteKind::GuSpread, o) if o.is_pauli_1q() => Ok(()),
        (DualRailSiteKind::Check, DualRailOutcome::Flag | DualRailOutcome::Clean) => Ok(()),
        (DualRailSiteKind::Depolarize1, o) if o.is_pauli_1q() => Ok(()),
        (DualRailSiteKind::Depolarize2, o) if o.is_pauli_2q() => Ok(()),
        _ => Err(format!(
            "outcome {:?} is invalid for dual-rail site kind {:?}",
            outcome, kind
        )),
    }
}

fn flatten_instructions(instrs: &[StimInstr]) -> Vec<StimInstr> {
    let mut out = Vec::new();
    for instr in instrs {
        match instr {
            StimInstr::Repeat { count, body } => {
                for _ in 0..*count {
                    out.extend(flatten_instructions(body));
                }
            }
            StimInstr::Op { .. } => out.push(instr.clone()),
        }
    }
    out
}

fn build_dual_rail_schedule(
    flat: &[StimInstr],
    num_qubits: usize,
    policy: DualRailCheckPolicy,
) -> Result<Vec<ScheduledStep>, String> {
    let all_qubits: Vec<usize> = (0..num_qubits).collect();
    let mut steps = Vec::new();
    let mut tick = 0usize;
    let mut dep1_counter = 0usize;
    let mut dep2_counter = 0usize;
    let mut erasure1_counter = 0usize;
    let mut erasure2_counter = 0usize;
    let mut spread_counter = 0usize;
    let mut check_counter = 0usize;
    let mut cz_layers_since_check = 0usize;
    let mut last_cz_tick: Option<usize> = None;
    let mut pending_erasure2: Vec<(String, usize, usize, usize)> = Vec::new();
    let mut pre_round_e1_emitted = false;

    let flush_pending_erasure2 = |steps: &mut Vec<ScheduledStep>,
                                  pending: &mut Vec<(String, usize, usize, usize)>,
                                  check_counter: &mut usize,
                                  policy: DualRailCheckPolicy| {
        for (eid, c, t, t_tick) in pending.drain(..) {
            steps.push(ScheduledStep::Erasure2 {
                event_id: eid,
                control: c,
                target: t,
                tick: t_tick,
            });
            if policy == DualRailCheckPolicy::Gate {
                let eids = alloc_check_ids(check_counter, 2);
                steps.push(ScheduledStep::Check {
                    qubits: vec![c, t],
                    event_ids: eids,
                    tick: t_tick,
                });
            }
        }
    };

    // Pre-scan how many CZ ticks occur per round so `Twice` can place a midpoint check cleanly
    let mut cz_ticks_per_round = 0usize;
    {
        let mut seen = BTreeSet::new();
        let mut t = 0usize;
        for instr in flat {
            if let StimInstr::Op { name, .. } = instr {
                if name == "TICK" {
                    t += 1;
                } else if matches!(name.as_str(), "CZ" | "CX") {
                    seen.insert(t);
                } else if matches!(name.as_str(), "M" | "MR" | "MX") && !seen.is_empty() {
                    cz_ticks_per_round = seen.len();
                    break;
                }
            }
        }
    }
    let midpoint_layers = (cz_ticks_per_round / 2).max(1);
    let mut midpoint_emitted = false;

    for instr in flat {
        let StimInstr::Op {
            name,
            args,
            targets,
            ..
        } = instr
        else {
            continue;
        };
        if name != "DEPOLARIZE2" && !pending_erasure2.is_empty() {
            flush_pending_erasure2(&mut steps, &mut pending_erasure2, &mut check_counter, policy);
        }
        match name.as_str() {
            "QUBIT_COORDS" | "SHIFT_COORDS" => {}
            "TICK" => {
                // In Twice policy, insert midpoint CHECK right after half the round's CZ layers
                if policy == DualRailCheckPolicy::Twice
                    && !midpoint_emitted
                    && cz_layers_since_check >= midpoint_layers
                {
                    steps.push(ScheduledStep::Tick);
                    tick += 1;
                    let eids = alloc_check_ids(&mut check_counter, all_qubits.len());
                    steps.push(ScheduledStep::Check {
                        qubits: all_qubits.clone(),
                        event_ids: eids,
                        tick,
                    });
                    midpoint_emitted = true;
                }
                steps.push(ScheduledStep::Tick);
                tick += 1;
            }
            "CZ" | "CX" => {
                if last_cz_tick != Some(tick) {
                    cz_layers_since_check += 1;
                    last_cz_tick = Some(tick);
                }
                let qs = extract_plain_qubits(targets)?;
                if qs.len() % 2 != 0 {
                    return Err(format!("{name} requires an even number of targets"));
                }
                for pair in qs.chunks_exact(2) {
                    let spread_id = format!("dr-sp-{spread_counter}");
                    spread_counter += 1;
                    steps.push(ScheduledStep::Gate {
                        name: name.clone(),
                        qubits: vec![pair[0], pair[1]],
                        inverted: vec![false, false],
                        spread_event_id: Some(spread_id),
                        tick,
                    });
                    let eid = format!("dr-e2-{erasure2_counter}");
                    erasure2_counter += 1;
                    pending_erasure2.push((eid, pair[0], pair[1], tick));
                }
            }
            "DEPOLARIZE2" => {
                let qs = extract_plain_qubits(targets)?;
                if qs.len() % 2 != 0 {
                    return Err("DEPOLARIZE2 requires an even number of targets".to_string());
                }
                let prob = args.first().copied().unwrap_or(0.01);
                for pair in qs.chunks_exact(2) {
                    let eid = format!("dr-d2-{dep2_counter}");
                    dep2_counter += 1;
                    steps.push(ScheduledStep::Depolarize2 {
                        event_id: eid,
                        a: pair[0],
                        b: pair[1],
                        prob,
                        tick,
                    });
                }
                flush_pending_erasure2(&mut steps, &mut pending_erasure2, &mut check_counter, policy);
            }
            "DEPOLARIZE1" => {
                let qs = extract_plain_qubits(targets)?;
                let prob = args.first().copied().unwrap_or(0.01);
                // Place a pre-gate 1Q ERASURE1 right before the first DEPOLARIZE1 of a round
                // so users can inject 1Q erasure upstream of DEPOLARIZE1 and observe vacuum absorption.
                if !pre_round_e1_emitted && cz_layers_since_check == 0 {
                    let eids = alloc_erasure1_ids(&mut erasure1_counter, qs.len());
                    steps.push(ScheduledStep::Erasure1 {
                        qubits: qs.clone(),
                        event_ids: eids,
                        tick,
                    });
                    pre_round_e1_emitted = true;
                }
                let eids = alloc_dep1_ids(&mut dep1_counter, qs.len());
                steps.push(ScheduledStep::Depolarize1 {
                    qubits: qs,
                    event_ids: eids,
                    prob,
                    tick,
                });
            }
            "R" | "RZ" | "RX" | "RY" => {
                let qs = extract_plain_qubits(targets)?;
                steps.push(ScheduledStep::Gate {
                    name: name.clone(),
                    qubits: qs.clone(),
                    inverted: vec![false; qs.len()],
                    spread_event_id: None,
                    tick,
                });
            }
            "H" | "X" | "Y" | "Z" | "S" | "S_DAG" => {
                let qs = extract_plain_qubits(targets)?;
                steps.push(ScheduledStep::Gate {
                    name: name.clone(),
                    qubits: qs.clone(),
                    inverted: vec![false; qs.len()],
                    spread_event_id: None,
                    tick,
                });
            }
            "M" | "MZ" | "MX" | "MR" | "MRZ" => {
                // Before a round readout (when CZs ran since last check), emit CHECK for Round/Twice
                if matches!(policy, DualRailCheckPolicy::Round | DualRailCheckPolicy::Twice)
                    && cz_layers_since_check > 0
                {
                    let eids = alloc_check_ids(&mut check_counter, all_qubits.len());
                    steps.push(ScheduledStep::Check {
                        qubits: all_qubits.clone(),
                        event_ids: eids,
                        tick,
                    });
                    steps.push(ScheduledStep::Tick);
                    tick += 1;
                    cz_layers_since_check = 0;
                    midpoint_emitted = false;
                    pre_round_e1_emitted = false;
                }
                let (qs, inv) = extract_meas_qubits(targets)?;
                let measured_set: BTreeSet<usize> = qs.iter().copied().collect();
                let idle_qs: Vec<usize> = all_qubits
                    .iter()
                    .copied()
                    .filter(|q| !measured_set.contains(q))
                    .collect();
                steps.push(ScheduledStep::Gate {
                    name: name.clone(),
                    qubits: qs,
                    inverted: inv,
                    spread_event_id: None,
                    tick,
                });
                // Non-measured qubits idling during ancilla MR get an explicit 1Q ERASURE1 site
                // (allowing direct erasure -> final M measurement even under Round policy).
                if !idle_qs.is_empty() && matches!(name.as_str(), "MR" | "MRZ") {
                    let eids = alloc_erasure1_ids(&mut erasure1_counter, idle_qs.len());
                    steps.push(ScheduledStep::Erasure1 {
                        qubits: idle_qs,
                        event_ids: eids,
                        tick,
                    });
                }
            }
            "DETECTOR" => {
                let recs = extract_recs(targets)?;
                steps.push(ScheduledStep::Detector {
                    coords: args.clone(),
                    rec_offsets: recs,
                });
            }
            "OBSERVABLE_INCLUDE" => {
                let recs = extract_recs(targets)?;
                let index = args.first().copied().unwrap_or(0.0) as u32;
                steps.push(ScheduledStep::ObservableInclude {
                    index,
                    rec_offsets: recs,
                });
            }
            "X_ERROR" | "Y_ERROR" | "Z_ERROR" | "PAULI_CHANNEL_1" | "PAULI_CHANNEL_2" | "LOSS" => {}
            other => {
                return Err(format!(
                    "dual-rail SWS schedule does not yet support instruction {other}"
                ));
            }
        }
    }
    if !pending_erasure2.is_empty() {
        flush_pending_erasure2(&mut steps, &mut pending_erasure2, &mut check_counter, policy);
    }
    Ok(steps)
}

fn alloc_dep1_ids(counter: &mut usize, count: usize) -> Vec<String> {
    let mut ids = Vec::with_capacity(count);
    for _ in 0..count {
        ids.push(format!("dr-d1-{}", *counter));
        *counter += 1;
    }
    ids
}

fn sample_full_depol1(rng: &mut impl Rng) -> DualRailOutcome {
    // Independent 50% X and 50% Z (uniform over {I, X, Y, Z}) — Gu et al. Sec. III A I/2 spread.
    match (rng.gen_bool(0.5), rng.gen_bool(0.5)) {
        (false, false) => DualRailOutcome::None,
        (true, false) => DualRailOutcome::X,
        (true, true) => DualRailOutcome::Y,
        (false, true) => DualRailOutcome::Z,
    }
}

fn sample_dep1(prob: f64, rng: &mut impl Rng) -> DualRailOutcome {
    if rng.r#gen::<f64>() >= prob {
        return DualRailOutcome::None;
    }
    match rng.gen_range(0..3) {
        0 => DualRailOutcome::X,
        1 => DualRailOutcome::Y,
        _ => DualRailOutcome::Z,
    }
}

fn sample_dep2(prob: f64, rng: &mut impl Rng) -> DualRailOutcome {
    if rng.r#gen::<f64>() >= prob {
        return DualRailOutcome::None;
    }
    const NON_ID: [DualRailOutcome; 15] = [
        DualRailOutcome::Ix,
        DualRailOutcome::Iy,
        DualRailOutcome::Iz,
        DualRailOutcome::Xi,
        DualRailOutcome::Xx,
        DualRailOutcome::Xy,
        DualRailOutcome::Xz,
        DualRailOutcome::Yi,
        DualRailOutcome::Yx,
        DualRailOutcome::Yy,
        DualRailOutcome::Yz,
        DualRailOutcome::Zi,
        DualRailOutcome::Zx,
        DualRailOutcome::Zy,
        DualRailOutcome::Zz,
    ];
    NON_ID[rng.gen_range(0..15)]
}

fn apply_pauli_char(state: &mut StabilizerState, pauli: char, q: usize) {
    match pauli {
        'X' => state.x_gate(q),
        'Y' => state.y_gate(q),
        'Z' => state.z_gate(q),
        _ => {}
    }
}

fn alloc_erasure1_ids(counter: &mut usize, count: usize) -> Vec<String> {
    let mut ids = Vec::with_capacity(count);
    for _ in 0..count {
        ids.push(format!("dr-e1-{}", *counter));
        *counter += 1;
    }
    ids
}

fn alloc_check_ids(counter: &mut usize, count: usize) -> Vec<String> {
    let mut ids = Vec::with_capacity(count);
    for _ in 0..count {
        ids.push(format!("dr-chk-{}", *counter));
        *counter += 1;
    }
    ids
}

fn extract_plain_qubits(targets: &[StimTarget]) -> Result<Vec<usize>, String> {
    targets
        .iter()
        .map(|t| match t {
            StimTarget::Qubit(q) => Ok(*q as usize),
            _ => Err(format!("expected plain qubit target, got {t:?}")),
        })
        .collect()
}

fn extract_meas_qubits(targets: &[StimTarget]) -> Result<(Vec<usize>, Vec<bool>), String> {
    let mut qs = Vec::with_capacity(targets.len());
    let mut inv = Vec::with_capacity(targets.len());
    for t in targets {
        match t {
            StimTarget::Qubit(q) => {
                qs.push(*q as usize);
                inv.push(false);
            }
            StimTarget::QubitInv(q) => {
                qs.push(*q as usize);
                inv.push(true);
            }
            _ => return Err(format!("expected measurement target, got {t:?}")),
        }
    }
    Ok((qs, inv))
}

fn extract_recs(targets: &[StimTarget]) -> Result<Vec<i32>, String> {
    targets
        .iter()
        .map(|t| match t {
            StimTarget::Rec(r) => Ok(*r),
            _ => Err(format!("expected rec[...] target, got {t:?}")),
        })
        .collect()
}

fn apply_1q_gate(state: &mut StabilizerState, name: &str, q: usize) {
    match name {
        "H" => state.h(q),
        "X" => state.x_gate(q),
        "Y" => state.y_gate(q),
        "Z" => state.z_gate(q),
        "S" => state.s(q),
        "S_DAG" => state.s_dag(q),
        _ => {}
    }
}

fn reprepare_mixed(state: &mut StabilizerState, q: usize, env: usize, rng: &mut impl Rng) {
    state.reset_z(q, rng);
    state.reset_z(env, rng);
    state.h(q);
    state.cx(q, env);
    state.reset_z(env, rng);
}

fn classify_readout(
    vacant: bool,
    profile: &DualRailSwsProfile,
    sampled: bool,
    rng: &mut impl Rng,
) -> (bool, bool) {
    if vacant {
        let missed = profile.readout_fn >= 1.0
            || (sampled && profile.readout_fn > 0.0 && rng.r#gen::<f64>() < profile.readout_fn);
        return (!missed, false);
    }
    if !sampled {
        return (false, false);
    }
    let total = profile.readout_fp + profile.readout_bit_flip;
    if total <= 0.0 {
        return (false, false);
    }
    let draw = rng.r#gen::<f64>();
    if draw < profile.readout_fp {
        (true, rng.gen_bool(0.5))
    } else {
        (false, draw < total)
    }
}

fn rec_parity_differs(actual: &[bool], reference: &[bool], offsets: &[i32]) -> bool {
    let mut parity = false;
    let n = actual.len() as isize;
    for &off in offsets {
        let idx = n + off as isize;
        if idx >= 0 && (idx as usize) < actual.len() && (idx as usize) < reference.len() {
            parity ^= actual[idx as usize] ^ reference[idx as usize];
        }
    }
    parity
}

fn note_first_op(first_op_on_qubit: &mut [Option<Vec<usize>>], q: usize, op_idx: usize) {
    if first_op_on_qubit[q].is_none() {
        first_op_on_qubit[q] = Some(vec![op_idx]);
    }
}

fn open_span_in(
    active_span: &mut [Option<usize>],
    spans: &mut Vec<ErasureSpan>,
    q: usize,
    start_op_idx: usize,
    phase: ErasureSpanPhase,
    label: &str,
) -> String {
    let id = format!("es{}", spans.len());
    spans.push(ErasureSpan {
        id: id.clone(),
        qubit: q as u32,
        defect_kind: "dual_rail_vacuum".to_string(),
        phase,
        visibility: TraceVisibility::Private,
        start_op_path: vec![start_op_idx],
        start_repeat_iterations: Vec::new(),
        end_op_path: None,
        end_repeat_iterations: Vec::new(),
        resolution: None,
        label: Some(label.to_string()),
    });
    active_span[q] = Some(spans.len() - 1);
    id
}

fn close_span_in(
    active_span: &mut [Option<usize>],
    spans: &mut [ErasureSpan],
    q: usize,
    end_op_idx: usize,
    resolution: &str,
) -> Option<String> {
    let idx = active_span[q].take()?;
    let span = spans.get_mut(idx)?;
    span.end_op_path = Some(vec![end_op_idx]);
    span.resolution = Some(resolution.to_string());
    Some(span.id.clone())
}

fn active_span_id(active_span: &[Option<usize>], spans: &[ErasureSpan], q: usize) -> Option<String> {
    active_span
        .get(q)
        .copied()
        .flatten()
        .and_then(|idx| spans.get(idx))
        .map(|s| s.id.clone())
}

fn onset_annotation(slot: usize, label: &str, span_id: String) -> Qp101Annotation {
    Qp101Annotation {
        kind: "marker".to_string(),
        target_slots: vec![slot],
        label: Some(label.to_string()),
        text: None,
        style: Some(Qp101AnnotationStyle {
            preset: Some("danger".to_string()),
            color: Some("#dc2626".to_string()),
            highlight: Some(true),
        }),
        tags: vec!["sample-trace".to_string()],
        context: Some(json!({
            "query_kind": "sample_trace",
            "annotation_kind": "noise",
            "visibility": "private",
            "span_id": span_id,
        })),
    }
}

fn step_rng(seed: u64, tag: &str, step_idx: usize, qubit: usize) -> StdRng {
    let mut hasher = Sha256::new();
    hasher.update(b"rstim-dual-rail-sws-v1\0");
    hasher.update(seed.to_le_bytes());
    hasher.update(tag.as_bytes());
    hasher.update((step_idx as u64).to_le_bytes());
    hasher.update((qubit as u64).to_le_bytes());
    let digest = hasher.finalize();
    let mut seed_bytes = [0u8; 32];
    seed_bytes.copy_from_slice(&digest[..32]);
    StdRng::from_seed(seed_bytes)
}

fn hex_bytes(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

/// Built-in compact Dual-Rail SWS pedagogical circuit (3 qubits: D0, D1, A0; 1 round + readout)
/// including DEPOLARIZE1, DEPOLARIZE2, ERASURE1, joint ERASURE2, CHECK, and direct M/MR measurement.
pub fn preset_dual_rail_parity_circuit() -> &'static str {
    "R 0 1 2\n\
     TICK\n\
     H 2\n\
     DEPOLARIZE1(0.01) 0 1 2\n\
     TICK\n\
     CZ 2 0\n\
     DEPOLARIZE2(0.01) 2 0\n\
     TICK\n\
     CZ 2 1\n\
     DEPOLARIZE2(0.01) 2 1\n\
     TICK\n\
     H 2\n\
     DEPOLARIZE1(0.01) 2\n\
     TICK\n\
     MR 2\n\
     DETECTOR(0, 0) rec[-1]\n\
     TICK\n\
     M 0 1\n\
     DETECTOR(0, 1) rec[-3] rec[-2] rec[-1]\n\
     OBSERVABLE_INCLUDE(0) rec[-2]\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_models_are_explicitly_distinguished() {
        let na = NeutralAtomLossModel;
        let dr = DualRailSwsModel::new(DualRailSwsProfile::default()).unwrap();

        assert_eq!(na.platform_id(), "neutral_atom");
        assert_eq!(na.defect_kind(), "atom_loss");
        assert_eq!(na.recovery_target(), RecoveryTarget::ResetZero);
        assert_eq!(na.skipped_two_qubit_policy(), SkippedTwoQubitPolicy::CleanSkip);

        assert_eq!(dr.platform_id(), "dual_rail_gu");
        assert_eq!(dr.defect_kind(), "dual_rail_vacuum");
        assert_eq!(dr.recovery_target(), RecoveryTarget::MaximallyMixed);
        assert_eq!(
            dr.skipped_two_qubit_policy(),
            SkippedTwoQubitPolicy::DepolarizingSpread
        );
    }

    #[test]
    fn dual_rail_session_injects_cz_loss_skips_next_cz_and_toggles_visibility() {
        let mut session = DualRailSwsSession::open(
            preset_dual_rail_parity_circuit(),
            DualRailSwsProfile {
                check_policy: DualRailCheckPolicy::Round,
                feedback_delay_ticks: 1,
                ..DualRailSwsProfile::default()
            },
            7,
        )
        .unwrap();

        let clean = session.view_snapshot().unwrap();
        assert_eq!(clean.spread_gate_count, 0);
        assert!(clean.spans.is_empty());

        // Find CZ(2, 0) and inject ControlLoss on ancilla q2 -> Gu Sec. III A spreads I/2 onto q1 at CZ(2, 1)!
        let cz_event = clean
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Erasure2 && e.qubits == vec![2, 0])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&cz_event, DualRailOutcome::ControlLoss)
            .unwrap();

        let priv_snap = session.view_snapshot().unwrap();
        assert_eq!(priv_snap.num_qubits, 3);
        assert_eq!(priv_snap.spread_gate_count, 1); // CZ(2, 1) spreads I/2 onto live D1
        assert_eq!(priv_snap.spans.len(), 2); // latent + pending_recovery
        assert_eq!(priv_snap.feedback_links.len(), 1);
        assert!(priv_snap.svg.contains("erasure-channel-node is-triggered"));
        assert!(priv_snap.svg.contains("erasure-spread-line"));
        assert!(priv_snap.svg.contains("partner-noise-ring"));
        assert!(priv_snap.svg.contains("classical-feedback-link"));
        assert!(priv_snap.svg.contains(">TP</text>"));
        assert!(priv_snap.svg.contains(">absorbed</text>"));

        // Override Gu spread outcome on CZ(2, 1) to X -> flips live data qubit D1!
        let spread_event = priv_snap
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::GuSpread && e.qubits == vec![2, 1])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&spread_event, DualRailOutcome::X)
            .unwrap();
        let spread_x = session.view_snapshot().unwrap();
        assert!(spread_x.svg.contains("I/2-&gt;X</text>"));

        // Switch to Public decoder view -> hides spread arrow, I/2->X, and absorbed
        session.set_visibility(SvgVisibility::Public);
        let pub_snap = session.view_snapshot().unwrap();
        assert!(pub_snap.svg.contains("backtrack-window"));
        assert!(pub_snap.svg.contains(">FLAG</text>"));
        assert!(!pub_snap.svg.contains("erasure-spread-line"));
        assert!(!pub_snap.svg.contains(">TP</text>"));
        assert!(!pub_snap.svg.contains(">absorbed</text>"));

        // Force False Negative on CHECK for q2 -> vacuum goes straight into MR(2) => INVALID readout!
        session.set_visibility(SvgVisibility::Private);
        let chk_q2 = priv_snap
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Check && e.qubits == vec![2])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&chk_q2, DualRailOutcome::Clean)
            .unwrap();
        let fn_snap = session.view_snapshot().unwrap();
        assert!(fn_snap.svg.contains(">FN!</text>"));
        assert!(fn_snap.svg.contains(">INVALID</text>"));

        // Undo restores back to TP check (no INVALID readout)
        assert!(session.undo());
        assert!(!session.view_snapshot().unwrap().svg.contains(">INVALID</text>"));

        // Switching policy to Twice catches q2 mid-round BEFORE CZ(2, 1), eliminating the Gu I/2 spread!
        session
            .set_profile(DualRailSwsProfile {
                check_policy: DualRailCheckPolicy::Twice,
                ..DualRailSwsProfile::default()
            })
            .unwrap();
        let twice_clean = session.view_snapshot().unwrap();
        let cz_twice = twice_clean
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Erasure2 && e.qubits == vec![2, 0])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&cz_twice, DualRailOutcome::ControlLoss)
            .unwrap();
        let twice_snap = session.view_snapshot().unwrap();
        assert_eq!(twice_snap.spread_gate_count, 0);
    }

    #[test]
    fn erasure1_joint_erasure2_depolarize_and_direct_readout_interactions() {
        let ch2 = Erasure2Channel::from_independent(0.2, 0.1).unwrap();
        assert!((ch2.p_ctrl - 0.18).abs() < 1e-12);
        assert!((ch2.p_targ - 0.08).abs() < 1e-12);
        assert!((ch2.p_both - 0.02).abs() < 1e-12);
        assert!(Erasure2Channel::new(0.5, 0.4, 0.2).is_err());

        let mut session = DualRailSwsSession::open(
            preset_dual_rail_parity_circuit(),
            DualRailSwsProfile {
                check_policy: DualRailCheckPolicy::Round,
                feedback_delay_ticks: 1,
                ..DualRailSwsProfile::default()
            },
            11,
        )
        .unwrap();

        let clean = session.view_snapshot().unwrap();
        // 1) Joint BothLoss on CZ(2, 0) + pre-gate ERASURE1 on q1 => CZ(2, 1) has both ends erased (no spread, DEP2 absorbed)
        let e2_20 = clean
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Erasure2 && e.qubits == vec![2, 0])
            .unwrap()
            .id
            .clone();
        let e1_q1 = clean
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Erasure1 && e.qubits == vec![1])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&e2_20, DualRailOutcome::BothLoss)
            .unwrap();
        session
            .set_override(&e1_q1, DualRailOutcome::SingleLoss)
            .unwrap();
        let joint_snap = session.view_snapshot().unwrap();
        assert!(joint_snap.svg.contains("erasure-channel-pair is-joint"));
        assert_eq!(joint_snap.spread_gate_count, 0);
        let dep2_21 = joint_snap
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Depolarize2 && e.qubits == vec![2, 1])
            .unwrap();
        assert_eq!(dep2_21.classification.as_deref(), Some("absorbed_in_vacuum"));
        assert!(!dep2_21.applicable);

        // 2) Direct measurement without CHECK (Readout policy) -> INVALID, then readout_fn=1 -> 0[vac]/1[vac]
        session
            .set_profile(DualRailSwsProfile {
                check_policy: DualRailCheckPolicy::Readout,
                readout_fn: 0.0,
                ..DualRailSwsProfile::default()
            })
            .unwrap();
        let ro_clean = session.view_snapshot().unwrap();
        let e1_q0 = ro_clean
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Erasure1 && e.qubits == vec![0])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&e1_q0, DualRailOutcome::SingleLoss)
            .unwrap();
        let ro_invalid = session.view_snapshot().unwrap();
        assert!(ro_invalid.svg.contains(">INVALID</text>"));
        assert!(!ro_invalid.backtrack_windows.is_empty());

        // Turn on readout_fn = 1.0 -> vacuum is missed by measurement and yields silent 0[vac]/1[vac]
        session
            .set_profile(DualRailSwsProfile {
                check_policy: DualRailCheckPolicy::Readout,
                readout_fn: 1.0,
                ..DualRailSwsProfile::default()
            })
            .unwrap();
        let ro_fn_clean = session.view_snapshot().unwrap();
        let e1_q0_fn = ro_fn_clean
            .events
            .iter()
            .find(|e| e.kind == DualRailSiteKind::Erasure1 && e.qubits == vec![0])
            .unwrap()
            .id
            .clone();
        session
            .set_override(&e1_q0_fn, DualRailOutcome::SingleLoss)
            .unwrap();
        let ro_fn_snap = session.view_snapshot().unwrap();
        assert!(ro_fn_snap.svg.contains("[vac]</text>"));
        assert!(!ro_fn_snap.svg.contains(">INVALID</text>"));
    }
}
