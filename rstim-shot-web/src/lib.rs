use rstim::erasure_model::{
    DualRailOutcome, DualRailSwsProfile, DualRailSwsSession, DualRailViewSnapshot,
    preset_dual_rail_parity_circuit,
};
use rstim::interactive_shot::{
    EditableShot, ExpansionLimits, NoiseEventId, NoiseOutcome, Pauli, Qp101TraceView, ViewSnapshot,
    render_qp101_trace_view,
};
use rstim::qp101_svg::SvgVisibility;

mod wasm_bindings;

pub use wasm_bindings::{WasmDualRailSession, WasmShotSession};

/// Target-independent state holder used by both the browser binding and native contract tests.
pub struct ShotSessionCore {
    shot: EditableShot,
    visibility: SvgVisibility,
}

impl ShotSessionCore {
    pub fn open(source: &str, seed: u64, limits: ExpansionLimits) -> Result<Self, String> {
        Ok(Self {
            shot: EditableShot::open(source, limits, seed)?,
            visibility: SvgVisibility::Private,
        })
    }

    pub fn set_visibility(&mut self, value: &str) -> Result<(), String> {
        self.visibility = parse_visibility(value)?;
        Ok(())
    }

    pub fn sample(&mut self, seed: u64) -> Result<(), String> {
        self.shot.sample(seed)
    }

    pub fn clear(&mut self, seed: u64) -> Result<(), String> {
        self.shot.clear(seed)
    }

    pub fn set_noise(&mut self, event_id: &str, outcome: &str) -> Result<(), String> {
        let event_id = NoiseEventId::decode(event_id)?;
        self.shot.set_noise(&event_id, parse_outcome(outcome)?)
    }

    pub fn restore_noise(&mut self, event_id: &str) -> Result<(), String> {
        let event_id = NoiseEventId::decode(event_id)?;
        self.shot.restore_noise(&event_id)
    }

    pub fn undo(&mut self) -> Result<bool, String> {
        self.shot.undo()
    }

    pub fn redo(&mut self) -> Result<bool, String> {
        self.shot.redo()
    }

    pub fn snapshot(&self) -> Result<ViewSnapshot, String> {
        self.shot.view_snapshot_with_visibility(self.visibility)
    }
}

pub fn render_qp101_trace_core(
    json_text: &str,
    visibility: &str,
) -> Result<Qp101TraceView, String> {
    render_qp101_trace_view(json_text, parse_visibility(visibility)?)
}

pub fn preset_dual_rail_circuit_core() -> &'static str {
    preset_dual_rail_parity_circuit()
}

/// Target-independent Dual-Rail SWS interactive session for browser WASM and native tests.
pub struct DualRailSessionCore {
    session: DualRailSwsSession,
}

impl DualRailSessionCore {
    pub fn open(source: &str, profile_json: &str, seed: u64) -> Result<Self, String> {
        let profile = parse_dual_rail_profile(profile_json)?;
        Ok(Self {
            session: DualRailSwsSession::open(source, profile, seed)?,
        })
    }

    pub fn sample(&mut self, seed: u64) {
        self.session.sample(seed);
    }

    pub fn clear(&mut self, seed: u64) {
        self.session.clear(seed);
    }

    pub fn set_override(&mut self, event_id: &str, outcome: &str) -> Result<(), String> {
        self.session
            .set_override(event_id, DualRailOutcome::parse(outcome)?)
    }

    pub fn restore_override(&mut self, event_id: &str) -> Result<(), String> {
        self.session.restore_override(event_id)
    }

    pub fn set_profile(&mut self, profile_json: &str) -> Result<(), String> {
        self.session.set_profile(parse_dual_rail_profile(profile_json)?)
    }

    pub fn set_visibility(&mut self, value: &str) -> Result<(), String> {
        self.session.set_visibility(parse_visibility(value)?);
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        self.session.undo()
    }

    pub fn redo(&mut self) -> bool {
        self.session.redo()
    }

    pub fn snapshot(&self) -> Result<DualRailViewSnapshot, String> {
        self.session.view_snapshot()
    }
}

fn parse_dual_rail_profile(profile_json: &str) -> Result<DualRailSwsProfile, String> {
    if profile_json.trim().is_empty() {
        return Ok(DualRailSwsProfile::default());
    }
    serde_json::from_str(profile_json)
        .map_err(|err| format!("invalid Dual-Rail SWS profile JSON: {err}"))
}

fn parse_visibility(value: &str) -> Result<SvgVisibility, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "private" => Ok(SvgVisibility::Private),
        "public" => Ok(SvgVisibility::Public),
        other => Err(format!(
            "unknown visibility {other:?}; expected private or public"
        )),
    }
}

fn parse_outcome(value: &str) -> Result<NoiseOutcome, String> {
    let normalized = value.trim().to_ascii_uppercase();
    match normalized.as_str() {
        "I" | "IDENTITY" | "NONE" => Ok(NoiseOutcome::Identity),
        "X" => Ok(NoiseOutcome::X),
        "Y" => Ok(NoiseOutcome::Y),
        "Z" => Ok(NoiseOutcome::Z),
        "LOST" | "LOSS" | "L" => Ok(NoiseOutcome::Lost),
        pair if pair.len() == 2 => {
            let mut chars = pair.chars();
            Ok(NoiseOutcome::PauliPair {
                first: parse_pauli(chars.next().unwrap())?,
                second: parse_pauli(chars.next().unwrap())?,
            })
        }
        other => Err(format!("unknown noise outcome {other:?}")),
    }
}

fn parse_pauli(value: char) -> Result<Pauli, String> {
    match value {
        'I' => Ok(Pauli::I),
        'X' => Ok(Pauli::X),
        'Y' => Ok(Pauli::Y),
        'Z' => Ok(Pauli::Z),
        other => Err(format!("unknown Pauli {other:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_session_contract_round_trips_browser_ids() {
        let mut session = ShotSessionCore::open(
            "REPEAT 2 {\n X_ERROR(0) 0\n M 0\n DETECTOR rec[-1]\n}\n",
            7,
            ExpansionLimits::default(),
        )
        .unwrap();
        let initial = session.snapshot().unwrap();
        let second_id = initial.shot.result.noise_events[1].id.clone();

        session.set_noise(&second_id, "X").unwrap();
        let edited = session.snapshot().unwrap();
        assert!(edited.shot.result.detectors[1].flipped);
        assert!(edited.svg.contains(&second_id));

        assert!(session.undo().unwrap());
        assert!(!session.snapshot().unwrap().shot.result.detectors[1].flipped);
        assert!(session.redo().unwrap());
        assert!(session.snapshot().unwrap().shot.result.detectors[1].flipped);
    }

    #[test]
    fn explicit_limits_reject_oversized_expansion_before_opening() {
        let error = ShotSessionCore::open(
            "REPEAT 3 {\n X_ERROR(0.1) 0\n}\n",
            1,
            ExpansionLimits {
                max_operations: 2,
                ..ExpansionLimits::default()
            },
        )
        .err()
        .unwrap();
        assert!(error.contains("exceeds limit 2"), "{error}");
    }

    #[test]
    fn session_lifecycle_forwards_sample_clear_and_restore() {
        let mut session = ShotSessionCore::open(
            "X_ERROR(1) 0\nM 0\nDETECTOR rec[-1]\n",
            1,
            ExpansionLimits::default(),
        )
        .unwrap();
        let event_id = session.snapshot().unwrap().shot.result.noise_events[0]
            .id
            .clone();

        session.sample(2).unwrap();
        session.clear(3).unwrap();
        session.set_noise(&event_id, "X").unwrap();
        session.restore_noise(&event_id).unwrap();
    }

    #[test]
    fn outcome_parser_accepts_aliases_and_rejects_invalid_paulis() {
        for identity in ["I", "identity", " none "] {
            assert_eq!(parse_outcome(identity).unwrap().label(), "I");
        }
        for (text, label) in [
            ("X", "X"),
            ("Y", "Y"),
            ("Z", "Z"),
            ("lost", "L"),
            ("loss", "L"),
            ("L", "L"),
            ("II", "II"),
            ("XX", "XX"),
            ("YY", "YY"),
            ("ZZ", "ZZ"),
        ] {
            assert_eq!(parse_outcome(text).unwrap().label(), label);
        }
        assert!(parse_outcome("QX").unwrap_err().contains("unknown Pauli"));
        assert!(parse_outcome("invalid").unwrap_err().contains("unknown noise outcome"));
    }

    #[test]
    fn visibility_toggle_and_qp101_trace_view_hide_private_truth_in_public_mode() {
        let mut session = ShotSessionCore::open(
            "R 0 1\nLOSS(1) 0\nH 0\nCX 0 1\nMRL 0\nM 1\nDETECTOR rec[-2]\n",
            7,
            ExpansionLimits::default(),
        )
        .unwrap();
        session.sample(7).unwrap();

        let private_snap = session.snapshot().unwrap();
        assert!(private_snap.svg.contains("erasure-span-latent"));
        assert!(private_snap.svg.contains("gate-skipped"));

        session.set_visibility("public").unwrap();
        let public_snap = session.snapshot().unwrap();
        assert!(public_snap.svg.contains("backtrack-window"));
        assert!(!public_snap.svg.contains("erasure-span-latent"));
        assert!(!public_snap.svg.contains("gate-skipped"));

        let qp101 = r##"{
          "standard": "QP101-ZY",
          "version": "1.0",
          "num_qubits": 2,
          "operations": [
            { "type": "gate", "gate": "R", "targets": [0, 1] },
            { "type": "gate", "gate": "CHECK", "targets": [0], "annotations": [{
              "kind": "marker",
              "target_slots": [0],
              "label": "FP!",
              "tags": ["sample-trace", "erasure-herald", "false_positive"],
              "context": {
                "annotation_kind": "erasure_herald",
                "classification": "false_positive",
                "public_flag": true,
                "private_erased": false,
                "public_label": "FLAG"
              }
            }] }
          ],
          "extensions": {
            "delayed_erasure": {
              "version": "1.0",
              "platform": "dual_rail_sws",
              "model_label": "Dual-Rail SWS",
              "spans": [],
              "backtrack_windows": [{
                "id": "bw0",
                "qubit": 0,
                "window_start_op_path": [0],
                "herald_op_path": [1]
              }]
            }
          }
        }"##;
        let priv_view = render_qp101_trace_core(qp101, "private").unwrap();
        assert!(priv_view.svg.contains(">FP!</text>"));
        let pub_view = render_qp101_trace_core(qp101, "public").unwrap();
        assert!(pub_view.svg.contains(">FLAG</text>"));
        assert!(!pub_view.svg.contains(">FP!</text>"));
        assert!(pub_view.svg.contains("backtrack-window"));
    }

    #[test]
    fn dual_rail_session_core_supports_overrides_profile_switch_and_visibility() {
        let mut session = DualRailSessionCore::open(
            preset_dual_rail_circuit_core(),
            r#"{"check_policy":"round","feedback_delay_ticks":1,"partner_noise":true}"#,
            7,
        )
        .unwrap();
        let initial = session.snapshot().unwrap();
        let cz_event = initial
            .events
            .iter()
            .find(|e| {
                e.kind == rstim::erasure_model::DualRailSiteKind::Erasure2 && e.qubits == vec![2, 0]
            })
            .unwrap()
            .id
            .clone();
        session.set_override(&cz_event, "control_loss").unwrap();
        let priv_snap = session.snapshot().unwrap();
        assert!(priv_snap.svg.contains("data-dual-rail-event-id"));
        assert!(priv_snap.svg.contains("erasure-channel-node is-triggered"));
        assert!(priv_snap.svg.contains("erasure-spread-line"));
        assert!(priv_snap.svg.contains("check-meter-arc"));
        assert!(priv_snap.svg.contains("classical-feedback-link"));
        assert!(priv_snap.svg.contains("partner-noise-ring"));
        assert!(priv_snap.svg.contains(">absorbed</text>"));
        assert_eq!(priv_snap.spread_gate_count, 1);

        let spread_event = priv_snap
            .events
            .iter()
            .find(|e| e.kind == rstim::erasure_model::DualRailSiteKind::GuSpread)
            .unwrap()
            .id
            .clone();
        session.set_override(&spread_event, "x").unwrap();
        assert!(session.snapshot().unwrap().svg.contains("I/2-&gt;X</text>"));

        session.set_visibility("public").unwrap();
        let pub_snap = session.snapshot().unwrap();
        assert!(pub_snap.svg.contains("backtrack-window"));
        assert!(!pub_snap.svg.contains("erasure-spread-line"));

        assert!(session.undo());
        assert!(session.redo());

        // Joint 2-qubit BothLoss, 1-qubit ERASURE1, and DEPOLARIZE1 Pauli overrides
        session.set_visibility("private").unwrap();
        session.set_override(&cz_event, "both_loss").unwrap();
        let both_snap = session.snapshot().unwrap();
        assert!(both_snap.svg.contains("erasure-channel-pair is-joint"));

        let dep1_q1 = both_snap
            .events
            .iter()
            .find(|e| {
                e.kind == rstim::erasure_model::DualRailSiteKind::Depolarize1
                    && e.qubits == vec![1]
            })
            .unwrap()
            .id
            .clone();
        session.set_override(&dep1_q1, "x").unwrap();
        assert!(session.snapshot().unwrap().svg.contains(">X</text>"));

        let e1_event = both_snap
            .events
            .iter()
            .find(|e| {
                e.kind == rstim::erasure_model::DualRailSiteKind::Erasure1 && e.qubits == vec![1]
            })
            .unwrap()
            .id
            .clone();
        session.set_override(&e1_event, "single_loss").unwrap();
        let e1_snap = session.snapshot().unwrap();
        assert_eq!(e1_snap.spread_gate_count, 0); // both q2 and q1 erased at CZ(2,1)

        session
            .set_profile(r#"{"check_policy":"twice","feedback_delay_ticks":0}"#)
            .unwrap();
        assert_eq!(session.snapshot().unwrap().spread_gate_count, 0);
    }
}
