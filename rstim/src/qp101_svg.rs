use std::collections::{BTreeMap, HashSet};

use crate::interactive_shot::{CircuitDigest, NoiseEventId, NoiseSiteId};
use crate::qp101::{
    DelayedErasureExtension, Qp101Annotation, Qp101Display, Qp101Document, Qp101Operation,
    Qp101PauliBasis, Qp101TargetRef, parse_delayed_erasure_extension,
};
use crate::sample_trace::{BacktrackWindow, ErasureSpan, ErasureSpanPhase, FeedbackLink};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SvgVisibility {
    #[default]
    Private,
    Public,
}

const LEFT_MARGIN: i32 = 56;
const RIGHT_MARGIN: i32 = 24;
const TOP_MARGIN: i32 = 56;
const BOTTOM_MARGIN: i32 = 32;
const LANE_GAP: i32 = 88;
const COLUMN_GAP: i32 = 72;
const GATE_WIDTH: i32 = 38;
const GATE_HEIGHT: i32 = 28;
const ANNOTATION_LINE_GAP: i32 = 12;
const BELOW_GATE_TEXT_BOTTOM_PAD: i32 = 4;
const ABOVE_GATE_TEXT_GAP: i32 = 8;
const SOURCE_GATE_MIN_WIDTH: i32 = 64;
const SOURCE_GATE_TEXT_PAD: i32 = 24;
const SOURCE_GATE_CHAR_WIDTH: i32 = 6;
const SOURCE_OPERATION_MIN_COLUMN_SPAN: usize = 2;
const REPEAT_GROUP_TOP_PAD: i32 = 8;
const REPEAT_GROUP_BOTTOM_PAD: i32 = 8;
const REPEAT_GROUP_X_PAD: i32 = 4;
const REPEAT_GROUP_LABEL_X_PAD: i32 = 8;
const REPEAT_GROUP_LABEL_DEPTH_STAGGER: i32 = 16;
const REPEAT_GROUP_LABEL_GATE_GAP: i32 = 4;
const REPEAT_LABEL_TOP_RESERVE: i32 = 16;
const REPEAT_ANNOTATION_LINE_OFFSET: usize = 1;

#[derive(Debug, Clone)]
struct MeasurementTarget {
    lane: usize,
    target_slot: usize,
    first_index: usize,
    output_count: usize,
}

impl MeasurementTarget {
    fn anchor(&self) -> String {
        if self.output_count == 1 {
            format!("m{}", self.first_index)
        } else {
            format!(
                "m{}-m{}",
                self.first_index,
                self.first_index + self.output_count - 1
            )
        }
    }
}

#[derive(Debug, Clone)]
struct MeasurementRecord {
    index: usize,
    lane: usize,
}

impl MeasurementRecord {
    fn anchor(&self) -> String {
        format!("m{}", self.index)
    }
}

#[derive(Debug, Clone)]
struct RepeatGroupSpan {
    count: u64,
    start_column: usize,
    end_column: usize,
    iteration_starts: Vec<usize>,
    depth: usize,
}

#[derive(Debug, Default)]
struct RenderState {
    next_measurement_index: usize,
    next_detector_index: usize,
    measurements: Vec<MeasurementRecord>,
    repeat_groups: Vec<RepeatGroupSpan>,
    repeat_depth: usize,
    next_observable_sequence: usize,
    seen_observables: HashSet<u32>,
    interaction_digest: Option<CircuitDigest>,
    visibility: SvgVisibility,
    op_x: BTreeMap<(Vec<usize>, Vec<u64>, Option<usize>), (i32, i32)>,
    max_x: i32,
}

impl RenderState {
    fn record_op_x(&mut self, op_path: &[usize], repeat_iterations: &[u64], lane: Option<usize>, x: i32) {
        self.max_x = self.max_x.max(x);
        for key_lane in [lane, None] {
            let key = (op_path.to_vec(), repeat_iterations.to_vec(), key_lane);
            self.op_x
                .entry(key)
                .and_modify(|(min_x, max_x)| {
                    *min_x = (*min_x).min(x);
                    *max_x = (*max_x).max(x);
                })
                .or_insert((x, x));
        }
    }

    fn lookup_op_x(&self, op_path: &[usize], repeat_iterations: &[u64], lane: usize) -> Option<(i32, i32)> {
        self.op_x
            .get(&(op_path.to_vec(), repeat_iterations.to_vec(), Some(lane)))
            .or_else(|| self.op_x.get(&(op_path.to_vec(), repeat_iterations.to_vec(), None)))
            .copied()
    }
}

struct OperationLayerEntry<'a> {
    op: &'a Qp101Operation,
    op_path: Vec<usize>,
    repeat_iterations: Vec<u64>,
}

#[derive(Debug, Clone)]
struct NoiseInteraction {
    site_id: String,
    event_id: String,
}

#[derive(Debug, Clone, Copy)]
struct LaneSpan {
    min: usize,
    max: usize,
}

impl LaneSpan {
    fn from_lanes(lanes: &[usize], num_qubits: usize) -> Self {
        if lanes.is_empty() {
            return LaneSpan {
                min: 0,
                max: num_qubits.saturating_sub(1),
            };
        }
        LaneSpan {
            min: *lanes.iter().min().expect("checked non-empty"),
            max: *lanes.iter().max().expect("checked non-empty"),
        }
    }

    fn conflicts(self, other: LaneSpan) -> bool {
        self.min <= other.max && other.min <= self.max
    }
}

enum LayerItem<'a> {
    Operation {
        op: &'a Qp101Operation,
        repeat_iterations: Vec<u64>,
        filter_repeat_annotations: bool,
        measurement_flip_interactions: Vec<NoiseInteraction>,
    },
    ControlledPair {
        gate: &'a str,
        control_lane: usize,
        target_lane: usize,
        control_slot: usize,
        target_slot: usize,
        annotations: Vec<&'a Qp101Annotation>,
    },
    SwapPair {
        lane_a: usize,
        lane_b: usize,
        slot_a: usize,
        slot_b: usize,
        annotations: Vec<&'a Qp101Annotation>,
    },
    NoiseBox {
        gate: &'a str,
        params: &'a [f64],
        lane: usize,
        annotations: Vec<&'a Qp101Annotation>,
        interaction: Option<NoiseInteraction>,
    },
    NoisePair {
        gate: &'a str,
        params: &'a [f64],
        lane_a: usize,
        lane_b: usize,
        annotations: Vec<&'a Qp101Annotation>,
        interaction: Option<NoiseInteraction>,
    },
    NoiseFallback {
        gate: &'a str,
        params: &'a [f64],
        lanes: Vec<usize>,
        raw_targets: Vec<Qp101TargetRef>,
        annotations: Vec<Qp101Annotation>,
        interaction: Option<NoiseInteraction>,
    },
}

struct SourceLayerItem {
    lane: usize,
    label: String,
    source: String,
    annotations: Vec<Qp101Annotation>,
    highlighted: bool,
    column_span: usize,
    interaction: Option<(&'static str, String)>,
}

impl LayerItem<'_> {
    fn span(&self, num_qubits: usize) -> Result<LaneSpan, String> {
        match self {
            LayerItem::Operation { op, .. } => operation_lane_span(op, num_qubits),
            LayerItem::ControlledPair {
                control_lane,
                target_lane,
                ..
            } => Ok(LaneSpan {
                min: (*control_lane).min(*target_lane),
                max: (*control_lane).max(*target_lane),
            }),
            LayerItem::SwapPair { lane_a, lane_b, .. } => Ok(LaneSpan {
                min: (*lane_a).min(*lane_b),
                max: (*lane_a).max(*lane_b),
            }),
            LayerItem::NoiseBox { lane, .. } => Ok(LaneSpan {
                min: *lane,
                max: *lane,
            }),
            LayerItem::NoisePair { lane_a, lane_b, .. } => Ok(LaneSpan {
                min: (*lane_a).min(*lane_b),
                max: (*lane_a).max(*lane_b),
            }),
            LayerItem::NoiseFallback { lanes, .. } => Ok(LaneSpan::from_lanes(lanes, num_qubits)),
        }
    }
}

pub fn render_svg(doc: &Qp101Document) -> Result<String, String> {
    render_svg_internal(doc, None, SvgVisibility::Private)
}

pub fn render_svg_with_visibility(
    doc: &Qp101Document,
    visibility: SvgVisibility,
) -> Result<String, String> {
    render_svg_internal(doc, None, visibility)
}

pub fn render_svg_interactive(
    doc: &Qp101Document,
    circuit_digest: CircuitDigest,
) -> Result<String, String> {
    render_svg_internal(doc, Some(circuit_digest), SvgVisibility::Private)
}

pub fn render_svg_interactive_with_visibility(
    doc: &Qp101Document,
    circuit_digest: CircuitDigest,
    visibility: SvgVisibility,
) -> Result<String, String> {
    render_svg_internal(doc, Some(circuit_digest), visibility)
}

fn render_svg_internal(
    doc: &Qp101Document,
    interaction_digest: Option<CircuitDigest>,
    visibility: SvgVisibility,
) -> Result<String, String> {
    if doc.num_qubits == 0 {
        return Err("cannot render QP101 SVG with num_qubits = 0".to_string());
    }

    let delayed = parse_delayed_erasure_extension(doc);
    let visible_columns = count_visible_columns(&doc.operations, doc.num_qubits)?.max(1);
    let width = LEFT_MARGIN + RIGHT_MARGIN + (visible_columns as i32 + 1) * COLUMN_GAP;
    let top_reserve = repeat_label_top_reserve(&doc.operations)
        .max(delayed_erasure_top_reserve(delayed.as_ref()));
    let height = svg_height(doc)? + top_reserve;
    let mut out = String::new();

    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" data-visibility=\"{}\">\n",
        visibility_token(visibility)
    ));
    out.push_str(
        "<g class=\"qp101-svg\" fill=\"none\" font-family=\"monospace\" font-size=\"14\">\n",
    );
    let mut operation_out = String::new();
    let mut column = 0usize;
    let mut state = RenderState {
        interaction_digest,
        visibility,
        ..RenderState::default()
    };
    render_operations(
        &mut operation_out,
        &doc.operations,
        doc.num_qubits,
        &mut column,
        &mut state,
        &[],
        &[],
    )?;
    if top_reserve > 0 {
        out.push_str(&format!(
            "<g class=\"qp101-content\" transform=\"translate(0 {top_reserve})\">\n"
        ));
    }
    render_repeat_backgrounds(&mut out, &state.repeat_groups, doc.num_qubits);
    render_wires(
        &mut out,
        doc.num_qubits,
        width,
        delayed.as_ref().map(|ext| &ext.qubit_labels),
    );
    if let Some(ext) = delayed.as_ref() {
        render_delayed_erasure_backgrounds(&mut out, ext, &state, width);
    }
    out.push_str(&operation_out);
    if let Some(ext) = delayed.as_ref() {
        render_feedback_links(&mut out, ext, &state);
    }
    if top_reserve > 0 {
        out.push_str("</g>\n");
    }
    if let Some(ext) = delayed.as_ref() {
        render_delayed_erasure_header(&mut out, ext, visibility);
    }
    render_repeat_labels(&mut out, &state.repeat_groups, doc.num_qubits, top_reserve);
    out.push_str("</g>\n</svg>\n");
    Ok(out)
}

fn repeat_label_top_reserve(ops: &[Qp101Operation]) -> i32 {
    if ops
        .iter()
        .any(|op| matches!(op, Qp101Operation::Repeat { .. }))
    {
        REPEAT_LABEL_TOP_RESERVE
    } else {
        0
    }
}

fn delayed_erasure_top_reserve(delayed: Option<&DelayedErasureExtension>) -> i32 {
    if delayed.is_some_and(|ext| ext.feedback_links.iter().any(|link| link.qubit == 0)) {
        REPEAT_LABEL_TOP_RESERVE
    } else {
        0
    }
}

fn count_visible_columns(ops: &[Qp101Operation], num_qubits: usize) -> Result<usize, String> {
    let mut state = RenderState::default();
    count_visible_columns_with_state(ops, num_qubits, &mut state)
}

fn count_visible_columns_with_state(
    ops: &[Qp101Operation],
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<usize, String> {
    let mut total = 0usize;
    let mut layer = Vec::new();
    let mut source_layer = Vec::new();
    for op in ops {
        match op {
            Qp101Operation::QubitCoords { .. } | Qp101Operation::ShiftCoords { .. } => {}
            Qp101Operation::Tick { .. } | Qp101Operation::Annotation { .. } => {
                count_and_clear_operation_layer(&mut total, &mut layer, num_qubits, state)?;
                count_and_clear_source_layer(&mut total, &mut source_layer, num_qubits, state)?;
                total = total.saturating_add(1);
            }
            Qp101Operation::Detector { .. } | Qp101Operation::ObservableInclude { .. } => {
                count_and_clear_operation_layer(&mut total, &mut layer, num_qubits, state)?;
                source_layer.push(op);
            }
            Qp101Operation::Gate { .. } | Qp101Operation::Noise { .. } => {
                count_and_clear_source_layer(&mut total, &mut source_layer, num_qubits, state)?;
                layer.push(op);
            }
            Qp101Operation::Repeat { count, body, .. } => {
                count_and_clear_operation_layer(&mut total, &mut layer, num_qubits, state)?;
                count_and_clear_source_layer(&mut total, &mut source_layer, num_qubits, state)?;
                for _ in 0..*count {
                    total = total
                        .saturating_add(count_visible_columns_with_state(body, num_qubits, state)?);
                }
            }
        }
    }
    count_and_clear_operation_layer(&mut total, &mut layer, num_qubits, state)?;
    count_and_clear_source_layer(&mut total, &mut source_layer, num_qubits, state)?;
    Ok(total)
}

fn count_and_clear_operation_layer(
    total: &mut usize,
    layer: &mut Vec<&Qp101Operation>,
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<(), String> {
    *total = total.saturating_add(count_operation_layer_columns(layer, num_qubits)?);
    for op in layer.drain(..) {
        advance_measurement_state_for_count(op, num_qubits, state)?;
    }
    Ok(())
}

fn count_and_clear_source_layer(
    total: &mut usize,
    layer: &mut Vec<&Qp101Operation>,
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<(), String> {
    *total = total.saturating_add(count_source_layer_columns(layer, num_qubits, state)?);
    layer.clear();
    Ok(())
}

fn count_source_layer_columns(
    layer: &[&Qp101Operation],
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<usize, String> {
    let mut column_spans: Vec<Vec<LaneSpan>> = Vec::new();
    for op in layer {
        let entry = OperationLayerEntry {
            op,
            op_path: Vec::new(),
            repeat_iterations: Vec::new(),
        };
        let item = source_layer_item(&entry, num_qubits, state)?;
        let span = LaneSpan {
            min: item.lane,
            max: item.lane,
        };
        let assigned_column =
            first_non_conflicting_column_with_width(&column_spans, span, item.column_span);
        reserve_column_span(&mut column_spans, assigned_column, item.column_span, span);
    }
    Ok(column_spans.len())
}

fn advance_measurement_state_for_count(
    op: &Qp101Operation,
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<(), String> {
    match op {
        Qp101Operation::Gate {
            gate,
            targets,
            raw_targets,
            ..
        } => {
            let _ = measurement_targets(gate, targets, raw_targets.as_deref(), num_qubits, state)?;
        }
        Qp101Operation::Noise {
            gate, raw_targets, ..
        } => {
            let _ = measurement_targets(gate, &[], Some(raw_targets), num_qubits, state)?;
        }
        _ => {}
    }
    Ok(())
}

fn count_operation_layer_columns(
    layer: &[&Qp101Operation],
    num_qubits: usize,
) -> Result<usize, String> {
    let mut column_spans: Vec<Vec<LaneSpan>> = Vec::new();
    let mut lane_next_columns = vec![0usize; num_qubits];
    for op in layer {
        let entry = OperationLayerEntry {
            op,
            op_path: Vec::new(),
            repeat_iterations: Vec::new(),
        };
        let mut placements = Vec::new();
        for item in operation_layer_items(&entry, num_qubits, None)? {
            let span = item.span(num_qubits)?;
            let earliest_column = earliest_column_for_span(&lane_next_columns, span);
            let assigned_column =
                first_non_conflicting_column_from(&column_spans, span, earliest_column);
            if assigned_column == column_spans.len() {
                column_spans.push(Vec::new());
            }
            column_spans[assigned_column].push(span);
            placements.push((span, assigned_column));
        }
        for (span, assigned_column) in placements {
            advance_lanes_after_placement(&mut lane_next_columns, span, assigned_column);
        }
    }
    Ok(column_spans.len())
}

fn svg_height(doc: &Qp101Document) -> Result<i32, String> {
    let base_height = base_svg_height(doc.num_qubits);
    let Some(max_text_baseline) =
        max_rendered_below_gate_text_baseline(&doc.operations, doc.num_qubits)?
    else {
        return Ok(base_height);
    };

    Ok(base_height.max(max_text_baseline + BELOW_GATE_TEXT_BOTTOM_PAD))
}

fn base_svg_height(num_qubits: usize) -> i32 {
    TOP_MARGIN + BOTTOM_MARGIN + (num_qubits.saturating_sub(1) as i32) * LANE_GAP
}

fn max_rendered_below_gate_text_baseline(
    ops: &[Qp101Operation],
    num_qubits: usize,
) -> Result<Option<i32>, String> {
    let mut state = RenderState::default();
    max_rendered_below_gate_text_baseline_with_state(ops, num_qubits, &mut state)
}

fn max_rendered_below_gate_text_baseline_with_state(
    ops: &[Qp101Operation],
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<Option<i32>, String> {
    let mut max_baseline = None;
    for op in ops {
        match op {
            Qp101Operation::QubitCoords { .. } | Qp101Operation::ShiftCoords { .. } => {}
            Qp101Operation::Tick { annotations } => {
                update_max_baseline_from_annotations(&mut max_baseline, &[0usize], annotations, 0);
            }
            Qp101Operation::Gate {
                gate,
                targets,
                controls,
                raw_targets,
                annotations,
                ..
            } => {
                let lanes = if let Some(raw_targets) = raw_targets {
                    raw_target_lanes(raw_targets, num_qubits, gate)?
                } else {
                    gate_lanes(targets, controls, num_qubits, gate)?
                };
                let measurement_targets =
                    measurement_targets(gate, targets, raw_targets.as_deref(), num_qubits, state)?;
                for target in &measurement_targets {
                    update_max_baseline(&mut max_baseline, below_gate_text_y(target.lane));
                }
                update_max_baseline_from_below_annotations(
                    &mut max_baseline,
                    &lanes,
                    annotations,
                    usize::from(!measurement_targets.is_empty()),
                );
            }
            Qp101Operation::Noise {
                gate,
                params,
                raw_targets,
                annotations,
                ..
            } => {
                let lanes = raw_target_lanes(raw_targets, num_qubits, gate)?;
                let measurement_targets =
                    measurement_targets(gate, &[], Some(raw_targets), num_qubits, state)?;
                for target in &measurement_targets {
                    update_max_baseline(&mut max_baseline, below_gate_text_y(target.lane));
                }
                let param_line_offset = usize::from(!measurement_targets.is_empty());
                if !params.is_empty() {
                    update_max_baseline(
                        &mut max_baseline,
                        below_gate_text_y_with_offset(
                            lanes.first().copied().unwrap_or(0),
                            param_line_offset,
                        ),
                    );
                }
                update_max_baseline_from_below_annotations(
                    &mut max_baseline,
                    &lanes,
                    annotations,
                    param_line_offset + usize::from(!params.is_empty()),
                );
            }
            Qp101Operation::Repeat {
                count,
                body,
                annotations,
            } => {
                update_max_baseline_from_annotations(
                    &mut max_baseline,
                    &[0usize],
                    annotations,
                    REPEAT_ANNOTATION_LINE_OFFSET,
                );
                for _ in 0..*count {
                    if let Some(body_baseline) =
                        max_rendered_below_gate_text_baseline_with_state(body, num_qubits, state)?
                    {
                        update_max_baseline(&mut max_baseline, body_baseline);
                    }
                }
            }
            Qp101Operation::Detector {
                sources,
                annotations,
                ..
            } => {
                let source = source_label(sources, &state.measurements, num_qubits);
                update_max_baseline(&mut max_baseline, below_gate_text_y(source.host_lane));
                update_max_baseline_from_below_annotations(
                    &mut max_baseline,
                    &[source.host_lane],
                    annotations,
                    1,
                );
                state.next_detector_index += 1;
            }
            Qp101Operation::ObservableInclude {
                sources,
                annotations,
                ..
            } => {
                let source = source_label(sources, &state.measurements, num_qubits);
                update_max_baseline(&mut max_baseline, below_gate_text_y(source.host_lane));
                update_max_baseline_from_below_annotations(
                    &mut max_baseline,
                    &[source.host_lane],
                    annotations,
                    1,
                );
            }
            Qp101Operation::Annotation { annotations, .. } => {
                update_max_baseline_from_below_annotations(
                    &mut max_baseline,
                    &[0usize],
                    annotations,
                    0,
                );
            }
        }
    }
    Ok(max_baseline)
}

fn update_max_baseline_from_annotations(
    max_baseline: &mut Option<i32>,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
) {
    if let Some(baseline) = max_annotation_baseline(lanes, annotations, line_offset) {
        update_max_baseline(max_baseline, baseline);
    }
}

fn update_max_baseline_from_below_annotations(
    max_baseline: &mut Option<i32>,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
) {
    let below_count = annotations
        .iter()
        .filter(|annotation| !is_sample_annotation(annotation))
        .count();
    if below_count == 0 {
        return;
    }
    let base_lane = lanes.first().copied().unwrap_or(0);
    let baseline =
        below_gate_text_y(base_lane) + (line_offset + below_count - 1) as i32 * ANNOTATION_LINE_GAP;
    update_max_baseline(max_baseline, baseline);
}

fn max_annotation_baseline(
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
) -> Option<i32> {
    if annotations.is_empty() {
        return None;
    }
    let base_lane = lanes.first().copied().unwrap_or(0);
    Some(
        below_gate_text_y(base_lane)
            + (line_offset + annotations.len() - 1) as i32 * ANNOTATION_LINE_GAP,
    )
}

fn update_max_baseline(max_baseline: &mut Option<i32>, baseline: i32) {
    *max_baseline = Some(max_baseline.map_or(baseline, |current| current.max(baseline)));
}

fn render_wires(
    out: &mut String,
    num_qubits: usize,
    width: i32,
    qubit_labels: Option<&BTreeMap<String, String>>,
) {
    for q in 0..num_qubits {
        let y = lane_y(q);
        let default_label = format!("q{q}");
        let label = qubit_labels
            .and_then(|labels| labels.get(&q.to_string()))
            .map(String::as_str)
            .unwrap_or(&default_label);
        out.push_str(&format!(
            "<text x=\"8\" y=\"{}\" fill=\"#20252d\" dominant-baseline=\"middle\">{}</text>\n",
            y,
            escape_xml(label)
        ));
        out.push_str(&format!(
            "<line class=\"wire\" x1=\"{LEFT_MARGIN}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" stroke=\"#667085\" stroke-width=\"1\" />\n",
            width - RIGHT_MARGIN
        ));
    }
}

fn visibility_token(visibility: SvgVisibility) -> &'static str {
    match visibility {
        SvgVisibility::Private => "private",
        SvgVisibility::Public => "public",
    }
}

fn render_delayed_erasure_header(
    out: &mut String,
    ext: &DelayedErasureExtension,
    visibility: SvgVisibility,
) {
    let view_label = match visibility {
        SvgVisibility::Private => "Private Truth View",
        SvgVisibility::Public => "Public Decoder View",
    };
    let header_text = match ext.model_label.as_deref() {
        Some(model) if !model.is_empty() => format!("{model} · {view_label}"),
        _ => view_label.to_string(),
    };
    let fill = match visibility {
        SvgVisibility::Private => "#991b1b",
        SvgVisibility::Public => "#0369a1",
    };
    out.push_str(&format!(
        "<text class=\"diagram-subtitle\" x=\"{LEFT_MARGIN}\" y=\"16\" fill=\"{fill}\" font-size=\"11\" font-weight=\"600\" data-visibility=\"{}\">{}</text>\n",
        visibility_token(visibility),
        escape_xml(&header_text)
    ));
}

fn render_delayed_erasure_backgrounds(
    out: &mut String,
    ext: &DelayedErasureExtension,
    state: &RenderState,
    width: i32,
) {
    match state.visibility {
        SvgVisibility::Private => {
            for span in &ext.spans {
                render_erasure_span(out, span, state, width);
            }
        }
        SvgVisibility::Public => {
            for window in &ext.backtrack_windows {
                render_backtrack_window(out, window, state);
            }
        }
    }
}

fn render_erasure_span(
    out: &mut String,
    span: &ErasureSpan,
    state: &RenderState,
    width: i32,
) {
    let lane = span.qubit as usize;
    let Some((start_min, _)) = state.lookup_op_x(
        &span.start_op_path,
        &span.start_repeat_iterations,
        lane,
    ) else {
        return;
    };
    let end_max = span
        .end_op_path
        .as_deref()
        .and_then(|end_path| state.lookup_op_x(end_path, &span.end_repeat_iterations, lane))
        .map(|(_, max_x)| max_x)
        .unwrap_or_else(|| (width - RIGHT_MARGIN - 8).max(start_min + GATE_WIDTH / 2));
    let x1 = start_min - GATE_WIDTH / 2 - 4;
    let x2 = (end_max + GATE_WIDTH / 2 + 4).max(x1 + GATE_WIDTH);
    let y = lane_y(lane);
    let band_height = 36;
    let top = y - band_height / 2;
    let (phase_class, fill, fill_opacity, stroke, dash) = match span.phase {
        ErasureSpanPhase::Latent => ("erasure-span-latent", "#fee2e2", "0.70", "#dc2626", ""),
        ErasureSpanPhase::PendingRecovery => (
            "erasure-span-pending",
            "#fef3c7",
            "0.78",
            "#d97706",
            " stroke-dasharray=\"5 3\"",
        ),
    };
    out.push_str(&format!(
        "<g class=\"erasure-span {phase_class}\" data-span-id=\"{}\" data-defect-kind=\"{}\" data-qubit=\"{}\" data-visibility=\"private\">\n",
        escape_xml(&span.id),
        escape_xml(&span.defect_kind),
        span.qubit,
    ));
    out.push_str(&format!(
        "<rect x=\"{x1}\" y=\"{top}\" width=\"{}\" height=\"{band_height}\" rx=\"6\" ry=\"6\" fill=\"{fill}\" fill-opacity=\"{fill_opacity}\" stroke=\"{stroke}\" stroke-width=\"1.2\"{dash} />\n",
        x2 - x1
    ));
    if let Some(label) = span.label.as_deref()
        && x2 - x1 >= 48
    {
        let label_x = x1 + 6;
        let label_y = top + band_height + 10;
        out.push_str(&format!(
            "<text class=\"erasure-span-label\" x=\"{label_x}\" y=\"{label_y}\" fill=\"{stroke}\" text-anchor=\"start\" font-size=\"10\">{}</text>\n",
            escape_xml(label)
        ));
    }
    out.push_str("</g>\n");
}

fn render_backtrack_window(
    out: &mut String,
    window: &BacktrackWindow,
    state: &RenderState,
) {
    let lane = window.qubit as usize;
    let Some((start_min, _)) = state.lookup_op_x(
        &window.window_start_op_path,
        &window.window_start_repeat_iterations,
        lane,
    ) else {
        return;
    };
    let Some((_, end_max)) = state.lookup_op_x(
        &window.herald_op_path,
        &window.herald_repeat_iterations,
        lane,
    ) else {
        return;
    };
    let x1 = start_min - GATE_WIDTH / 2 - 4;
    let x2 = (end_max + GATE_WIDTH / 2 + 4).max(x1 + GATE_WIDTH);
    let y = lane_y(lane);
    let band_height = 40;
    let top = y - band_height / 2;
    out.push_str(&format!(
        "<g class=\"backtrack-window\" data-window-id=\"{}\" data-qubit=\"{}\" data-visibility=\"public\">\n",
        escape_xml(&window.id),
        window.qubit,
    ));
    out.push_str(&format!(
        "<rect x=\"{x1}\" y=\"{top}\" width=\"{}\" height=\"{band_height}\" rx=\"6\" ry=\"6\" fill=\"#e0f2fe\" fill-opacity=\"0.68\" stroke=\"#0284c7\" stroke-width=\"1.2\" stroke-dasharray=\"5 3\" />\n",
        x2 - x1
    ));
    if let Some(label) = window.label.as_deref()
        && x2 - x1 >= 48
    {
        let label_x = x1 + 6;
        let label_y = top + band_height + 10;
        out.push_str(&format!(
            "<text class=\"backtrack-window-label\" x=\"{label_x}\" y=\"{label_y}\" fill=\"#0369a1\" text-anchor=\"start\" font-size=\"10\">{}</text>\n",
            escape_xml(label)
        ));
    }
    out.push_str("</g>\n");
}

fn render_feedback_links(out: &mut String, ext: &DelayedErasureExtension, state: &RenderState) {
    for link in &ext.feedback_links {
        render_feedback_link(out, link, state);
    }
}

fn render_feedback_link(out: &mut String, link: &FeedbackLink, state: &RenderState) {
    let lane = link.qubit as usize;
    let Some((chk_x, _)) = state.lookup_op_x(
        &link.check_op_path,
        &link.check_repeat_iterations,
        lane,
    ) else {
        return;
    };
    let Some((rec_x, _)) = state.lookup_op_x(
        &link.recovery_op_path,
        &link.recovery_repeat_iterations,
        lane,
    ) else {
        return;
    };
    if rec_x <= chk_x {
        return;
    }
    let y_gate_top = lane_y(lane) - GATE_HEIGHT / 2;
    let arch_y = y_gate_top - 22;
    let color = match (state.visibility, link.is_false_positive) {
        (SvgVisibility::Private, true) => "#d97706",
        (SvgVisibility::Private, false) => "#7c3aed",
        (SvgVisibility::Public, _) => "#0284c7",
    };
    let causal_attr = if state.visibility == SvgVisibility::Private {
        link.span_id
            .as_deref()
            .map(|id| format!(" data-span-id=\"{}\"", escape_xml(id)))
            .unwrap_or_default()
    } else {
        String::new()
    };
    out.push_str(&format!(
        "<g class=\"classical-feedback-link\" data-feedback-id=\"{}\"{causal_attr} data-qubit=\"{}\">\n",
        escape_xml(&link.id),
        link.qubit
    ));
    // Classical double-line stepped wire (two parallel paths 2px apart)
    // Exit from CHECK's top-right shoulder so centered TP/FP!/FLAG labels stay unobstructed.
    let start_x = chk_x + 17;
    let x1_in = start_x + 1;
    let x1_out = start_x - 1;
    let x2_in = rec_x - 1;
    let x2_out = rec_x + 1;
    out.push_str(&format!(
        "<path d=\"M {x1_out} {y_gate_top} L {x1_out} {} L {x2_out} {} L {x2_out} {}\" stroke=\"{color}\" stroke-width=\"1.1\" fill=\"none\" />\n",
        arch_y - 1,
        arch_y - 1,
        y_gate_top - 4
    ));
    out.push_str(&format!(
        "<path d=\"M {x1_in} {y_gate_top} L {x1_in} {} L {x2_in} {} L {x2_in} {}\" stroke=\"{color}\" stroke-width=\"1.1\" fill=\"none\" />\n",
        arch_y + 1,
        arch_y + 1,
        y_gate_top - 4
    ));
    // Arrowhead into the top center of REPREPARE
    out.push_str(&format!(
        "<polygon points=\"{},{y_gate_top} {},{} {},{}\" fill=\"{color}\" />\n",
        rec_x,
        rec_x - 4,
        y_gate_top - 6,
        rec_x + 4,
        y_gate_top - 6
    ));
    let label_text = match state.visibility {
        SvgVisibility::Public => {
            if link.delay_ticks > 0 {
                format!("+{}t", link.delay_ticks)
            } else {
                String::new()
            }
        }
        SvgVisibility::Private => link.label.clone().unwrap_or_else(|| {
            if link.is_false_positive {
                "FP->I/2".to_string()
            } else if link.delay_ticks > 0 {
                format!("+{}t", link.delay_ticks)
            } else {
                String::new()
            }
        }),
    };
    if !label_text.is_empty() {
        let mid_x = (start_x + rec_x) / 2;
        out.push_str(&format!(
            "<text class=\"feedback-link-label\" x=\"{mid_x}\" y=\"{}\" fill=\"{color}\" text-anchor=\"middle\" font-size=\"10\">{}</text>\n",
            arch_y - 4,
            escape_xml(&label_text)
        ));
    }
    out.push_str("</g>\n");
}

fn render_operations<'a>(
    out: &mut String,
    ops: &'a [Qp101Operation],
    num_qubits: usize,
    column: &mut usize,
    state: &mut RenderState,
    op_prefix: &[usize],
    repeat_iterations: &[u64],
) -> Result<(), String> {
    let mut layer = Vec::new();
    let mut source_layer = Vec::new();
    for (op_index, op) in ops.iter().enumerate() {
        let mut op_path = op_prefix.to_vec();
        op_path.push(op_index);
        match op {
            Qp101Operation::QubitCoords { .. } | Qp101Operation::ShiftCoords { .. } => {}
            Qp101Operation::Tick { annotations } => {
                flush_operation_layer(out, &mut layer, num_qubits, column, state)?;
                flush_source_layer(out, &mut source_layer, num_qubits, column, state)?;
                let x = x_for_column(*column);
                state.record_op_x(&op_path, repeat_iterations, None, x);
                render_tick(out, x, num_qubits, annotations);
                *column += 1;
            }
            Qp101Operation::Gate { .. } | Qp101Operation::Noise { .. } => {
                flush_source_layer(out, &mut source_layer, num_qubits, column, state)?;
                layer.push(OperationLayerEntry {
                    op,
                    op_path,
                    repeat_iterations: repeat_iterations.to_vec(),
                });
            }
            Qp101Operation::Repeat {
                count,
                body,
                annotations,
            } => {
                flush_operation_layer(out, &mut layer, num_qubits, column, state)?;
                flush_source_layer(out, &mut source_layer, num_qubits, column, state)?;
                let start_column = *column;
                let mut iteration_starts = Vec::new();
                let depth = state.repeat_depth;
                state.repeat_depth += 1;
                for iteration in 0..*count {
                    iteration_starts.push(*column);
                    let mut nested_iterations = repeat_iterations.to_vec();
                    nested_iterations.push(iteration);
                    render_operations(
                        out,
                        body,
                        num_qubits,
                        column,
                        state,
                        &op_path,
                        &nested_iterations,
                    )?;
                }
                state.repeat_depth = depth;
                if *column > start_column {
                    let span = RepeatGroupSpan {
                        count: *count,
                        start_column,
                        end_column: *column - 1,
                        iteration_starts,
                        depth,
                    };
                    render_repeat_annotations(out, &span, annotations);
                    state.repeat_groups.push(span);
                }
            }
            Qp101Operation::Detector { .. } | Qp101Operation::ObservableInclude { .. } => {
                flush_operation_layer(out, &mut layer, num_qubits, column, state)?;
                source_layer.push(OperationLayerEntry {
                    op,
                    op_path,
                    repeat_iterations: repeat_iterations.to_vec(),
                });
            }
            Qp101Operation::Annotation {
                kind,
                text,
                annotations,
            } => {
                flush_operation_layer(out, &mut layer, num_qubits, column, state)?;
                flush_source_layer(out, &mut source_layer, num_qubits, column, state)?;
                let x = x_for_column(*column);
                let label = format!("{kind}: {text}");
                render_top_note(out, x, &label);
                render_annotations(out, x, &[0], annotations);
                *column += 1;
            }
        }
    }
    flush_operation_layer(out, &mut layer, num_qubits, column, state)?;
    flush_source_layer(out, &mut source_layer, num_qubits, column, state)?;
    Ok(())
}

fn flush_operation_layer(
    out: &mut String,
    layer: &mut Vec<OperationLayerEntry<'_>>,
    num_qubits: usize,
    column: &mut usize,
    state: &mut RenderState,
) -> Result<(), String> {
    if layer.is_empty() {
        return Ok(());
    }

    let mut column_spans: Vec<Vec<LaneSpan>> = Vec::new();
    let mut lane_next_columns = vec![0usize; num_qubits];
    let interaction_digest = state.interaction_digest;
    for entry in layer.drain(..) {
        let mut placements = Vec::new();
        for item in operation_layer_items(&entry, num_qubits, interaction_digest)? {
            let span = item.span(num_qubits)?;
            let earliest_column = earliest_column_for_span(&lane_next_columns, span);
            let assigned_column =
                first_non_conflicting_column_from(&column_spans, span, earliest_column);
            if assigned_column == column_spans.len() {
                column_spans.push(Vec::new());
            }
            column_spans[assigned_column].push(span);
            let item_x = x_for_column(*column + assigned_column);
            for lane in span.min..=span.max {
                state.record_op_x(&entry.op_path, &entry.repeat_iterations, Some(lane), item_x);
            }
            render_layer_item(out, item_x, num_qubits, &item, state)?;
            placements.push((span, assigned_column));
        }
        for (span, assigned_column) in placements {
            advance_lanes_after_placement(&mut lane_next_columns, span, assigned_column);
        }
    }
    *column += column_spans.len();
    Ok(())
}

fn flush_source_layer(
    out: &mut String,
    layer: &mut Vec<OperationLayerEntry<'_>>,
    num_qubits: usize,
    column: &mut usize,
    state: &mut RenderState,
) -> Result<(), String> {
    if layer.is_empty() {
        return Ok(());
    }

    let mut column_spans: Vec<Vec<LaneSpan>> = Vec::new();
    for entry in layer.drain(..) {
        let item = source_layer_item(&entry, num_qubits, state)?;
        let span = LaneSpan {
            min: item.lane,
            max: item.lane,
        };
        let assigned_column =
            first_non_conflicting_column_with_width(&column_spans, span, item.column_span);
        reserve_column_span(&mut column_spans, assigned_column, item.column_span, span);
        let x = x_for_column(*column + assigned_column);
        state.record_op_x(&entry.op_path, &entry.repeat_iterations, Some(item.lane), x);
        render_source_operation(
            out,
            x,
            item.lane,
            &item.label,
            &item.source,
            item.highlighted,
            item.interaction.as_ref(),
        );
        render_source_annotations_with_line_offset(out, x, &[item.lane], &item.annotations, 1);
    }
    *column += column_spans.len();
    Ok(())
}

fn source_layer_item(
    entry: &OperationLayerEntry<'_>,
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<SourceLayerItem, String> {
    let op = entry.op;
    match op {
        Qp101Operation::Detector {
            sources,
            annotations,
            ..
        } => {
            let detector_index = state.next_detector_index;
            state.next_detector_index += 1;
            let annotations = filtered_repeat_annotations(
                annotations,
                &entry.repeat_iterations,
                state.interaction_digest.is_some(),
            );
            let source = source_label(sources, &state.measurements, num_qubits);
            let source_text = format!("D{detector_index} = {}", source.text);
            let highlighted = source_block_highlighted(&annotations);
            Ok(SourceLayerItem {
                lane: source.host_lane,
                label: "DETECTOR".to_string(),
                column_span: source_operation_column_span_for_item("DETECTOR", &source_text),
                source: source_text,
                annotations,
                highlighted,
                interaction: state
                    .interaction_digest
                    .map(|_| ("detector", format!("d{detector_index}"))),
            })
        }
        Qp101Operation::ObservableInclude {
            index,
            sources,
            annotations,
            ..
        } => {
            let sequence_index = state.next_observable_sequence;
            state.next_observable_sequence += 1;
            let annotations = filtered_repeat_annotations(
                annotations,
                &entry.repeat_iterations,
                state.interaction_digest.is_some(),
            );
            let source = source_label(sources, &state.measurements, num_qubits);
            let label = format!("OBS_INCLUDE({index})");
            let operator = if state.seen_observables.insert(*index) {
                "="
            } else {
                "*="
            };
            let source_text = format!("L{index} {operator} {}", source.text);
            let highlighted = source_block_highlighted(&annotations);
            Ok(SourceLayerItem {
                lane: source.host_lane,
                column_span: source_operation_column_span_for_item(&label, &source_text),
                source: source_text,
                annotations,
                highlighted,
                label,
                interaction: state
                    .interaction_digest
                    .map(|_| ("observable", format!("l{index}-{sequence_index}"))),
            })
        }
        other => Err(format!(
            "internal error: non-source operation in source layer: {other:?}"
        )),
    }
}

fn first_non_conflicting_column_from(
    column_spans: &[Vec<LaneSpan>],
    span: LaneSpan,
    start: usize,
) -> usize {
    column_spans
        .iter()
        .enumerate()
        .skip(start)
        .find_map(|(column, spans)| {
            spans
                .iter()
                .all(|existing| !existing.conflicts(span))
                .then_some(column)
        })
        .unwrap_or(column_spans.len().max(start))
}

fn earliest_column_for_span(lane_next_columns: &[usize], span: LaneSpan) -> usize {
    lane_next_columns
        .get(span.min..=span.max)
        .and_then(|columns| columns.iter().copied().max())
        .unwrap_or(0)
}

fn advance_lanes_after_placement(
    lane_next_columns: &mut [usize],
    span: LaneSpan,
    assigned_column: usize,
) {
    if let Some(columns) = lane_next_columns.get_mut(span.min..=span.max) {
        for next_column in columns {
            *next_column = (*next_column).max(assigned_column + 1);
        }
    }
}

fn first_non_conflicting_column_with_width(
    column_spans: &[Vec<LaneSpan>],
    span: LaneSpan,
    column_span: usize,
) -> usize {
    let column_span = column_span.max(1);
    for start in 0..=column_spans.len() {
        let fits = (start..start + column_span).all(|column| {
            column >= column_spans.len()
                || column_spans[column]
                    .iter()
                    .all(|existing| !existing.conflicts(span))
        });
        if fits {
            return start;
        }
    }
    column_spans.len()
}

fn reserve_column_span(
    column_spans: &mut Vec<Vec<LaneSpan>>,
    start: usize,
    column_span: usize,
    span: LaneSpan,
) {
    let end = start + column_span.max(1);
    while column_spans.len() < end {
        column_spans.push(Vec::new());
    }
    for spans in &mut column_spans[start..end] {
        spans.push(span);
    }
}

fn operation_lane_span(op: &Qp101Operation, num_qubits: usize) -> Result<LaneSpan, String> {
    let lanes = match op {
        Qp101Operation::Gate {
            gate,
            targets,
            controls,
            raw_targets,
            ..
        } => {
            if let Some(raw_targets) = raw_targets {
                raw_target_lanes(raw_targets, num_qubits, gate)?
            } else {
                gate_lanes(targets, controls, num_qubits, gate)?
            }
        }
        Qp101Operation::Noise {
            gate, raw_targets, ..
        } => raw_target_lanes(raw_targets, num_qubits, gate)?,
        _ => Vec::new(),
    };
    Ok(LaneSpan::from_lanes(&lanes, num_qubits))
}

fn operation_layer_items<'a>(
    entry: &'a OperationLayerEntry<'a>,
    num_qubits: usize,
    interaction_digest: Option<CircuitDigest>,
) -> Result<Vec<LayerItem<'a>>, String> {
    let op = entry.op;
    match op {
        Qp101Operation::Gate {
            gate,
            targets,
            controls,
            raw_targets,
            annotations,
            ..
        } if is_quantum_controlled_gate(gate, raw_targets.as_deref()) => {
            if let Some(pairs) = controlled_pairs(targets, controls, num_qubits, gate)? {
                return Ok(pairs
                    .into_iter()
                    .enumerate()
                    .map(|(pair_index, (control_lane, target_lane))| {
                        let (control_slot, target_slot, slots) = if controls.is_empty() {
                            let s = pair_index * 2;
                            (s, s + 1, vec![s, s + 1])
                        } else {
                            (pair_index, pair_index, vec![pair_index])
                        };
                        LayerItem::ControlledPair {
                            gate,
                            control_lane,
                            target_lane,
                            control_slot,
                            target_slot,
                            annotations: annotations_for_target_slots(
                                annotations,
                                &slots,
                                pair_index == 0,
                                &entry.repeat_iterations,
                                interaction_digest.is_some(),
                            ),
                        }
                    })
                    .collect());
            }
        }
        Qp101Operation::Gate {
            gate,
            targets,
            annotations,
            ..
        } if gate == "SWAP" => {
            if let Some(pairs) = target_pairs(targets, num_qubits, gate)? {
                return Ok(pairs
                    .into_iter()
                    .enumerate()
                    .map(|(pair_index, (lane_a, lane_b))| {
                        let first_slot = pair_index * 2;
                        LayerItem::SwapPair {
                            lane_a,
                            lane_b,
                            slot_a: first_slot,
                            slot_b: first_slot + 1,
                            annotations: annotations_for_target_slots(
                                annotations,
                                &[first_slot, first_slot + 1],
                                pair_index == 0,
                                &entry.repeat_iterations,
                                interaction_digest.is_some(),
                            ),
                        }
                    })
                    .collect());
            }
        }
        Qp101Operation::Noise {
            gate,
            params,
            raw_targets,
            annotations,
        } => {
            let lanes = raw_target_lanes(raw_targets, num_qubits, gate)?;
            match noise_policy(gate) {
                NoisePolicy::Single if !lanes.is_empty() => {
                    return Ok(lanes
                        .into_iter()
                        .enumerate()
                        .map(|(slot, lane)| LayerItem::NoiseBox {
                            gate,
                            params,
                            lane,
                            annotations: annotations_for_target_slots(
                                annotations,
                                &[slot],
                                slot == 0,
                                &entry.repeat_iterations,
                                interaction_digest.is_some(),
                            ),
                            interaction: noise_interaction(
                                interaction_digest,
                                &entry.op_path,
                                &entry.repeat_iterations,
                                &[slot],
                            ),
                        })
                        .collect());
                }
                NoisePolicy::Pair if !lanes.is_empty() && lanes.len() % 2 == 0 => {
                    return Ok(lanes
                        .chunks_exact(2)
                        .enumerate()
                        .map(|(pair_index, pair)| {
                            let first_slot = pair_index * 2;
                            LayerItem::NoisePair {
                                gate,
                                params,
                                lane_a: pair[0],
                                lane_b: pair[1],
                                annotations: annotations_for_target_slots(
                                    annotations,
                                    &[first_slot, first_slot + 1],
                                    pair_index == 0,
                                    &entry.repeat_iterations,
                                    interaction_digest.is_some(),
                                ),
                                interaction: noise_interaction(
                                    interaction_digest,
                                    &entry.op_path,
                                    &entry.repeat_iterations,
                                    &[first_slot, first_slot + 1],
                                ),
                            }
                        })
                        .collect());
                }
                NoisePolicy::Fallback if interaction_digest.is_some() => {
                    let filtered = filtered_repeat_annotations(
                        annotations,
                        &entry.repeat_iterations,
                        interaction_digest.is_some(),
                    );
                    return Ok(noise_fallback_groups(gate, raw_targets, num_qubits)?
                        .into_iter()
                        .map(|group| LayerItem::NoiseFallback {
                            gate,
                            params,
                            lanes: group.lanes,
                            raw_targets: group.raw_targets,
                            annotations: annotations_for_owned_target_slots(
                                &filtered,
                                &group.target_slots,
                            ),
                            interaction: noise_interaction(
                                interaction_digest,
                                &entry.op_path,
                                &entry.repeat_iterations,
                                &group.target_slots,
                            ),
                        })
                        .collect());
                }
                _ => {}
            }
        }
        _ => {}
    }
    let measurement_flip_interactions = measurement_flip_interactions(
        op,
        interaction_digest,
        &entry.op_path,
        &entry.repeat_iterations,
    );
    Ok(vec![LayerItem::Operation {
        op,
        repeat_iterations: entry.repeat_iterations.clone(),
        filter_repeat_annotations: interaction_digest.is_some(),
        measurement_flip_interactions,
    }])
}

fn measurement_flip_interactions(
    op: &Qp101Operation,
    circuit_digest: Option<CircuitDigest>,
    op_path: &[usize],
    repeat_iterations: &[u64],
) -> Vec<NoiseInteraction> {
    let Qp101Operation::Gate {
        gate,
        params,
        targets,
        raw_targets,
        ..
    } = op
    else {
        return Vec::new();
    };
    measurement_flip_target_slots(gate, params, targets, raw_targets.as_deref())
        .into_iter()
        .filter_map(|target_slots| {
            noise_interaction(circuit_digest, op_path, repeat_iterations, &target_slots)
        })
        .collect()
}

fn measurement_flip_target_slots(
    gate: &str,
    params: &[f64],
    targets: &[u32],
    raw_targets: Option<&[Qp101TargetRef]>,
) -> Vec<Vec<usize>> {
    if params.is_empty() {
        return Vec::new();
    }
    match gate {
        "MPAD" => (0..raw_targets.map_or(targets.len(), <[_]>::len))
            .map(|slot| vec![slot])
            .collect(),
        "ML" | "MZL" | "MXL" | "MYL" | "MRL" | "MRZL" | "MRXL" | "MRYL" => {
            qubit_target_slots(targets, raw_targets)
                .map(|(slot, _)| vec![slot])
                .collect()
        }
        "MXX" | "MYY" | "MZZ" => (0..targets.len() / 2)
            .map(|pair_index| vec![pair_index * 2, pair_index * 2 + 1])
            .collect(),
        "MPP" => (0..mpp_product_count(raw_targets, targets.len()))
            .map(|product_index| vec![product_index])
            .collect(),
        _ => Vec::new(),
    }
}

fn mpp_product_count(raw_targets: Option<&[Qp101TargetRef]>, fallback: usize) -> usize {
    let Some(raw_targets) = raw_targets else {
        return fallback;
    };
    let mut products = 0;
    let mut has_product = false;
    let mut after_combiner = false;
    for target in raw_targets {
        if matches!(target, Qp101TargetRef::Combiner) {
            after_combiner = true;
            continue;
        }
        if has_product && !after_combiner {
            products += 1;
        }
        has_product = true;
        after_combiner = false;
    }
    products + usize::from(has_product)
}

fn noise_interaction(
    circuit_digest: Option<CircuitDigest>,
    op_path: &[usize],
    repeat_iterations: &[u64],
    target_slots: &[usize],
) -> Option<NoiseInteraction> {
    let circuit_digest = circuit_digest?;
    let site = NoiseSiteId {
        circuit_digest,
        op_path: op_path.to_vec(),
        target_slots: target_slots.to_vec(),
    };
    let event = NoiseEventId {
        site: site.clone(),
        repeat_iterations: repeat_iterations.to_vec(),
    };
    Some(NoiseInteraction {
        site_id: site.encode(),
        event_id: event.encode(),
    })
}

fn annotations_for_target_slots<'a>(
    annotations: &'a [Qp101Annotation],
    target_slots: &[usize],
    include_operation_annotations: bool,
    repeat_iterations: &[u64],
    filter_repeat_annotations: bool,
) -> Vec<&'a Qp101Annotation> {
    annotations
        .iter()
        .filter(|annotation| {
            let target_matches = if annotation.target_slots.is_empty() {
                include_operation_annotations
            } else {
                annotation
                    .target_slots
                    .iter()
                    .any(|slot| target_slots.contains(slot))
            };
            target_matches
                && (!filter_repeat_annotations
                    || annotation_matches_repeat(annotation, repeat_iterations))
        })
        .collect()
}

fn annotation_matches_repeat(annotation: &Qp101Annotation, repeat_iterations: &[u64]) -> bool {
    let Some(context) = annotation.context.as_ref() else {
        return true;
    };
    if context
        .get("query_kind")
        .and_then(serde_json::Value::as_str)
        != Some("sample_trace")
    {
        return true;
    }
    let Some(iterations) = context
        .get("repeat_iterations")
        .and_then(serde_json::Value::as_array)
    else {
        return true;
    };
    iterations.len() == repeat_iterations.len()
        && iterations
            .iter()
            .zip(repeat_iterations)
            .all(|(actual, expected)| actual.as_u64() == Some(*expected))
}

fn render_layer_item(
    out: &mut String,
    x: i32,
    num_qubits: usize,
    item: &LayerItem<'_>,
    state: &mut RenderState,
) -> Result<(), String> {
    match item {
        LayerItem::ControlledPair {
            gate,
            control_lane,
            target_lane,
            control_slot,
            target_slot,
            annotations,
        } => {
            render_controlled_pair_with_annotations(
                out,
                x,
                *control_lane,
                *target_lane,
                *control_slot,
                *target_slot,
                gate,
                annotations,
                state.visibility,
            );
            Ok(())
        }
        LayerItem::SwapPair {
            lane_a,
            lane_b,
            slot_a,
            slot_b,
            annotations,
        } => {
            render_swap_pair_with_annotations(
                out,
                x,
                *lane_a,
                *lane_b,
                *slot_a,
                *slot_b,
                annotations,
                state.visibility,
            );
            Ok(())
        }
        LayerItem::NoiseBox {
            gate,
            params,
            lane,
            annotations,
            interaction,
        } => {
            let visible_annotations = visible_annotation_refs(annotations, state.visibility);
            render_known_noise_box(
                out,
                x,
                gate,
                params,
                *lane,
                &visible_annotations,
                interaction.as_ref(),
                state.visibility,
            );
            Ok(())
        }
        LayerItem::NoisePair {
            gate,
            params,
            lane_a,
            lane_b,
            annotations,
            interaction,
        } => {
            let visible_annotations = visible_annotation_refs(annotations, state.visibility);
            render_known_noise_pair(
                out,
                x,
                gate,
                params,
                *lane_a,
                *lane_b,
                &visible_annotations,
                interaction.as_ref(),
                state.visibility,
            );
            Ok(())
        }
        LayerItem::NoiseFallback {
            gate,
            params,
            lanes,
            raw_targets,
            annotations,
            interaction,
        } => render_fallback_noise(
            out,
            x,
            num_qubits,
            gate,
            params,
            lanes,
            raw_targets,
            annotations,
            interaction.as_ref(),
            state,
        ),
        LayerItem::Operation {
            op,
            repeat_iterations,
            filter_repeat_annotations,
            measurement_flip_interactions,
        } => match op {
            Qp101Operation::Gate {
                gate,
                targets,
                controls,
                raw_targets,
                display,
                annotations,
                ..
            } => {
                let filtered = filtered_repeat_annotations(
                    annotations,
                    repeat_iterations,
                    *filter_repeat_annotations,
                );
                render_gate(
                    out,
                    x,
                    num_qubits,
                    gate,
                    targets,
                    controls,
                    raw_targets.as_deref(),
                    display.as_ref(),
                    &filtered,
                    measurement_flip_interactions,
                    state,
                )
            }
            Qp101Operation::Noise {
                gate,
                params,
                raw_targets,
                annotations,
                ..
            } => {
                let filtered = filtered_repeat_annotations(
                    annotations,
                    repeat_iterations,
                    *filter_repeat_annotations,
                );
                render_noise(
                    out,
                    x,
                    num_qubits,
                    gate,
                    params,
                    raw_targets,
                    &filtered,
                    state,
                )
            }
            _ => Ok(()),
        },
    }
}

fn filtered_repeat_annotations(
    annotations: &[Qp101Annotation],
    repeat_iterations: &[u64],
    enabled: bool,
) -> Vec<Qp101Annotation> {
    if !enabled {
        return annotations.to_vec();
    }
    annotations
        .iter()
        .filter(|annotation| annotation_matches_repeat(annotation, repeat_iterations))
        .cloned()
        .collect()
}

fn render_known_noise_box(
    out: &mut String,
    x: i32,
    gate: &str,
    params: &[f64],
    lane: usize,
    annotations: &[&Qp101Annotation],
    interaction: Option<&NoiseInteraction>,
    visibility: SvgVisibility,
) {
    let dual_rail_target = annotations
        .iter()
        .copied()
        .find(|a| a.kind == "interactive_target")
        .and_then(|a| a.label.as_deref());
    if let Some(dr_id) = dual_rail_target {
        out.push_str(&format!(
            "<g class=\"noise-site dual-rail-site\" data-dual-rail-event-id=\"{}\" tabindex=\"0\" role=\"button\" aria-label=\"Edit {} erasure site\">\n",
            escape_xml(dr_id),
            escape_xml(gate)
        ));
    } else {
        render_noise_interaction_start(out, gate, interaction);
    }
    if is_erasure_channel_gate(gate) {
        let active_anno = annotations
            .iter()
            .copied()
            .find(|a| is_sample_annotation(a));
        render_erasure_diamond(out, x, lane_y(lane), active_anno, visibility);
    } else if visibility == SvgVisibility::Private
        && annotations.iter().any(|a| a.tags.iter().any(|t| t == "absorbed"))
    {
        render_noise_box_absorbed(out, x, lane_y(lane), noise_label(gate));
    } else {
        render_noise_box(out, x, lane_y(lane), noise_label(gate));
    }
    let mut below_line_offset = 0usize;
    if let Some(note) = noise_param_note(params) {
        render_param_note(out, x, &[lane], &note, below_line_offset);
        below_line_offset += 1;
    }
    render_annotation_refs_with_line_offset_vis(
        out,
        x,
        &[lane],
        annotations,
        below_line_offset,
        visibility,
    );
    if dual_rail_target.is_some() {
        out.push_str("</g>\n");
    } else {
        render_noise_interaction_end(out, interaction);
    }
}

fn render_known_noise_pair(
    out: &mut String,
    x: i32,
    gate: &str,
    params: &[f64],
    lane_a: usize,
    lane_b: usize,
    annotations: &[&Qp101Annotation],
    interaction: Option<&NoiseInteraction>,
    visibility: SvgVisibility,
) {
    let dual_rail_target = annotations
        .iter()
        .copied()
        .find(|a| a.kind == "interactive_target")
        .and_then(|a| a.label.as_deref());
    if let Some(dr_id) = dual_rail_target {
        out.push_str(&format!(
            "<g class=\"noise-site dual-rail-site\" data-dual-rail-event-id=\"{}\" tabindex=\"0\" role=\"button\" aria-label=\"Edit {} erasure site\">\n",
            escape_xml(dr_id),
            escape_xml(gate)
        ));
    } else {
        render_noise_interaction_start(out, gate, interaction);
    }
    if is_erasure_channel_gate(gate) {
        let a_active = annotations
            .iter()
            .copied()
            .find(|a| is_sample_annotation(a) && (a.target_slots.is_empty() || a.target_slots.contains(&0)));
        let b_active = annotations
            .iter()
            .copied()
            .find(|a| is_sample_annotation(a) && a.target_slots.contains(&1));
        render_erasure_diamond_pair(out, x, lane_a, lane_b, a_active, b_active, visibility);
    } else if visibility == SvgVisibility::Private
        && annotations.iter().any(|a| a.tags.iter().any(|t| t == "absorbed"))
    {
        render_noise_pair_absorbed(out, x, lane_a, lane_b, noise_label(gate));
    } else {
        render_noise_pair(out, x, lane_a, lane_b, noise_label(gate));
    }
    let upper_lane = lane_a.min(lane_b);
    let lower_lane = lane_a.max(lane_b);
    let mut below_line_offset = 0usize;
    if let Some(note) = noise_param_note(params) {
        render_param_note(out, x, &[lower_lane], &note, below_line_offset);
        below_line_offset += 1;
    }
    if is_erasure_channel_gate(gate) {
        let a_annos: Vec<&Qp101Annotation> = annotations
            .iter()
            .copied()
            .filter(|a| a.target_slots.contains(&0) && !a.target_slots.contains(&1))
            .collect();
        let b_annos: Vec<&Qp101Annotation> = annotations
            .iter()
            .copied()
            .filter(|a| a.target_slots.contains(&1) && !a.target_slots.contains(&0))
            .collect();
        let shared: Vec<&Qp101Annotation> = annotations
            .iter()
            .copied()
            .filter(|a| a.target_slots.is_empty() || (a.target_slots.contains(&0) && a.target_slots.contains(&1)))
            .collect();
        if !a_annos.is_empty() {
            render_sample_annotation_refs_vis(out, x, &[lane_a], &a_annos, visibility);
        }
        if !b_annos.is_empty() {
            render_sample_annotation_refs_vis(out, x, &[lane_b], &b_annos, visibility);
        }
        if !shared.is_empty() {
            render_sample_annotation_refs_vis(out, x, &[upper_lane], &shared, visibility);
        }
    } else {
        render_sample_annotation_refs_vis(out, x, &[upper_lane], annotations, visibility);
    }
    render_below_annotation_refs_with_line_offset_vis(
        out,
        x,
        &[lower_lane],
        annotations,
        below_line_offset,
        visibility,
    );
    if dual_rail_target.is_some() {
        out.push_str("</g>\n");
    } else {
        render_noise_interaction_end(out, interaction);
    }
}

fn is_erasure_channel_gate(gate: &str) -> bool {
    matches!(
        gate,
        "ERASURE1" | "ERASURE2" | "IDLE_LOSS" | "ERASURE_SITE" | "POST_CZ_LOSS" | "CZ_ERASURE"
    )
}

fn render_erasure_diamond(
    out: &mut String,
    x: i32,
    y: i32,
    active_anno: Option<&Qp101Annotation>,
    visibility: SvgVisibility,
) {
    let triggered = visibility == SvgVisibility::Private && active_anno.is_some();
    let r = 13;
    let points = format!("{x},{} {},{y} {x},{} {},{y}", y - r, x + r, y + r, x - r);
    let span_attr = active_anno.map(span_id_attr).unwrap_or_default();
    if triggered {
        out.push_str(&format!(
            "<polygon class=\"erasure-channel-node is-triggered\" points=\"{points}\" fill=\"#fee2e2\" stroke=\"#dc2626\" stroke-width=\"1.8\"{span_attr} />\n"
        ));
        out.push_str(&format!(
            "<text x=\"{x}\" y=\"{y}\" fill=\"#991b1b\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"10\" font-weight=\"700\">E</text>\n"
        ));
    } else {
        out.push_str(&format!(
            "<polygon class=\"erasure-channel-node\" points=\"{points}\" fill=\"#fffbeb\" stroke=\"#d97706\" stroke-width=\"1.2\" stroke-dasharray=\"2 2\" />\n"
        ));
        out.push_str(&format!(
            "<text x=\"{x}\" y=\"{y}\" fill=\"#b45309\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"10\">E</text>\n"
        ));
    }
}

fn render_erasure_diamond_pair(
    out: &mut String,
    x: i32,
    lane_a: usize,
    lane_b: usize,
    a_active: Option<&Qp101Annotation>,
    b_active: Option<&Qp101Annotation>,
    visibility: SvgVisibility,
) {
    let y1 = lane_y(lane_a);
    let y2 = lane_y(lane_b);
    let both_active = visibility == SvgVisibility::Private && a_active.is_some() && b_active.is_some();
    let any_active = visibility == SvgVisibility::Private && (a_active.is_some() || b_active.is_some());
    if both_active {
        out.push_str(&format!(
            "<line class=\"erasure-channel-pair is-joint\" x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" stroke=\"#dc2626\" stroke-width=\"2.0\" />\n"
        ));
    } else {
        let stroke = if any_active { "#dc2626" } else { "#d97706" };
        out.push_str(&format!(
            "<line class=\"erasure-channel-pair\" x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" stroke=\"{stroke}\" stroke-width=\"1.2\" stroke-dasharray=\"3 3\" />\n"
        ));
    }
    render_erasure_diamond(out, x, y1, a_active, visibility);
    render_erasure_diamond(out, x, y2, b_active, visibility);
}

fn render_noise_interaction_start(
    out: &mut String,
    gate: &str,
    interaction: Option<&NoiseInteraction>,
) {
    let Some(interaction) = interaction else {
        return;
    };
    out.push_str(&format!(
        "<g class=\"noise-site\" data-noise-site-id=\"{}\" data-noise-event-id=\"{}\" tabindex=\"0\" role=\"button\" aria-label=\"Inspect {} noise outcome\">\n",
        escape_xml(&interaction.site_id),
        escape_xml(&interaction.event_id),
        escape_xml(gate),
    ));
}

fn render_noise_interaction_end(out: &mut String, interaction: Option<&NoiseInteraction>) {
    if interaction.is_some() {
        out.push_str("</g>\n");
    }
}

fn lane_y(q: usize) -> i32 {
    TOP_MARGIN + q as i32 * LANE_GAP
}

fn x_for_column(column: usize) -> i32 {
    LEFT_MARGIN + COLUMN_GAP + column as i32 * COLUMN_GAP
}

fn escape_xml(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

#[derive(Debug)]
struct SourceLabel {
    text: String,
    host_lane: usize,
}

fn source_label(
    sources: &[Qp101TargetRef],
    measurements: &[MeasurementRecord],
    num_qubits: usize,
) -> SourceLabel {
    let mut resolved_lanes = Vec::new();
    let mut fallback_lanes = Vec::new();
    let mut text = String::new();
    let mut needs_separator = false;
    let measurement_parity = sources.len() > 1
        && sources
            .iter()
            .all(|source| matches!(source, Qp101TargetRef::Rec { .. }));

    for source in sources {
        let resolved = resolve_source_ref(source, measurements);
        if let Some(lane) = resolved.resolved_lane {
            resolved_lanes.push(lane);
        }
        if let Some(lane) = target_ref_lane(source, num_qubits) {
            fallback_lanes.push(lane);
        }

        match source {
            Qp101TargetRef::Combiner => {
                text.push('*');
                needs_separator = false;
            }
            _ => {
                if needs_separator {
                    text.push_str(if measurement_parity { " ⊕ " } else { "*" });
                }
                text.push_str(&resolved.text);
                needs_separator = true;
            }
        }
    }

    let host_lane = resolved_lanes
        .into_iter()
        .min()
        .or_else(|| fallback_lanes.into_iter().min())
        .unwrap_or(0);
    let text = if sources.is_empty() {
        "-".to_string()
    } else {
        text
    };

    SourceLabel { text, host_lane }
}

#[derive(Debug)]
struct ResolvedSourceRef {
    text: String,
    resolved_lane: Option<usize>,
}

fn resolve_source_ref(
    source: &Qp101TargetRef,
    measurements: &[MeasurementRecord],
) -> ResolvedSourceRef {
    if let Qp101TargetRef::Rec { offset } = source {
        if *offset < 0 {
            let resolved_index = measurements.len() as i64 + i64::from(*offset) + 1;
            if resolved_index >= 1 && resolved_index <= measurements.len() as i64 {
                if let Some(measurement) = measurements
                    .iter()
                    .find(|measurement| measurement.index == resolved_index as usize)
                {
                    return ResolvedSourceRef {
                        text: measurement.anchor(),
                        resolved_lane: Some(measurement.lane),
                    };
                }
            }
        }
    }

    ResolvedSourceRef {
        text: target_ref_text(source),
        resolved_lane: None,
    }
}

fn target_ref_lane(source: &Qp101TargetRef, num_qubits: usize) -> Option<usize> {
    let index = match source {
        Qp101TargetRef::Qubit { index, .. } => *index,
        Qp101TargetRef::Pauli { qubit, .. } => *qubit,
        Qp101TargetRef::Rec { .. } | Qp101TargetRef::Combiner | Qp101TargetRef::Sweep { .. } => {
            return None;
        }
    };
    let lane = usize::try_from(index).ok()?;
    (lane < num_qubits).then_some(lane)
}

fn target_ref_text(source: &Qp101TargetRef) -> String {
    match source {
        Qp101TargetRef::Qubit { index, inverted } => {
            format!("{}q{index}", inverted_prefix(*inverted))
        }
        Qp101TargetRef::Rec { offset } => format!("rec[{offset}]"),
        Qp101TargetRef::Pauli {
            basis,
            qubit,
            inverted,
        } => format!(
            "{}{}{qubit}",
            inverted_prefix(*inverted),
            pauli_basis_text(basis)
        ),
        Qp101TargetRef::Combiner => "*".to_string(),
        Qp101TargetRef::Sweep { index } => format!("sweep[{index}]"),
    }
}

fn inverted_prefix(inverted: Option<bool>) -> &'static str {
    if inverted.unwrap_or(false) { "!" } else { "" }
}

fn pauli_basis_text(basis: &Qp101PauliBasis) -> &'static str {
    match basis {
        Qp101PauliBasis::X => "X",
        Qp101PauliBasis::Y => "Y",
        Qp101PauliBasis::Z => "Z",
    }
}

fn gate_label(gate: &str, display: Option<&Qp101Display>) -> String {
    display
        .and_then(|display| display.label.as_deref())
        .unwrap_or(gate)
        .to_string()
}

fn gate_lanes(
    targets: &[u32],
    controls: &[u32],
    num_qubits: usize,
    gate: &str,
) -> Result<Vec<usize>, String> {
    let mut lanes = Vec::with_capacity(controls.len() + targets.len());
    for &control in controls {
        lanes.push(validate_lane(control, num_qubits, gate)?);
    }
    for &target in targets {
        lanes.push(validate_lane(target, num_qubits, gate)?);
    }
    Ok(lanes)
}

fn raw_target_lanes(
    raw_targets: &[Qp101TargetRef],
    num_qubits: usize,
    gate: &str,
) -> Result<Vec<usize>, String> {
    let mut lanes = Vec::new();
    for target in raw_targets {
        match target {
            Qp101TargetRef::Qubit { index, .. } => {
                lanes.push(validate_lane(*index, num_qubits, gate)?);
            }
            Qp101TargetRef::Pauli { qubit, .. } => {
                lanes.push(validate_lane(*qubit, num_qubits, gate)?);
            }
            Qp101TargetRef::Rec { .. }
            | Qp101TargetRef::Combiner
            | Qp101TargetRef::Sweep { .. } => {}
        }
    }
    Ok(lanes)
}

fn measurement_targets(
    gate: &str,
    targets: &[u32],
    raw_targets: Option<&[Qp101TargetRef]>,
    num_qubits: usize,
    state: &mut RenderState,
) -> Result<Vec<MeasurementTarget>, String> {
    let mut measurement_targets = Vec::new();
    match gate {
        "M" | "MX" | "MY" | "MZ" | "MR" | "MRX" | "MRY" | "MRZ" => {
            record_target_measurements(
                &mut measurement_targets,
                state,
                targets,
                raw_targets,
                1,
                num_qubits,
                gate,
            )?;
        }
        "ML" | "MXL" | "MYL" | "MZL" | "MRL" | "MRXL" | "MRYL" | "MRZL" => {
            record_target_measurements(
                &mut measurement_targets,
                state,
                targets,
                raw_targets,
                2,
                num_qubits,
                gate,
            )?;
        }
        "MPP" => record_mpp_measurements(
            &mut measurement_targets,
            state,
            raw_targets,
            targets,
            num_qubits,
            gate,
        )?,
        "MXX" | "MYY" | "MZZ" => {
            record_pair_measurements(&mut measurement_targets, state, targets, num_qubits, gate)?
        }
        "MPAD" | "HERALDED_ERASE" | "HERALDED_PAULI_CHANNEL_1" => {
            record_raw_target_measurements(
                &mut measurement_targets,
                state,
                raw_targets,
                targets,
                num_qubits,
                gate,
            )?;
        }
        _ => {}
    }
    Ok(measurement_targets)
}

fn record_target_measurements(
    measurement_targets: &mut Vec<MeasurementTarget>,
    state: &mut RenderState,
    targets: &[u32],
    raw_targets: Option<&[Qp101TargetRef]>,
    output_count: usize,
    num_qubits: usize,
    gate: &str,
) -> Result<(), String> {
    for (target_slot, target) in qubit_target_slots(targets, raw_targets) {
        let lane = validate_lane(target, num_qubits, gate)?;
        record_measurement_target(measurement_targets, state, lane, target_slot, output_count);
    }
    Ok(())
}

fn qubit_target_slots<'a>(
    targets: &'a [u32],
    raw_targets: Option<&'a [Qp101TargetRef]>,
) -> impl Iterator<Item = (usize, u32)> + 'a {
    let raw_targets = raw_targets.filter(|targets| !targets.is_empty());
    let plain_targets = if raw_targets.is_some() { &[] } else { targets };
    let raw_qubits = raw_targets
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(slot, target)| match target {
            Qp101TargetRef::Qubit { index, .. } => Some((slot, *index)),
            _ => None,
        });
    plain_targets.iter().copied().enumerate().chain(raw_qubits)
}

fn record_pair_measurements(
    measurement_targets: &mut Vec<MeasurementTarget>,
    state: &mut RenderState,
    targets: &[u32],
    num_qubits: usize,
    gate: &str,
) -> Result<(), String> {
    let mut chunks = targets.chunks_exact(2);
    for (pair_index, chunk) in (&mut chunks).enumerate() {
        let lane_a = validate_lane(chunk[0], num_qubits, gate)?;
        let lane_b = validate_lane(chunk[1], num_qubits, gate)?;
        record_measurement_target(
            measurement_targets,
            state,
            lane_a.min(lane_b),
            pair_index * 2,
            1,
        );
    }
    for &target in chunks.remainder() {
        validate_lane(target, num_qubits, gate)?;
    }
    Ok(())
}

fn record_mpp_measurements(
    measurement_targets: &mut Vec<MeasurementTarget>,
    state: &mut RenderState,
    raw_targets: Option<&[Qp101TargetRef]>,
    targets: &[u32],
    num_qubits: usize,
    gate: &str,
) -> Result<(), String> {
    let Some(raw_targets) = raw_targets else {
        return record_target_measurements(
            measurement_targets,
            state,
            targets,
            None,
            1,
            num_qubits,
            gate,
        );
    };

    let mut group_lanes = Vec::new();
    let mut group_index = 0usize;
    let mut group_has_target = false;
    let mut previous_was_combiner = false;
    for target in raw_targets {
        if matches!(target, Qp101TargetRef::Combiner) {
            previous_was_combiner = true;
            continue;
        }

        if group_has_target && !previous_was_combiner {
            record_mpp_group(
                measurement_targets,
                state,
                &group_lanes,
                group_has_target,
                group_index,
            );
            group_index += 1;
            group_lanes.clear();
        }
        group_has_target = true;
        previous_was_combiner = false;
        if let Some(lane) = validated_target_ref_lane(target, num_qubits, gate)? {
            group_lanes.push(lane);
        }
    }
    record_mpp_group(
        measurement_targets,
        state,
        &group_lanes,
        group_has_target,
        group_index,
    );
    Ok(())
}

fn record_mpp_group(
    measurement_targets: &mut Vec<MeasurementTarget>,
    state: &mut RenderState,
    group_lanes: &[usize],
    group_has_target: bool,
    group_index: usize,
) {
    if !group_has_target {
        return;
    }
    let lane = group_lanes.iter().copied().min().unwrap_or(0);
    record_measurement_target(measurement_targets, state, lane, group_index, 1);
}

fn record_raw_target_measurements(
    measurement_targets: &mut Vec<MeasurementTarget>,
    state: &mut RenderState,
    raw_targets: Option<&[Qp101TargetRef]>,
    targets: &[u32],
    num_qubits: usize,
    gate: &str,
) -> Result<(), String> {
    if let Some(raw_targets) = raw_targets {
        for (target_slot, target) in raw_targets.iter().enumerate() {
            if matches!(target, Qp101TargetRef::Combiner) {
                continue;
            }
            let lane = validated_target_ref_lane(target, num_qubits, gate)?.unwrap_or(0);
            record_measurement_target(measurement_targets, state, lane, target_slot, 1);
        }
        return Ok(());
    }

    record_target_measurements(measurement_targets, state, targets, None, 1, num_qubits, gate)
}

fn validated_target_ref_lane(
    source: &Qp101TargetRef,
    num_qubits: usize,
    gate: &str,
) -> Result<Option<usize>, String> {
    match source {
        Qp101TargetRef::Qubit { index, .. } => Ok(Some(validate_lane(*index, num_qubits, gate)?)),
        Qp101TargetRef::Pauli { qubit, .. } => Ok(Some(validate_lane(*qubit, num_qubits, gate)?)),
        Qp101TargetRef::Rec { .. } | Qp101TargetRef::Combiner | Qp101TargetRef::Sweep { .. } => {
            Ok(None)
        }
    }
}

fn record_measurement_target(
    measurement_targets: &mut Vec<MeasurementTarget>,
    state: &mut RenderState,
    lane: usize,
    target_slot: usize,
    output_count: usize,
) {
    if output_count == 0 {
        return;
    }

    let first_index = state.next_measurement_index + 1;
    state.next_measurement_index += output_count;
    for output_offset in 0..output_count {
        state.measurements.push(MeasurementRecord {
            index: first_index + output_offset,
            lane,
        });
    }
    measurement_targets.push(MeasurementTarget {
        lane,
        target_slot,
        first_index,
        output_count,
    });
}

fn validate_lane(index: u32, num_qubits: usize, gate: &str) -> Result<usize, String> {
    let lane = usize::try_from(index)
        .map_err(|_| format!("gate {gate} uses invalid qubit index {index}"))?;
    if lane >= num_qubits {
        return Err(format!(
            "gate {gate} references qubit {index}, but num_qubits is {num_qubits}"
        ));
    }
    Ok(lane)
}

fn render_gate(
    out: &mut String,
    x: i32,
    num_qubits: usize,
    gate: &str,
    targets: &[u32],
    controls: &[u32],
    raw_targets: Option<&[Qp101TargetRef]>,
    display: Option<&Qp101Display>,
    annotations: &[Qp101Annotation],
    measurement_flip_interactions: &[NoiseInteraction],
    state: &mut RenderState,
) -> Result<(), String> {
    let label = gate_label(gate, display);
    let lanes = if let Some(raw_targets) = raw_targets {
        raw_target_lanes(raw_targets, num_qubits, gate)?
    } else {
        gate_lanes(targets, controls, num_qubits, gate)?
    };
    let measurement_targets = measurement_targets(gate, targets, raw_targets, num_qubits, state)?;

    let visible_annotations = visible_annotations_owned(annotations, state.visibility);
    let mut handled_annotations = false;
    match gate {
        "CX" | "CNOT" | "ZCX" | "CZ" | "ZCZ" if is_quantum_controlled_gate(gate, raw_targets) => {
            if let Some(pairs) = controlled_pairs(targets, controls, num_qubits, gate)? {
                handled_annotations = true;
                for (pair_idx, (control_lane, target_lane)) in pairs.iter().enumerate() {
                    let first_slot = pair_idx * 2;
                    let pair_annos: Vec<&Qp101Annotation> = visible_annotations
                        .iter()
                        .filter(|a| {
                            a.target_slots.is_empty()
                                || a.target_slots.contains(&first_slot)
                                || a.target_slots.contains(&(first_slot + 1))
                        })
                        .collect();
                    render_controlled_pair_with_annotations(
                        out,
                        x,
                        *control_lane,
                        *target_lane,
                        first_slot,
                        first_slot + 1,
                        gate,
                        &pair_annos,
                        state.visibility,
                    );
                }
            } else {
                render_generic_box(out, x, num_qubits, &label, &lanes, "#eef2ff")?;
            }
        }
        "SWAP" => {
            if let Some(pairs) = target_pairs(targets, num_qubits, gate)? {
                handled_annotations = true;
                for (pair_idx, (lane_a, lane_b)) in pairs.iter().enumerate() {
                    let first_slot = pair_idx * 2;
                    let pair_annos: Vec<&Qp101Annotation> = visible_annotations
                        .iter()
                        .filter(|a| {
                            a.target_slots.is_empty()
                                || a.target_slots.contains(&first_slot)
                                || a.target_slots.contains(&(first_slot + 1))
                        })
                        .collect();
                    render_swap_pair_with_annotations(
                        out,
                        x,
                        *lane_a,
                        *lane_b,
                        first_slot,
                        first_slot + 1,
                        &pair_annos,
                        state.visibility,
                    );
                }
            } else {
                render_generic_box(out, x, num_qubits, &label, &lanes, "#ecfeff")?;
            }
        }
        _ => {
            if controls.is_empty() && is_independent_single_qubit_gate(gate) && !lanes.is_empty() {
                render_single_qubit_boxes_with_effects(
                    out,
                    x,
                    gate,
                    &label,
                    &lanes,
                    &visible_annotations,
                    state.visibility,
                );
            } else {
                render_generic_box(out, x, num_qubits, &label, &lanes, "#ffffff")?;
            }
        }
    }

    render_measurement_anchors(
        out,
        x,
        &measurement_targets,
        state.interaction_digest.is_some(),
        Some(gate),
        measurement_flip_interactions,
    );
    if !handled_annotations {
        render_gate_annotations_with_line_offset_vis(
            out,
            x,
            &lanes,
            &visible_annotations,
            &measurement_targets,
            measurement_annotation_line_offset(&measurement_targets),
            state.visibility,
        );
    }
    Ok(())
}

fn is_quantum_controlled_gate(gate: &str, raw_targets: Option<&[Qp101TargetRef]>) -> bool {
    matches!(gate, "CX" | "CNOT" | "ZCX" | "CZ" | "ZCZ")
        && raw_targets.is_none_or(|targets| {
            targets
                .iter()
                .all(|target| matches!(target, Qp101TargetRef::Qubit { .. }))
        })
}

fn controlled_pairs(
    targets: &[u32],
    controls: &[u32],
    num_qubits: usize,
    gate: &str,
) -> Result<Option<Vec<(usize, usize)>>, String> {
    if !controls.is_empty() {
        if controls.len() != targets.len() {
            return Ok(None);
        }
        let mut pairs = Vec::with_capacity(controls.len());
        for (&control, &target) in controls.iter().zip(targets.iter()) {
            pairs.push((
                validate_lane(control, num_qubits, gate)?,
                validate_lane(target, num_qubits, gate)?,
            ));
        }
        return Ok(Some(pairs));
    }
    target_pairs(targets, num_qubits, gate)
}

fn target_pairs(
    targets: &[u32],
    num_qubits: usize,
    gate: &str,
) -> Result<Option<Vec<(usize, usize)>>, String> {
    if targets.len() % 2 != 0 {
        return Ok(None);
    }
    let mut pairs = Vec::with_capacity(targets.len() / 2);
    for chunk in targets.chunks_exact(2) {
        pairs.push((
            validate_lane(chunk[0], num_qubits, gate)?,
            validate_lane(chunk[1], num_qubits, gate)?,
        ));
    }
    Ok(Some(pairs))
}

fn is_independent_single_qubit_gate(gate: &str) -> bool {
    // Include every one-qubit Clifford accepted by validation, including aliases.
    // A batch applies independently to each target; it is not a spanning gate.
    matches!(
        gate,
        "I" | "H"
            | "H_XY"
            | "H_YZ"
            | "H_NXY"
            | "H_NXZ"
            | "H_NYZ"
            | "X"
            | "Y"
            | "Z"
            | "S"
            | "S_DAG"
            | "SQRT_X"
            | "SQRT_X_DAG"
            | "SQRT_Y"
            | "SQRT_Y_DAG"
            | "SQRT_Z"
            | "SQRT_Z_DAG"
            | "C_XYZ"
            | "C_ZYX"
            | "C_NXYZ"
            | "C_NZYX"
            | "C_XNYZ"
            | "C_XYNZ"
            | "C_ZNYX"
            | "C_ZYNX"
            | "T"
            | "R"
            | "RX"
            | "RY"
            | "RZ"
            | "M"
            | "MX"
            | "MY"
            | "MZ"
            | "MR"
            | "MRX"
            | "MRY"
            | "MRZ"
            | "ML"
            | "MXL"
            | "MYL"
            | "MZL"
            | "MRL"
            | "MRXL"
            | "MRYL"
            | "MRZL"
            | "CHECK"
            | "REPREPARE"
    )
}

enum NoisePolicy {
    Single,
    Pair,
    Fallback,
}

fn noise_policy(gate: &str) -> NoisePolicy {
    match gate {
        "X_ERROR" | "Y_ERROR" | "Z_ERROR" | "DEPOLARIZE1" | "LOSS" | "ERASURE1" | "IDLE_LOSS"
        | "ERASURE_SITE" => NoisePolicy::Single,
        "DEPOLARIZE2" | "ERASURE2" | "POST_CZ_LOSS" | "CZ_ERASURE" => NoisePolicy::Pair,
        _ => NoisePolicy::Fallback,
    }
}

struct FallbackNoiseGroup {
    target_slots: Vec<usize>,
    lanes: Vec<usize>,
    raw_targets: Vec<Qp101TargetRef>,
}

fn noise_fallback_groups(
    gate: &str,
    raw_targets: &[Qp101TargetRef],
    num_qubits: usize,
) -> Result<Vec<FallbackNoiseGroup>, String> {
    let entries = raw_targets
        .iter()
        .enumerate()
        .filter_map(|(slot, target)| {
            target_ref_lane_unchecked(target).map(|qubit| (slot, qubit, target.clone()))
        })
        .collect::<Vec<_>>();
    let group_width = match gate {
        "PAULI_CHANNEL_2" => 2,
        "CORRELATED_ERROR" | "ELSE_CORRELATED_ERROR" | "E" => entries.len().max(1),
        _ => 1,
    };
    entries
        .chunks(group_width)
        .map(|group| {
            let lanes = group
                .iter()
                .map(|(_, qubit, _)| validate_lane(*qubit, num_qubits, gate))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(FallbackNoiseGroup {
                target_slots: group.iter().map(|(slot, _, _)| *slot).collect(),
                lanes,
                raw_targets: group.iter().map(|(_, _, target)| target.clone()).collect(),
            })
        })
        .collect()
}

fn target_ref_lane_unchecked(target: &Qp101TargetRef) -> Option<u32> {
    match target {
        Qp101TargetRef::Qubit { index, .. } => Some(*index),
        Qp101TargetRef::Pauli { qubit, .. } => Some(*qubit),
        Qp101TargetRef::Rec { .. } | Qp101TargetRef::Combiner | Qp101TargetRef::Sweep { .. } => {
            None
        }
    }
}

fn annotations_for_owned_target_slots(
    annotations: &[Qp101Annotation],
    target_slots: &[usize],
) -> Vec<Qp101Annotation> {
    annotations
        .iter()
        .filter(|annotation| {
            annotation.target_slots.is_empty()
                || annotation
                    .target_slots
                    .iter()
                    .any(|slot| target_slots.contains(slot))
        })
        .cloned()
        .collect()
}

fn noise_label(gate: &str) -> &str {
    match gate {
        "X_ERROR" => "XE",
        "Y_ERROR" => "YE",
        "Z_ERROR" => "ZE",
        "DEPOLARIZE1" => "D1",
        "DEPOLARIZE2" => "D2",
        "LOSS" => "LOSS",
        _ => gate,
    }
}

fn noise_param_note(params: &[f64]) -> Option<String> {
    if params.is_empty() {
        return None;
    }
    let values = params
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Some(values)
}

fn render_noise(
    out: &mut String,
    x: i32,
    num_qubits: usize,
    gate: &str,
    params: &[f64],
    raw_targets: &[Qp101TargetRef],
    annotations: &[Qp101Annotation],
    state: &mut RenderState,
) -> Result<(), String> {
    let lanes = raw_target_lanes(raw_targets, num_qubits, gate)?;
    let note = noise_param_note(params);
    let measurement_targets = measurement_targets(gate, &[], Some(raw_targets), num_qubits, state)?;

    match noise_policy(gate) {
        NoisePolicy::Single if !lanes.is_empty() => {
            for &lane in &lanes {
                render_noise_box(out, x, lane_y(lane), noise_label(gate));
                if let Some(note) = note.as_deref() {
                    render_param_note(out, x, &[lane], note, 0);
                }
            }
        }
        NoisePolicy::Pair if !lanes.is_empty() && lanes.len() % 2 == 0 => {
            for pair in lanes.chunks_exact(2) {
                render_noise_pair(out, x, pair[0], pair[1], noise_label(gate));
                if let Some(note) = note.as_deref() {
                    render_param_note(out, x, pair, note, 0);
                }
            }
        }
        _ => {
            if let Some(note) = note.as_deref() {
                render_param_note(
                    out,
                    x,
                    &lanes,
                    note,
                    usize::from(!measurement_targets.is_empty()),
                );
            }
            render_generic_box(out, x, num_qubits, gate, &lanes, "#fff7ed")?;
        }
    }

    render_measurement_anchors(
        out,
        x,
        &measurement_targets,
        state.interaction_digest.is_some(),
        None,
        &[],
    );
    let annotation_line_offset =
        usize::from(!measurement_targets.is_empty()) + usize::from(note.is_some());
    render_annotations_with_line_offset(out, x, &lanes, annotations, annotation_line_offset);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn render_fallback_noise(
    out: &mut String,
    x: i32,
    num_qubits: usize,
    gate: &str,
    params: &[f64],
    lanes: &[usize],
    raw_targets: &[Qp101TargetRef],
    annotations: &[Qp101Annotation],
    interaction: Option<&NoiseInteraction>,
    state: &mut RenderState,
) -> Result<(), String> {
    render_noise_interaction_start(out, gate, interaction);
    let note = noise_param_note(params);
    let measurement_targets = measurement_targets(gate, &[], Some(raw_targets), num_qubits, state)?;
    if let Some(note) = note.as_deref() {
        render_param_note(
            out,
            x,
            lanes,
            note,
            usize::from(!measurement_targets.is_empty()),
        );
    }
    render_generic_box(out, x, num_qubits, gate, lanes, "#fff7ed")?;
    render_measurement_anchors(
        out,
        x,
        &measurement_targets,
        state.interaction_digest.is_some(),
        None,
        &[],
    );
    let visible_annotations = visible_annotations_owned(annotations, state.visibility);
    let annotation_line_offset =
        usize::from(!measurement_targets.is_empty()) + usize::from(note.is_some());
    render_annotations_with_line_offset_vis(
        out,
        x,
        lanes,
        &visible_annotations,
        annotation_line_offset,
        state.visibility,
    );
    render_noise_interaction_end(out, interaction);
    Ok(())
}

fn render_param_note(out: &mut String, x: i32, lanes: &[usize], note: &str, line_offset: usize) {
    let y = lanes
        .iter()
        .min()
        .map(|lane| below_gate_text_y_with_offset(*lane, line_offset))
        .unwrap_or(TOP_MARGIN - 4);
    out.push_str(&format!(
        "<text class=\"param-note\" x=\"{x}\" y=\"{y}\" fill=\"#475467\" text-anchor=\"middle\" font-size=\"11\">{}</text>\n",
        escape_xml(note)
    ));
}

fn render_noise_box(out: &mut String, x: i32, y: i32, label: &str) {
    out.push_str(&format!(
        "<rect class=\"noise-box\" x=\"{}\" y=\"{}\" width=\"{GATE_WIDTH}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#9a3412\" fill=\"#fff7ed\" />\n",
        x - GATE_WIDTH / 2,
        y - GATE_HEIGHT / 2
    ));
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" fill=\"#111827\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
        escape_xml(label)
    ));
}

fn render_noise_box_absorbed(out: &mut String, x: i32, y: i32, label: &str) {
    out.push_str(&format!(
        "<rect class=\"noise-box noise-absorbed\" x=\"{}\" y=\"{}\" width=\"{GATE_WIDTH}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#94a3b8\" stroke-dasharray=\"3 2\" fill=\"#f8fafc\" fill-opacity=\"0.82\" />\n",
        x - GATE_WIDTH / 2,
        y - GATE_HEIGHT / 2
    ));
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" fill=\"#64748b\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
        escape_xml(label)
    ));
}

fn render_noise_pair_absorbed(out: &mut String, x: i32, lane_a: usize, lane_b: usize, label: &str) {
    let y1 = lane_y(lane_a);
    let y2 = lane_y(lane_b);
    out.push_str(&format!(
        "<line class=\"noise-pair noise-absorbed\" x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" stroke=\"#94a3b8\" stroke-width=\"1.2\" stroke-dasharray=\"3 2\" />\n"
    ));
    render_noise_box_absorbed(out, x, y1, label);
    render_noise_box_absorbed(out, x, y2, label);
}

fn render_noise_pair(out: &mut String, x: i32, lane_a: usize, lane_b: usize, label: &str) {
    let y1 = lane_y(lane_a);
    let y2 = lane_y(lane_b);
    out.push_str(&format!(
        "<line class=\"noise-pair\" x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" stroke=\"#9a3412\" stroke-width=\"1.5\" />\n"
    ));
    render_noise_box(out, x, y1, label);
    render_noise_box(out, x, y2, label);
}

fn render_single_qubit_boxes_with_effects(
    out: &mut String,
    x: i32,
    gate: &str,
    label: &str,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    visibility: SvgVisibility,
) {
    for (slot, &lane) in lanes.iter().enumerate() {
        let skipped_anno = annotations.iter().find(|a| {
            is_skipped_gate_annotation(a)
                && (a.target_slots.is_empty() || a.target_slots.contains(&slot))
        });
        let y = lane_y(lane);
        if let Some(anno) = skipped_anno {
            let span_attr = span_id_attr(anno);
            out.push_str(&format!(
                "<g class=\"gate-skipped\"{span_attr} data-visibility=\"private\">\n"
            ));
            out.push_str(&format!(
                "<rect class=\"gate-box gate-skipped\" x=\"{}\" y=\"{}\" width=\"{GATE_WIDTH}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#94a3b8\" stroke-dasharray=\"4 3\" fill=\"#f1f5f9\" opacity=\"0.80\" />\n",
                x - GATE_WIDTH / 2,
                y - GATE_HEIGHT / 2
            ));
            out.push_str(&format!(
                "<text x=\"{x}\" y=\"{y}\" fill=\"#64748b\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
                escape_xml(label)
            ));
            render_skipped_cross(out, x, y);
            out.push_str("</g>\n");
        } else if gate == "CHECK" {
            let check_width = GATE_WIDTH.max(46);
            let herald_anno = annotations.iter().find(|a| {
                a.tags.iter().any(|t| t == "erasure-herald")
                    && (a.target_slots.is_empty() || a.target_slots.contains(&slot))
            });
            let (fill, stroke, needle_dx, needle_dash, span_attr) = match (visibility, herald_anno) {
                (SvgVisibility::Public, Some(_)) => ("#e0f2fe", "#0284c7", 7, "", String::new()),
                (SvgVisibility::Private, Some(a)) if a.tags.iter().any(|t| t == "false_positive") => {
                    ("#fef3c7", "#d97706", 7, "", span_id_attr(a))
                }
                (SvgVisibility::Private, Some(a)) if a.tags.iter().any(|t| t == "false_negative") => {
                    ("#fee2e2", "#dc2626", -6, " stroke-dasharray=\"2 2\"", span_id_attr(a))
                }
                (SvgVisibility::Private, Some(a)) if a.tags.iter().any(|t| t == "true_positive") => {
                    ("#e0f2fe", "#0284c7", 7, "", span_id_attr(a))
                }
                (_, Some(a)) => ("#ecfeff", "#0e7490", 0, "", span_id_attr(a)),
                (_, None) => ("#ecfeff", "#0e7490", 0, "", String::new()),
            };
            let dual_rail_target = annotations
                .iter()
                .find(|a| {
                    a.kind == "interactive_target"
                        && (a.target_slots.is_empty() || a.target_slots.contains(&slot))
                })
                .and_then(|a| a.label.as_deref());
            // Non-destructive erasure check meter icon: rounded dial box + meter arc + needle + E subscript
            if let Some(dr_id) = dual_rail_target {
                out.push_str(&format!(
                    "<g class=\"gate-check dual-rail-site\" data-dual-rail-event-id=\"{}\"{span_attr} tabindex=\"0\" role=\"button\" aria-label=\"Edit erasure check\">\n",
                    escape_xml(dr_id)
                ));
            } else {
                out.push_str(&format!(
                    "<g class=\"gate-check\"{span_attr}>\n"
                ));
            }
            out.push_str(&format!(
                "<rect class=\"gate-box gate-check\" x=\"{}\" y=\"{}\" width=\"{check_width}\" height=\"{GATE_HEIGHT}\" rx=\"8\" ry=\"8\" stroke=\"{stroke}\" stroke-width=\"1.4\" fill=\"{fill}\" />\n",
                x - check_width / 2,
                y - GATE_HEIGHT / 2
            ));
            let arc_y = y + 3;
            out.push_str(&format!(
                "<path class=\"check-meter-arc\" d=\"M {} {arc_y} A 10 10 0 0 1 {} {arc_y}\" stroke=\"{stroke}\" stroke-width=\"1.3\" fill=\"none\" />\n",
                x - 10,
                x + 10
            ));
            out.push_str(&format!(
                "<line class=\"check-meter-needle\" x1=\"{x}\" y1=\"{arc_y}\" x2=\"{}\" y2=\"{}\" stroke=\"{stroke}\" stroke-width=\"1.5\"{needle_dash} />\n",
                x + needle_dx,
                y - 8
            ));
            out.push_str(&format!(
                "<text x=\"{x}\" y=\"{}\" fill=\"{stroke}\" text-anchor=\"middle\" font-size=\"9\" font-weight=\"700\">E</text>\n",
                y + 11
            ));
            out.push_str("</g>\n");
        } else if gate == "REPREPARE" {
            let box_width = GATE_WIDTH.max(label.chars().count() as i32 * 8 + 12);
            let span_attr = annotations
                .iter()
                .find(|a| a.target_slots.is_empty() || a.target_slots.contains(&slot))
                .map(span_id_attr)
                .unwrap_or_default();
            out.push_str(&format!(
                "<rect class=\"gate-box gate-reprepare\" x=\"{}\" y=\"{}\" width=\"{box_width}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#7c3aed\" stroke-dasharray=\"4 2\" fill=\"#f5f3ff\"{span_attr} />\n",
                x - box_width / 2,
                y - GATE_HEIGHT / 2
            ));
            out.push_str(&format!(
                "<text x=\"{x}\" y=\"{y}\" fill=\"#5b21b6\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"12\">{}</text>\n",
                escape_xml(label)
            ));
        } else {
            render_gate_box(out, x, y, label, "#ffffff");
        }
    }
}

fn render_skipped_cross(out: &mut String, x: i32, y: i32) {
    out.push_str(&format!(
        "<line class=\"skip-cross\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#dc2626\" stroke-width=\"2\" />\n",
        x - 8,
        y - 8,
        x + 8,
        y + 8
    ));
    out.push_str(&format!(
        "<line class=\"skip-cross\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#dc2626\" stroke-width=\"2\" />\n",
        x - 8,
        y + 8,
        x + 8,
        y - 8
    ));
}

#[allow(clippy::too_many_arguments)]
fn render_controlled_pair_with_annotations(
    out: &mut String,
    x: i32,
    control_lane: usize,
    target_lane: usize,
    control_slot: usize,
    target_slot: usize,
    gate: &str,
    annotations: &[&Qp101Annotation],
    visibility: SvgVisibility,
) {
    let visible = visible_annotation_refs(annotations, visibility);
    let skipped = visible.iter().copied().find(|a| is_skipped_gate_annotation(a));
    let control_y = lane_y(control_lane);
    let target_y = lane_y(target_lane);
    if let Some(anno) = skipped {
        let span_attr = span_id_attr(anno);
        out.push_str(&format!(
            "<g class=\"gate-skipped {gate}\"{span_attr} data-visibility=\"private\">\n"
        ));
        out.push_str(&format!(
            "<line class=\"{gate} gate-skipped\" x1=\"{x}\" y1=\"{control_y}\" x2=\"{x}\" y2=\"{target_y}\" stroke=\"#94a3b8\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\" />\n"
        ));
        out.push_str(&format!(
            "<circle class=\"control gate-skipped\" cx=\"{x}\" cy=\"{control_y}\" r=\"6\" fill=\"#94a3b8\" />\n"
        ));
        out.push_str(&format!(
            "<rect class=\"target {gate} gate-skipped\" x=\"{}\" y=\"{}\" width=\"{GATE_WIDTH}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#94a3b8\" stroke-dasharray=\"4 3\" fill=\"#f1f5f9\" opacity=\"0.80\" />\n",
            x - GATE_WIDTH / 2,
            target_y - GATE_HEIGHT / 2
        ));
        out.push_str(&format!(
            "<text x=\"{x}\" y=\"{target_y}\" fill=\"#64748b\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
            escape_xml(gate)
        ));
        let mid_y = (control_y + target_y) / 2;
        render_skipped_cross(out, x, mid_y);
        // Highlight surviving partner endpoint if partner_noise backaction is present
        for partner_anno in visible.iter().copied().filter(|a| {
            a.tags.iter().any(|t| t == "partner_noise")
        }) {
            if partner_anno.target_slots.contains(&control_slot) {
                out.push_str(&format!(
                    "<circle class=\"partner-noise-ring\" cx=\"{x}\" cy=\"{control_y}\" r=\"9\" fill=\"#fed7aa\" fill-opacity=\"0.55\" stroke=\"#c2410c\" stroke-width=\"1.5\" />\n"
                ));
            }
            if partner_anno.target_slots.contains(&target_slot) {
                out.push_str(&format!(
                    "<circle class=\"partner-noise-ring\" cx=\"{x}\" cy=\"{target_y}\" r=\"9\" fill=\"#fed7aa\" fill-opacity=\"0.55\" stroke=\"#c2410c\" stroke-width=\"1.5\" />\n"
                ));
            }
        }
        out.push_str("</g>\n");
    } else if let Some(spread_anno) = visible
        .iter()
        .copied()
        .find(|a| a.tags.iter().any(|t| t == "erasure_spread"))
    {
        let span_attr = span_id_attr(spread_anno);
        let dual_rail_target = visible
            .iter()
            .copied()
            .find(|a| a.kind == "interactive_target")
            .and_then(|a| a.label.as_deref());
        if let Some(dr_id) = dual_rail_target {
            out.push_str(&format!(
                "<g class=\"gate-spread {gate} dual-rail-site\" data-dual-rail-event-id=\"{}\"{span_attr} data-visibility=\"private\" tabindex=\"0\" role=\"button\" aria-label=\"Edit Gu I/2 spread error\">\n",
                escape_xml(dr_id)
            ));
        } else {
            out.push_str(&format!(
                "<g class=\"gate-spread {gate}\"{span_attr} data-visibility=\"private\">\n"
            ));
        }
        // Bold orange-crimson spread wire from erased endpoint toward surviving partner
        out.push_str(&format!(
            "<line class=\"erasure-spread-line {gate}\" x1=\"{x}\" y1=\"{control_y}\" x2=\"{x}\" y2=\"{target_y}\" stroke=\"#ea580c\" stroke-width=\"2.4\" />\n"
        ));
        let spread_to_control = spread_anno.target_slots.contains(&control_slot);
        let (src_y, dst_y) = if spread_to_control {
            (target_y, control_y)
        } else {
            (control_y, target_y)
        };
        let mid_y = (src_y + dst_y) / 2;
        let dir = if dst_y < src_y { -1 } else { 1 };
        out.push_str(&format!(
            "<polygon class=\"erasure-spread-arrow\" points=\"{},{} {},{} {},{}\" fill=\"#c2410c\" />\n",
            x,
            mid_y + dir * 6,
            x - 5,
            mid_y - dir * 4,
            x + 5,
            mid_y - dir * 4
        ));
        out.push_str(&format!(
            "<circle class=\"control\" cx=\"{x}\" cy=\"{control_y}\" r=\"6\" fill=\"{}\" />\n",
            if spread_to_control { "#c2410c" } else { "#dc2626" }
        ));
        out.push_str(&format!(
            "<rect class=\"target {gate}\" x=\"{}\" y=\"{}\" width=\"{GATE_WIDTH}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#c2410c\" stroke-width=\"1.6\" fill=\"#fff7ed\" />\n",
            x - GATE_WIDTH / 2,
            target_y - GATE_HEIGHT / 2
        ));
        out.push_str(&format!(
            "<text x=\"{x}\" y=\"{target_y}\" fill=\"#9a3412\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
            escape_xml(gate)
        ));
        // Emphasized I/2 depolarizing impact ring on the surviving live partner
        let live_y = if spread_to_control { control_y } else { target_y };
        out.push_str(&format!(
            "<circle class=\"partner-noise-ring\" cx=\"{x}\" cy=\"{live_y}\" r=\"10\" fill=\"#fed7aa\" fill-opacity=\"0.58\" stroke=\"#c2410c\" stroke-width=\"1.8\" />\n"
        ));
        out.push_str("</g>\n");
    } else if let Some(both_anno) = visible
        .iter()
        .copied()
        .find(|a| a.tags.iter().any(|t| t == "both_erased"))
    {
        let span_attr = span_id_attr(both_anno);
        out.push_str(&format!(
            "<g class=\"gate-both-erased {gate}\"{span_attr} data-visibility=\"private\">\n"
        ));
        out.push_str(&format!(
            "<line class=\"{gate}\" x1=\"{x}\" y1=\"{control_y}\" x2=\"{x}\" y2=\"{target_y}\" stroke=\"#94a3b8\" stroke-width=\"1.4\" stroke-dasharray=\"4 3\" />\n"
        ));
        out.push_str(&format!(
            "<circle class=\"control\" cx=\"{x}\" cy=\"{control_y}\" r=\"6\" fill=\"#94a3b8\" />\n"
        ));
        out.push_str(&format!(
            "<rect class=\"target {gate}\" x=\"{}\" y=\"{}\" width=\"{GATE_WIDTH}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#94a3b8\" stroke-dasharray=\"4 3\" fill=\"#f8fafc\" />\n",
            x - GATE_WIDTH / 2,
            target_y - GATE_HEIGHT / 2
        ));
        out.push_str(&format!(
            "<text x=\"{x}\" y=\"{target_y}\" fill=\"#64748b\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
            escape_xml(gate)
        ));
        out.push_str("</g>\n");
    } else {
        out.push_str(&format!(
            "<line class=\"{gate}\" x1=\"{x}\" y1=\"{control_y}\" x2=\"{x}\" y2=\"{target_y}\" stroke=\"#111827\" stroke-width=\"1.5\" />\n"
        ));
        out.push_str(&format!(
            "<circle class=\"control\" cx=\"{x}\" cy=\"{control_y}\" r=\"6\" fill=\"#111827\" />\n"
        ));
        if matches!(gate, "CZ" | "ZCZ") {
            out.push_str(&format!(
                "<circle class=\"target {gate}\" cx=\"{x}\" cy=\"{target_y}\" r=\"6\" fill=\"#111827\" />\n"
            ));
        } else {
            let radius = 12;
            out.push_str(&format!(
                "<circle class=\"target {gate}\" cx=\"{x}\" cy=\"{target_y}\" r=\"{radius}\" stroke=\"#111827\" stroke-width=\"1.5\" fill=\"#ffffff\" />\n"
            ));
            out.push_str(&format!(
                "<line class=\"target-plus\" x1=\"{}\" y1=\"{target_y}\" x2=\"{}\" y2=\"{target_y}\" stroke=\"#111827\" stroke-width=\"1.5\" />\n",
                x - radius,
                x + radius
            ));
            out.push_str(&format!(
                "<line class=\"target-plus\" x1=\"{x}\" y1=\"{}\" x2=\"{x}\" y2=\"{}\" stroke=\"#111827\" stroke-width=\"1.5\" />\n",
                target_y - radius,
                target_y + radius
            ));
        }
    }
    let ctrl_annos: Vec<&Qp101Annotation> = visible
        .iter()
        .copied()
        .filter(|a| {
            !is_skipped_gate_annotation(a)
                && (a.target_slots.contains(&control_slot) && !a.target_slots.contains(&target_slot))
        })
        .collect();
    let targ_annos: Vec<&Qp101Annotation> = visible
        .iter()
        .copied()
        .filter(|a| {
            !is_skipped_gate_annotation(a)
                && (a.target_slots.contains(&target_slot) && !a.target_slots.contains(&control_slot))
        })
        .collect();
    let shared_annos: Vec<&Qp101Annotation> = visible
        .iter()
        .copied()
        .filter(|a| {
            !is_skipped_gate_annotation(a)
                && (a.target_slots.is_empty()
                    || (a.target_slots.contains(&control_slot)
                        && a.target_slots.contains(&target_slot)))
        })
        .collect();
    if !ctrl_annos.is_empty() {
        render_sample_annotation_refs_vis(out, x, &[control_lane], &ctrl_annos, visibility);
    }
    if !targ_annos.is_empty() {
        render_sample_annotation_refs_vis(out, x, &[target_lane], &targ_annos, visibility);
    }
    if !shared_annos.is_empty() {
        let upper = control_lane.min(target_lane);
        render_sample_annotation_refs_vis(out, x, &[upper], &shared_annos, visibility);
    }
    let non_sample_annos: Vec<&Qp101Annotation> = visible
        .iter()
        .copied()
        .filter(|a| !is_sample_annotation(a) && a.kind != "interactive_target")
        .collect();
    if !non_sample_annos.is_empty() {
        let lanes = [control_lane.min(target_lane), control_lane.max(target_lane)];
        render_annotation_refs_with_line_offset_vis(out, x, &lanes, &non_sample_annos, 0, visibility);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_swap_pair_with_annotations(
    out: &mut String,
    x: i32,
    lane_a: usize,
    lane_b: usize,
    slot_a: usize,
    slot_b: usize,
    annotations: &[&Qp101Annotation],
    visibility: SvgVisibility,
) {
    let visible = visible_annotation_refs(annotations, visibility);
    let skipped = visible.iter().copied().find(|a| is_skipped_gate_annotation(a));
    let y1 = lane_y(lane_a);
    let y2 = lane_y(lane_b);
    let stroke = if skipped.is_some() { "#94a3b8" } else { "#0f172a" };
    let dash = if skipped.is_some() {
        " stroke-dasharray=\"4 3\""
    } else {
        ""
    };
    if let Some(anno) = skipped {
        let span_attr = span_id_attr(anno);
        out.push_str(&format!(
            "<g class=\"gate-skipped SWAP\"{span_attr} data-visibility=\"private\">\n"
        ));
    }
    out.push_str(&format!(
        "<line class=\"SWAP\" x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" stroke=\"{stroke}\" stroke-width=\"1.5\"{dash} />\n"
    ));
    for y in [y1, y2] {
        out.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{stroke}\" stroke-width=\"1.5\" />\n",
            x - 7,
            y - 7,
            x + 7,
            y + 7
        ));
        out.push_str(&format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{stroke}\" stroke-width=\"1.5\" />\n",
            x - 7,
            y + 7,
            x + 7,
            y - 7
        ));
    }
    if skipped.is_some() {
        render_skipped_cross(out, x, (y1 + y2) / 2);
        out.push_str("</g>\n");
    }
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{}\" fill=\"#475467\" text-anchor=\"middle\" font-size=\"11\">SWAP</text>\n",
        above_gate_text_y_for_row(lane_a.min(lane_b), 0)
    ));
    let non_skip: Vec<&Qp101Annotation> = visible
        .iter()
        .copied()
        .filter(|a| !is_skipped_gate_annotation(a))
        .collect();
    if !non_skip.is_empty() {
        let a_annos: Vec<&Qp101Annotation> = non_skip
            .iter()
            .copied()
            .filter(|a| a.target_slots.contains(&slot_a) && !a.target_slots.contains(&slot_b))
            .collect();
        let b_annos: Vec<&Qp101Annotation> = non_skip
            .iter()
            .copied()
            .filter(|a| a.target_slots.contains(&slot_b) && !a.target_slots.contains(&slot_a))
            .collect();
        if !a_annos.is_empty() {
            render_sample_annotation_refs_vis(out, x, &[lane_a], &a_annos, visibility);
        }
        if !b_annos.is_empty() {
            render_sample_annotation_refs_vis(out, x, &[lane_b], &b_annos, visibility);
        }
    }
}

fn render_generic_box(
    out: &mut String,
    x: i32,
    _num_qubits: usize,
    label: &str,
    lanes: &[usize],
    fill: &str,
) -> Result<(), String> {
    if lanes.is_empty() {
        render_top_note(out, x, label);
        return Ok(());
    }
    let min_lane = *lanes.iter().min().expect("checked non-empty");
    let max_lane = *lanes.iter().max().expect("checked non-empty");
    let top = lane_y(min_lane) - GATE_HEIGHT / 2;
    let bottom = lane_y(max_lane) + GATE_HEIGHT / 2;
    let height = bottom - top;
    out.push_str(&format!(
        "<rect class=\"gate-box\" x=\"{}\" y=\"{top}\" width=\"{GATE_WIDTH}\" height=\"{height}\" rx=\"4\" ry=\"4\" stroke=\"#111827\" fill=\"{fill}\" />\n",
        x - GATE_WIDTH / 2
    ));
    let text_y = (top + bottom) / 2;
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{text_y}\" fill=\"#111827\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
        escape_xml(label)
    ));
    Ok(())
}

fn render_gate_box(out: &mut String, x: i32, y: i32, label: &str, fill: &str) {
    render_gate_box_with_width(out, x, y, GATE_WIDTH, label, fill);
}

fn render_gate_box_with_width(
    out: &mut String,
    x: i32,
    y: i32,
    width: i32,
    label: &str,
    fill: &str,
) {
    out.push_str(&format!(
        "<rect class=\"gate-box\" x=\"{}\" y=\"{}\" width=\"{width}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"#111827\" fill=\"{fill}\" />\n",
        x - width / 2,
        y - GATE_HEIGHT / 2
    ));
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" fill=\"#111827\" text-anchor=\"middle\" dominant-baseline=\"middle\">{}</text>\n",
        escape_xml(label)
    ));
}

fn render_source_operation(
    out: &mut String,
    x: i32,
    lane: usize,
    label: &str,
    source: &str,
    highlighted: bool,
    interaction: Option<&(&'static str, String)>,
) {
    if let Some((kind, id)) = interaction {
        out.push_str(&format!(
            "<g class=\"{kind}\" data-{kind}-id=\"{}\" tabindex=\"0\" role=\"button\">\n",
            escape_xml(id)
        ));
    }
    render_source_gate_box(
        out,
        x,
        lane_y(lane),
        source_gate_width(label),
        label,
        highlighted,
    );
    out.push_str(&format!(
        "<text class=\"source-label\" x=\"{x}\" y=\"{}\" fill=\"#475467\" text-anchor=\"middle\" font-size=\"11\">{}</text>\n",
        below_gate_text_y(lane),
        escape_xml(source)
    ));
    if interaction.is_some() {
        out.push_str("</g>\n");
    }
}

fn render_source_gate_box(
    out: &mut String,
    x: i32,
    y: i32,
    width: i32,
    label: &str,
    highlighted: bool,
) {
    let fill = if highlighted { "#dbeafe" } else { "#f8fafc" };
    let stroke = if highlighted { "#2563eb" } else { "#111827" };
    let text_fill = if highlighted { "#1d4ed8" } else { "#111827" };
    out.push_str(&format!(
        "<rect class=\"gate-box\" x=\"{}\" y=\"{}\" width=\"{width}\" height=\"{GATE_HEIGHT}\" rx=\"4\" ry=\"4\" stroke=\"{stroke}\" fill=\"{fill}\" />\n",
        x - width / 2,
        y - GATE_HEIGHT / 2
    ));
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{y}\" fill=\"{text_fill}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"11\">{}</text>\n",
        escape_xml(label)
    ));
}

fn source_operation_column_span_for_item(label: &str, source: &str) -> usize {
    let width = source_gate_width(label).max(source_text_width(source));
    source_operation_column_span_for_width(width)
}

fn source_operation_column_span_for_width(width: i32) -> usize {
    usize::try_from((width + COLUMN_GAP - 1) / COLUMN_GAP)
        .unwrap_or(1)
        .max(SOURCE_OPERATION_MIN_COLUMN_SPAN)
}

fn source_gate_width(label: &str) -> i32 {
    let text_width = label.chars().count() as i32 * SOURCE_GATE_CHAR_WIDTH + SOURCE_GATE_TEXT_PAD;
    SOURCE_GATE_MIN_WIDTH.max(text_width)
}

fn source_text_width(source: &str) -> i32 {
    source.chars().count() as i32 * SOURCE_GATE_CHAR_WIDTH + SOURCE_GATE_TEXT_PAD
}

fn render_tick(out: &mut String, x: i32, num_qubits: usize, annotations: &[Qp101Annotation]) {
    let y1 = lane_y(0) - GATE_HEIGHT / 2;
    let y2 = lane_y(num_qubits.saturating_sub(1)) + GATE_HEIGHT / 2;
    out.push_str(&format!(
        "<line class=\"tick\" x1=\"{x}\" y1=\"{y1}\" x2=\"{x}\" y2=\"{y2}\" stroke=\"#98a2b3\" stroke-width=\"1\" stroke-dasharray=\"4 4\" />\n"
    ));
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{}\" fill=\"#475467\" text-anchor=\"middle\">tick</text>\n",
        y1 - 8
    ));
    render_annotations(out, x, &[0], annotations);
}

fn render_top_note(out: &mut String, x: i32, label: &str) {
    out.push_str(&format!(
        "<text x=\"{x}\" y=\"{}\" fill=\"#475467\" text-anchor=\"middle\">{}</text>\n",
        TOP_MARGIN - 18,
        escape_xml(label)
    ));
}

fn render_repeat_backgrounds(out: &mut String, groups: &[RepeatGroupSpan], num_qubits: usize) {
    for group in groups.iter().rev() {
        render_repeat_group_background(out, group, num_qubits);
        render_repeat_iteration_boundary_lines(out, group, num_qubits);
    }
}

fn render_repeat_labels(
    out: &mut String,
    groups: &[RepeatGroupSpan],
    num_qubits: usize,
    content_y_offset: i32,
) {
    for group in groups.iter().rev() {
        render_repeat_group_label(out, group);
        render_repeat_iteration_labels(out, group, num_qubits, content_y_offset);
    }
}

fn render_repeat_group_background(out: &mut String, group: &RepeatGroupSpan, num_qubits: usize) {
    let x_start = x_for_column(group.start_column);
    let x_end = x_for_column(group.end_column);
    let left = x_start - COLUMN_GAP / 2 + REPEAT_GROUP_X_PAD;
    let right = x_end + COLUMN_GAP / 2 - REPEAT_GROUP_X_PAD;
    let top = lane_y(0) - GATE_HEIGHT / 2 - REPEAT_GROUP_TOP_PAD;
    let bottom = lane_y(num_qubits.saturating_sub(1)) + GATE_HEIGHT / 2 + REPEAT_GROUP_BOTTOM_PAD;
    let width = right - left;
    let height = bottom - top;
    out.push_str(&format!(
        "<rect class=\"repeat-group\" x=\"{left}\" y=\"{top}\" width=\"{width}\" height=\"{height}\" rx=\"6\" ry=\"6\" stroke=\"#98a2b3\" stroke-width=\"1\" stroke-dasharray=\"6 4\" fill=\"#f8fafc\" />\n"
    ));
}

fn render_repeat_group_label(out: &mut String, group: &RepeatGroupSpan) {
    let x_start = x_for_column(group.start_column);
    let x_end = x_for_column(group.end_column);
    let left = x_start - COLUMN_GAP / 2 + REPEAT_GROUP_X_PAD;
    let right = x_end + COLUMN_GAP / 2 - REPEAT_GROUP_X_PAD;
    out.push_str(&format!(
        "<text class=\"repeat-group-label\" x=\"{}\" y=\"{}\" fill=\"#475467\" text-anchor=\"start\" font-size=\"12\">repeat x{}</text>\n",
        repeat_group_label_x(left, right, group.depth),
        repeat_group_label_y(),
        group.count
    ));
}

fn repeat_group_label_x(left: i32, right: i32, depth: usize) -> i32 {
    let min_x = left + REPEAT_GROUP_LABEL_X_PAD;
    let max_x = (right - REPEAT_GROUP_LABEL_X_PAD).max(min_x);
    let desired_x = min_x + depth as i32 * REPEAT_GROUP_LABEL_DEPTH_STAGGER;
    desired_x.min(max_x)
}

fn render_repeat_annotations(
    out: &mut String,
    group: &RepeatGroupSpan,
    annotations: &[Qp101Annotation],
) {
    let x_start = x_for_column(group.start_column);
    let x_end = x_for_column(group.end_column);
    let left = x_start - COLUMN_GAP / 2 + REPEAT_GROUP_X_PAD;
    let right = x_end + COLUMN_GAP / 2 - REPEAT_GROUP_X_PAD;
    render_annotations_with_line_offset(
        out,
        repeat_group_label_x(left, right, group.depth),
        &[0],
        annotations,
        REPEAT_ANNOTATION_LINE_OFFSET,
    );
}

fn render_repeat_iteration_boundary_lines(
    out: &mut String,
    group: &RepeatGroupSpan,
    num_qubits: usize,
) {
    let top = lane_y(0) - GATE_HEIGHT / 2 - REPEAT_GROUP_TOP_PAD;
    let bottom = lane_y(num_qubits.saturating_sub(1)) + GATE_HEIGHT / 2 + REPEAT_GROUP_BOTTOM_PAD;
    for &start_column in group.iteration_starts.iter().skip(1) {
        let x = x_for_column(start_column) - COLUMN_GAP / 2;
        out.push_str(&format!(
            "<line class=\"repeat-iteration-boundary\" x1=\"{x}\" y1=\"{top}\" x2=\"{x}\" y2=\"{bottom}\" stroke=\"#98a2b3\" stroke-width=\"1\" stroke-dasharray=\"4 4\" />\n"
        ));
    }
}

fn render_repeat_iteration_labels(
    out: &mut String,
    group: &RepeatGroupSpan,
    num_qubits: usize,
    content_y_offset: i32,
) {
    for (iteration_offset, &start_column) in group.iteration_starts.iter().enumerate().skip(1) {
        let x = x_for_column(start_column) - COLUMN_GAP / 2;
        out.push_str(&format!(
            "<text class=\"repeat-iteration-label\" x=\"{x}\" y=\"{}\" fill=\"#475467\" text-anchor=\"middle\" font-size=\"11\">iter {}</text>\n",
            repeat_iteration_label_y(num_qubits) + content_y_offset,
            iteration_offset + 1
        ));
    }
}

fn repeat_group_label_y() -> i32 {
    lane_y(0) - GATE_HEIGHT / 2 - REPEAT_GROUP_LABEL_GATE_GAP
}

fn repeat_iteration_label_y(num_qubits: usize) -> i32 {
    lane_y(num_qubits.saturating_sub(1)) + GATE_HEIGHT / 2 + REPEAT_GROUP_BOTTOM_PAD - 4
}

fn render_annotations(out: &mut String, x: i32, lanes: &[usize], annotations: &[Qp101Annotation]) {
    render_annotations_with_line_offset(out, x, lanes, annotations, 0);
}

fn render_annotations_with_line_offset(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
) {
    render_sample_annotations(out, x, lanes, annotations);
    render_below_annotations_with_line_offset(out, x, lanes, annotations, line_offset);
}

fn render_annotations_with_line_offset_vis(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
    visibility: SvgVisibility,
) {
    let refs: Vec<&Qp101Annotation> = annotations.iter().collect();
    render_sample_annotation_refs_vis(out, x, lanes, &refs, visibility);
    render_below_annotation_refs_with_line_offset_vis(out, x, lanes, &refs, line_offset, visibility);
}

fn render_gate_annotations_with_line_offset_vis(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    measurement_targets: &[MeasurementTarget],
    line_offset: usize,
    visibility: SvgVisibility,
) {
    let non_skip: Vec<&Qp101Annotation> = annotations
        .iter()
        .filter(|annotation| !is_skipped_gate_annotation(annotation))
        .collect();
    if measurement_targets.is_empty() {
        let operation_annotations = non_skip
            .iter()
            .copied()
            .filter(|annotation| is_sample_annotation(annotation) && annotation.target_slots.is_empty())
            .collect::<Vec<_>>();
        render_sample_annotation_slice_vis(out, x, lanes, &operation_annotations, visibility);

        for (slot, &lane) in lanes.iter().enumerate() {
            let slot_annotations = non_skip
                .iter()
                .copied()
                .filter(|annotation| {
                    is_sample_annotation(annotation) && annotation.target_slots.contains(&slot)
                })
                .collect::<Vec<_>>();
            render_sample_annotation_slice_vis(out, x, &[lane], &slot_annotations, visibility);
        }
        render_below_annotation_refs_with_line_offset_vis(
            out,
            x,
            lanes,
            &non_skip,
            line_offset,
            visibility,
        );
        return;
    }

    let operation_annotations = non_skip
        .iter()
        .copied()
        .filter(|annotation| is_sample_annotation(annotation) && annotation.target_slots.is_empty())
        .collect::<Vec<_>>();
    render_sample_annotation_slice_vis(out, x, lanes, &operation_annotations, visibility);

    for target in measurement_targets {
        let target_annotations = non_skip
            .iter()
            .copied()
            .filter(|annotation| {
                is_sample_annotation(annotation)
                    && annotation.target_slots.contains(&target.target_slot)
            })
            .collect::<Vec<_>>();
        render_sample_annotation_slice_vis(out, x, &[target.lane], &target_annotations, visibility);
    }

    render_below_annotation_refs_with_line_offset_vis(
        out,
        x,
        lanes,
        &non_skip,
        line_offset,
        visibility,
    );
}

fn render_source_annotations_with_line_offset(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
) {
    render_source_sample_annotations(out, x, lanes, annotations);
    render_below_annotations_with_line_offset(out, x, lanes, annotations, line_offset);
}

fn render_below_annotations_with_line_offset(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
    line_offset: usize,
) {
    let base_lane = lanes.first().copied().unwrap_or(0);
    let base_y = below_gate_text_y_with_offset(base_lane, line_offset);
    let mut below_index = 0usize;
    for annotation in annotations
        .iter()
        .filter(|annotation| !is_sample_annotation(annotation))
    {
        render_annotation_text(
            out,
            x,
            base_y + below_index as i32 * ANNOTATION_LINE_GAP,
            annotation,
            None,
        );
        below_index += 1;
    }
}

fn render_annotation_refs_with_line_offset_vis(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[&Qp101Annotation],
    line_offset: usize,
    visibility: SvgVisibility,
) {
    render_sample_annotation_refs_vis(out, x, lanes, annotations, visibility);
    render_below_annotation_refs_with_line_offset_vis(out, x, lanes, annotations, line_offset, visibility);
}

fn render_below_annotation_refs_with_line_offset_vis(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[&Qp101Annotation],
    line_offset: usize,
    visibility: SvgVisibility,
) {
    let base_lane = lanes.first().copied().unwrap_or(0);
    let base_y = below_gate_text_y_with_offset(base_lane, line_offset);
    let mut below_index = 0usize;
    for annotation in annotations
        .iter()
        .copied()
        .filter(|annotation| !is_sample_annotation(annotation) && annotation.kind != "interactive_target")
    {
        render_annotation_text_vis(
            out,
            x,
            base_y + below_index as i32 * ANNOTATION_LINE_GAP,
            annotation,
            None,
            visibility,
        );
        below_index += 1;
    }
}

fn render_sample_annotation_refs_vis(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[&Qp101Annotation],
    visibility: SvgVisibility,
) {
    let sample_annotations = annotations
        .iter()
        .copied()
        .filter(|annotation| is_sample_annotation(annotation))
        .collect::<Vec<_>>();
    render_sample_annotation_slice_vis(out, x, lanes, &sample_annotations, visibility);
}

fn render_sample_annotation_slice_vis(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[&Qp101Annotation],
    visibility: SvgVisibility,
) {
    if annotations.is_empty() {
        return;
    }
    let base_lane = lanes.first().copied().unwrap_or(0);
    let mut used_above_rows = Vec::new();
    let mut below_row = 0usize;
    for annotation in annotations {
        let content = sample_annotation_content_vis(annotation, visibility);
        let place_below = annotation
            .context
            .as_ref()
            .and_then(|c| c.get("annotation_kind"))
            .and_then(serde_json::Value::as_str)
            == Some("recovery");
        let y = if place_below {
            let y = below_gate_text_y_with_offset(base_lane, below_row);
            below_row += 1;
            y
        } else {
            let mut row = 0usize;
            while used_above_rows.contains(&row) {
                row += 1;
            }
            used_above_rows.push(row);
            above_gate_text_y_for_row(base_lane, row)
        };
        render_annotation_text_vis(out, x, y, annotation, Some(&content), visibility);
    }
}

fn render_annotation_text_vis(
    out: &mut String,
    x: i32,
    y: i32,
    annotation: &Qp101Annotation,
    content_override: Option<&str>,
    visibility: SvgVisibility,
) {
    let mut parts = Vec::new();
    parts.push(annotation.kind.clone());
    if let Some(label) = annotation.label.as_deref() {
        parts.push(label.to_string());
    }
    if let Some(text) = annotation.text.as_deref() {
        parts.push(text.to_string());
    }
    let fallback_content;
    let raw_content = if let Some(content) = content_override {
        content
    } else {
        fallback_content = parts.join(": ");
        &fallback_content
    };
    let content = escape_xml(raw_content);
    let attrs = annotation_svg_attrs_vis(annotation, visibility);
    out.push_str(&format!(
        "<text {attrs} x=\"{x}\" y=\"{y}\" text-anchor=\"middle\" font-size=\"11\">{content}</text>\n",
    ));
}

fn sample_annotation_content_vis(annotation: &Qp101Annotation, visibility: SvgVisibility) -> String {
    if visibility == SvgVisibility::Public {
        if annotation.tags.iter().any(|t| t == "erasure-herald") {
            let public_label = annotation
                .context
                .as_ref()
                .and_then(|c| c.get("public_label"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("FLAG");
            return match annotation.text.as_deref() {
                Some(text) if !text.is_empty() => format!("{public_label}: {text}"),
                _ => public_label.to_string(),
            };
        }
        if let Some(ctx) = annotation.context.as_ref() {
            if let Some(public_label) = ctx.get("public_label").and_then(serde_json::Value::as_str) {
                return match annotation.text.as_deref() {
                    Some(text) if !text.is_empty() => format!("{public_label}: {text}"),
                    _ => public_label.to_string(),
                };
            }
            if ctx.get("annotation_kind").and_then(serde_json::Value::as_str) == Some("measurement")
                && ctx.get("loss_visible").and_then(serde_json::Value::as_bool) != Some(true)
                && ctx.get("loss_cause").and_then(serde_json::Value::as_bool) == Some(true)
            {
                let bit = ctx.get("bit").and_then(serde_json::Value::as_bool).unwrap_or(true);
                let label = if bit { "1" } else { "0" };
                return match annotation.text.as_deref() {
                    Some(text) if !text.is_empty() => format!("{label}: {text}"),
                    _ => label.to_string(),
                };
            }
        }
    }
    sample_annotation_content(annotation)
}

fn is_skipped_gate_annotation(annotation: &Qp101Annotation) -> bool {
    annotation.tags.iter().any(|t| t == "gate-effect")
        && annotation
            .context
            .as_ref()
            .and_then(|c| c.get("effect"))
            .and_then(serde_json::Value::as_str)
            == Some("skipped")
}

fn annotation_visible(annotation: &Qp101Annotation, visibility: SvgVisibility) -> bool {
    if visibility == SvgVisibility::Private {
        return true;
    }
    if annotation.tags.iter().any(|t| t == "gate-effect") {
        return false;
    }
    if annotation.tags.iter().any(|t| t == "erasure-herald") {
        return annotation
            .context
            .as_ref()
            .and_then(|c| c.get("public_flag"))
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
    }
    if let Some(ctx) = annotation.context.as_ref() {
        if ctx.get("visibility").and_then(serde_json::Value::as_str) == Some("private") {
            return false;
        }
        if ctx.get("annotation_kind").and_then(serde_json::Value::as_str) == Some("noise") {
            return false;
        }
    }
    true
}

fn visible_annotation_refs<'a>(
    annotations: &[&'a Qp101Annotation],
    visibility: SvgVisibility,
) -> Vec<&'a Qp101Annotation> {
    annotations
        .iter()
        .copied()
        .filter(|a| annotation_visible(a, visibility))
        .collect()
}

fn visible_annotations_owned(
    annotations: &[Qp101Annotation],
    visibility: SvgVisibility,
) -> Vec<Qp101Annotation> {
    annotations
        .iter()
        .filter(|a| annotation_visible(a, visibility))
        .cloned()
        .collect()
}

fn span_id_attr(annotation: &Qp101Annotation) -> String {
    annotation
        .context
        .as_ref()
        .and_then(|c| c.get("span_id"))
        .and_then(serde_json::Value::as_str)
        .map(|id| format!(" data-span-id=\"{}\"", escape_xml(id)))
        .unwrap_or_default()
}

fn render_sample_annotations(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
) {
    let sample_annotations = annotations
        .iter()
        .filter(|annotation| is_sample_annotation(annotation))
        .collect::<Vec<_>>();
    render_sample_annotation_slice(out, x, lanes, &sample_annotations);
}

fn render_source_sample_annotations(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[Qp101Annotation],
) {
    let sample_annotations = annotations
        .iter()
        .filter(|annotation| {
            is_sample_annotation(annotation) && !is_source_block_highlight_annotation(annotation)
        })
        .collect::<Vec<_>>();
    render_sample_annotation_slice(out, x, lanes, &sample_annotations);
}

fn render_sample_annotation_slice(
    out: &mut String,
    x: i32,
    lanes: &[usize],
    annotations: &[&Qp101Annotation],
) {
    if annotations.is_empty() {
        return;
    }
    let base_lane = lanes.first().copied().unwrap_or(0);
    let mut used_rows = Vec::new();
    for annotation in annotations {
        let mut row = 0usize;
        while used_rows.contains(&row) {
            row += 1;
        }
        used_rows.push(row);
        render_annotation_text(
            out,
            x,
            above_gate_text_y_for_row(base_lane, row),
            annotation,
            Some(&sample_annotation_content(annotation)),
        );
    }
}

fn render_annotation_text(
    out: &mut String,
    x: i32,
    y: i32,
    annotation: &Qp101Annotation,
    content_override: Option<&str>,
) {
    let mut parts = Vec::new();
    parts.push(annotation.kind.clone());
    if let Some(label) = annotation.label.as_deref() {
        parts.push(label.to_string());
    }
    if let Some(text) = annotation.text.as_deref() {
        parts.push(text.to_string());
    }
    let fallback_content;
    let raw_content = if let Some(content) = content_override {
        content
    } else {
        fallback_content = parts.join(": ");
        &fallback_content
    };
    let content = escape_xml(raw_content);
    let attrs = annotation_svg_attrs(annotation);
    out.push_str(&format!(
        "<text {attrs} x=\"{x}\" y=\"{y}\" text-anchor=\"middle\" font-size=\"11\">{content}</text>\n",
    ));
}

fn sample_annotation_content(annotation: &Qp101Annotation) -> String {
    match (annotation.label.as_deref(), annotation.text.as_deref()) {
        (Some(label), Some(text)) if !text.is_empty() => format!("{label}: {text}"),
        (Some(label), _) => label.to_string(),
        (None, Some(text)) => text.to_string(),
        (None, None) => annotation.kind.clone(),
    }
}

fn is_sample_annotation(annotation: &Qp101Annotation) -> bool {
    annotation
        .tags
        .iter()
        .any(|tag| tag == "sample-trace" || tag == "query-result")
}

fn source_block_highlighted(annotations: &[Qp101Annotation]) -> bool {
    annotations.iter().any(is_source_block_highlight_annotation)
}

fn is_source_block_highlight_annotation(annotation: &Qp101Annotation) -> bool {
    is_sample_annotation(annotation) && is_info_annotation(annotation)
}

fn is_info_annotation(annotation: &Qp101Annotation) -> bool {
    annotation.style.as_ref().is_some_and(|style| {
        matches!(style.preset.as_deref(), Some("info" | "blue"))
            || matches!(style.color.as_deref(), Some("info" | "blue"))
    })
}

fn annotation_svg_attrs(annotation: &Qp101Annotation) -> String {
    annotation_svg_attrs_vis(annotation, SvgVisibility::Private)
}

fn annotation_svg_attrs_vis(annotation: &Qp101Annotation, visibility: SvgVisibility) -> String {
    let mut classes = vec!["annotation".to_string()];
    let mut attrs = Vec::new();
    let is_public_herald =
        visibility == SvgVisibility::Public && annotation.tags.iter().any(|t| t == "erasure-herald");
    if !is_public_herald
        && let Some(style) = annotation.style.as_ref()
    {
        if let Some(preset) = style.preset.as_deref() {
            classes.push(format!("annotation-preset-{}", css_token(preset)));
            attrs.push(format!("data-style-preset=\"{}\"", escape_xml(preset)));
        }
        if let Some(highlight) = style.highlight {
            attrs.push(format!("data-style-highlight=\"{highlight}\""));
        }
    }
    if !annotation.tags.is_empty() {
        let tags: Vec<&str> = if is_public_herald {
            annotation
                .tags
                .iter()
                .map(String::as_str)
                .filter(|t| {
                    !matches!(
                        *t,
                        "true_positive" | "false_positive" | "false_negative" | "true_negative"
                    )
                })
                .collect()
        } else {
            annotation.tags.iter().map(String::as_str).collect()
        };
        if !tags.is_empty() {
            attrs.push(format!(
                "data-annotation-tags=\"{}\"",
                escape_xml(&tags.join(" "))
            ));
        }
    }
    if visibility == SvgVisibility::Private
        && let Some(span_id) = annotation
            .context
            .as_ref()
            .and_then(|c| c.get("span_id"))
            .and_then(serde_json::Value::as_str)
    {
        attrs.push(format!("data-span-id=\"{}\"", escape_xml(span_id)));
    }
    attrs.insert(0, format!("class=\"{}\"", classes.join(" ")));
    let fill = if is_public_herald {
        "#0284c7".to_string()
    } else {
        annotation_fill(annotation)
    };
    attrs.push(format!("fill=\"{}\"", escape_xml(&fill)));
    attrs.join(" ")
}

fn annotation_fill(annotation: &Qp101Annotation) -> String {
    annotation
        .style
        .as_ref()
        .and_then(|style| style.color.as_deref())
        .map(annotation_color)
        .or_else(|| {
            annotation
                .style
                .as_ref()
                .and_then(|style| style.preset.as_deref())
                .map(annotation_color)
        })
        .unwrap_or("#7a5af8")
        .to_string()
}

fn annotation_color(value: &str) -> &str {
    match value {
        "danger" | "red" => "#dc2626",
        "info" | "blue" => "#2563eb",
        "warning" | "yellow" => "#ca8a04",
        "success" | "green" => "#16a34a",
        other => other,
    }
}

fn css_token(value: &str) -> String {
    let mut token = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            token.push(ch);
        } else {
            token.push('-');
        }
    }
    if token.is_empty() {
        "custom".to_string()
    } else {
        token
    }
}

fn measurement_annotation_line_offset(targets: &[MeasurementTarget]) -> usize {
    usize::from(!targets.is_empty())
}

fn render_measurement_anchors(
    out: &mut String,
    x: i32,
    targets: &[MeasurementTarget],
    interactive: bool,
    measurement_flip_gate: Option<&str>,
    measurement_flip_interactions: &[NoiseInteraction],
) {
    for (target_index, target) in targets.iter().enumerate() {
        if interactive {
            let ids = (0..target.output_count)
                .map(|offset| format!("m{}", target.first_index + offset))
                .collect::<Vec<_>>()
                .join(" ");
            if let (Some(gate), Some(interaction)) = (
                measurement_flip_gate,
                measurement_flip_interactions.get(target_index),
            ) {
                out.push_str(&format!(
                    "<g class=\"noise-site measurement\" data-noise-site-id=\"{}\" data-noise-event-id=\"{}\" data-measurement-ids=\"{}\" tabindex=\"0\" role=\"button\" aria-label=\"Inspect {} measurement flip\">\n",
                    escape_xml(&interaction.site_id),
                    escape_xml(&interaction.event_id),
                    escape_xml(&ids),
                    escape_xml(gate),
                ));
            } else {
                out.push_str(&format!(
                    "<g class=\"measurement\" data-measurement-ids=\"{}\" tabindex=\"0\" role=\"button\">\n",
                    escape_xml(&ids)
                ));
            }
        }
        out.push_str(&format!(
            "<text class=\"measurement-anchor\" x=\"{x}\" y=\"{}\" fill=\"#2563eb\" text-anchor=\"middle\" font-size=\"11\">{}</text>\n",
            below_gate_text_y(target.lane),
            escape_xml(&target.anchor())
        ));
        if interactive {
            out.push_str("</g>\n");
        }
    }
}

fn below_gate_text_y(lane: usize) -> i32 {
    below_gate_text_y_with_offset(lane, 0)
}

fn below_gate_text_y_with_offset(lane: usize, line_offset: usize) -> i32 {
    lane_y(lane) + GATE_HEIGHT / 2 + 14 + line_offset as i32 * ANNOTATION_LINE_GAP
}

fn above_gate_text_y_for_row(lane: usize, row: usize) -> i32 {
    lane_y(lane) - GATE_HEIGHT / 2 - ABOVE_GATE_TEXT_GAP - row as i32 * ANNOTATION_LINE_GAP
}
