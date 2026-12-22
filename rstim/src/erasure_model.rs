//! Hardware-separated delayed-erasure model contracts.
//!
//! Platform-specific erasure models (such as neutral-atom `LOSS` / `ML` / `MRL`)
//! expose their trace metadata through [`ErasureModel`] without conflating
//! distinct physical semantics.

/// Platform contract distinguishing hardware erasure error models.
pub trait ErasureModel {
    fn platform_id(&self) -> &'static str;
    fn defect_kind(&self) -> &'static str;
    fn defect_label(&self) -> &'static str;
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
}
