//! Hardware-separated delayed-erasure model contracts.
//!
//! Neutral-atom loss (`LOSS` / `ML` / `MRL`) and superconducting dual-rail
//! erasure (`ERASURE1` / `ERASURE2` / non-destructive `CHECK` / `I/2` recovery)
//! have distinct physical semantics and are modeled separately via [`ErasureModel`].

use serde::{Deserialize, Serialize};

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
