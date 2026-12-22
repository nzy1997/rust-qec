use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SampleTrace {
    pub noise_events: Vec<NoiseEvent>,
    pub measurement_events: Vec<MeasurementEvent>,
    pub detector_events: Vec<DetectorEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gate_effects: Vec<GateEffectEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub erasure_spans: Vec<ErasureSpan>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub herald_events: Vec<HeraldCheckEvent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backtrack_windows: Vec<BacktrackWindow>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub feedback_links: Vec<FeedbackLink>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedbackLink {
    pub id: String,
    pub qubit: u32,
    pub check_op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub check_repeat_iterations: Vec<u64>,
    pub recovery_op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recovery_repeat_iterations: Vec<u64>,
    #[serde(default)]
    pub is_false_positive: bool,
    #[serde(default)]
    pub delay_ticks: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceVisibility {
    Private,
    Public,
}

impl Default for TraceVisibility {
    fn default() -> Self {
        Self::Private
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErasureSpanPhase {
    Latent,
    PendingRecovery,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErasureSpan {
    pub id: String,
    pub qubit: u32,
    pub defect_kind: String,
    pub phase: ErasureSpanPhase,
    #[serde(default)]
    pub visibility: TraceVisibility,
    pub start_op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start_repeat_iterations: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_op_path: Option<Vec<usize>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub end_repeat_iterations: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateEffectKind {
    Skipped,
    PartnerNoise,
    Backaction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateEffectEvent {
    pub op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeat_iterations: Vec<u64>,
    pub instr_name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_slots: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_qubits: Vec<u32>,
    pub effect: GateEffectKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub caused_by_qubits: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default)]
    pub visibility: TraceVisibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeraldClassification {
    TruePositive,
    TrueNegative,
    FalsePositive,
    FalseNegative,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeraldCheckEvent {
    pub op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repeat_iterations: Vec<u64>,
    pub instr_name: String,
    pub target_slot: usize,
    pub target_qubit: u32,
    pub classification: HeraldClassification,
    pub public_flag: bool,
    pub private_erased: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacktrackWindow {
    pub id: String,
    pub qubit: u32,
    pub window_start_op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub window_start_repeat_iterations: Vec<u64>,
    pub herald_op_path: Vec<usize>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub herald_repeat_iterations: Vec<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub causal_span_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoiseEvent {
    pub op_path: Vec<usize>,
    pub repeat_iterations: Vec<u64>,
    pub instr_name: String,
    pub target_slots: Vec<usize>,
    pub target_qubits: Vec<u32>,
    pub occurred: bool,
    pub branch_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeasurementEvent {
    pub op_path: Vec<usize>,
    pub repeat_iterations: Vec<u64>,
    pub target_slot: usize,
    pub target_qubit: u32,
    pub instr_name: String,
    pub measurement_index: usize,
    pub bit: bool,
    pub loss_cause: bool,
    pub component: MeasurementComponent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectorEvent {
    pub op_path: Vec<usize>,
    pub repeat_iterations: Vec<u64>,
    pub detector_index: usize,
    pub flipped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasurementComponent {
    Value,
    LossFlag,
}
