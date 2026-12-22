# Platform-Neutral Delayed-Erasure Visualization Design

Date: 2026-12-15
Status: Approved for phased implementation
Scope: Platform-neutral delayed-erasure trace semantics, QP101-ZY overlay contract, SVG visual language, and interactive Shot Lab visibility controls

## Motivation

Erasure and leakage errors behave differently across quantum hardware platforms:

- **Neutral atoms** (`LOSS` / `ML` / `MRL` in `rstim`): physical atom loss leaves an empty trap; subsequent 1Q/2Q gates on the lost atom are skipped cleanly without partner backaction, loss is detected at loss-visible readout (`ML`/`MRL`), and `R`/`MRL` restores a fresh `|0>`.
- **Superconducting dual-rail / dual-cavity SWS** (e.g., Gu et al., Mehta et al.): photon decay leaks a dual-rail qubit to vacuum `|00>` either while idle or asymmetrically after a `CZ` gate; a skipped `CZ` can still impart marginal/backaction noise (`partner_noise`) onto the surviving partner; mid-circuit non-destructive erasure checks (`CHECK`) carry asymmetric false-positive/false-negative (`FP`/`FN`) rates and check dephasing; positive checks trigger delayed recovery (`feedback_delay_ticks`, `reset_failure`) that reprepares the maximally mixed state `I/2` rather than `|0>`, so an `FP` actively destroys a healthy qubit.
- **Stim standard heralded erasures** (`HERALDED_ERASE`, `HERALDED_PAULI_CHANNEL_1`): instantaneous heralded Pauli errors with no latent window and no skipped gates.
- **Trapped ions and future platforms**: metastable-state leakage with platform-specific 2Q decoupling/backaction and repumping rules.

Because hardware error models differ fundamentally, **visualization infrastructure must not hardcode neutral-atom `LOSS` assumptions**, and **hardware-specific execution models must remain cleanly separated from neutral-atom `LOSS`**.

## Layered Architecture

```text
Layer 1: Hardware-Specific Execution / Model Producers
  - Native rstim neutral-atom executor (LOSS / ML / MRL)
  - Native rstim Stim heralded channels (HERALDED_ERASE / HERALDED_PAULI_CHANNEL_1)
  - External hardware simulators exporting QP101-ZY JSON (e.g., dual-rail SWS)
  - Future pluggable rstim ErasureModel trait + hardware profiles
            |
            v  normalized, platform-neutral trace contract
Layer 2: Platform-Neutral Delayed-Erasure Trace & QP101-ZY Overlay
  - SampleTrace extensions: ErasureSpan, GateEffectEvent, HeraldCheckEvent, BacktrackWindow
  - QP101-ZY 1.0 compatible: extensions.delayed_erasure + per-operation annotations with visibility
            |
            v  shared consumers
Layer 3: Universal Renderers & Interactive Shot Lab
  - Built-in SVG renderer (rstim render_svg, accepting .stim and .qp101.json, with private/public visibility)
  - Interactive Shot Lab (rstim shot_viewer / WASM: Private vs Public toggle, causal highlighting, SVG/PDF export)
```

## QP101-ZY 1.0 Extension Contract (`extensions.delayed_erasure`)

All additions remain valid under `rstim/doc/qp101.schema.json` (draft v1.0):

```json
{
  "extensions": {
    "delayed_erasure": {
      "version": "1.0",
      "platform": "dual_rail_sws",
      "model_label": "Dual-Rail SWS (twice check, delay=1)",
      "qubit_labels": { "0": "D0", "1": "A0" },
      "spans": [
        {
          "id": "es0",
          "qubit": 0,
          "defect_kind": "dual_rail_vacuum",
          "phase": "latent",
          "visibility": "private",
          "start_op_path": [4],
          "end_op_path": [9],
          "resolution": "reprepare_mixed",
          "label": "vacuum |00>"
        }
      ],
      "backtrack_windows": [
        {
          "id": "bw0",
          "qubit": 0,
          "window_start_op_path": [0],
          "herald_op_path": [8],
          "label": "uncertainty window",
          "causal_span_id": "es0"
        }
      ]
    }
  }
}
```

### Per-Operation Annotations

- **Gate effects** (`tags` contains `"gate-effect"`):
  - `context.effect`: `"skipped"` | `"partner_noise"` | `"backaction"`
  - `context.visibility`: `"private"`
  - `context.span_id`: causal link to an `ErasureSpan.id`
  - `context.caused_by_qubits`: list of erased qubit indices causing the effect
- **Erasure heralds / checks** (`tags` contains `"erasure-herald"`):
  - `context.classification`: `"true_positive"` | `"true_negative"` | `"false_positive"` | `"false_negative"`
  - `context.public_flag`: boolean (what a real decoder observes)
  - `context.private_erased`: boolean (ground truth at the check site)
  - `context.public_label`: label rendered in `public` visibility mode (hides TP vs FP distinction and hides FN completely)
  - `context.span_id`: optional causal span link
- **Visibility rule**:
  - `private` (ground-truth view): displays true erasure onset, latent/pending spans, skipped gates (`×` dashed styling), partner-noise callouts, TP/FP/FN classifications, and recovery state (`I/2` or `|0>`).
  - `public` (decoder view): hides private onset markers, private spans, skipped-gate markers, partner-noise markers, and FN alerts; shows only public check/readout flags (`FLAG` / `L=1` / `INVALID`), flipped detectors/observables, and public `backtrack_windows` showing the unknown erasure onset interval.
