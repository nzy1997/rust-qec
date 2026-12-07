use std::collections::{BTreeMap, HashMap};

use crate::herald_conditioned_decode::most_likely;

use super::DualRailShot;

type LogicalCounts = BTreeMap<Vec<usize>, usize>;

#[derive(Default)]
struct SyndromeCounts {
    marginal: LogicalCounts,
    conditioned: HashMap<Vec<bool>, LogicalCounts>,
}

/// Empirical joint-logical decoder for a fixed dual-rail schedule and noise profile.
///
/// The conditioned and blind predictions use the same labeled training shots.
/// With a previously unseen herald pattern at the supplied syndrome, the decoder
/// backs off to that syndrome's marginal. An unseen syndrome uses the overall prior.
pub struct DualRailDecoder {
    num_detectors: usize,
    num_heralds: usize,
    num_observables: usize,
    syndromes: HashMap<Vec<bool>, SyndromeCounts>,
    prior: LogicalCounts,
}

impl DualRailDecoder {
    pub(super) fn fit(
        num_detectors: usize,
        num_heralds: usize,
        num_observables: usize,
        training: &[DualRailShot],
    ) -> Result<Self, String> {
        if training.is_empty() {
            return Err("dual-rail decoder requires labeled training shots".to_string());
        }
        let mut decoder = Self {
            num_detectors,
            num_heralds,
            num_observables,
            syndromes: HashMap::new(),
            prior: BTreeMap::new(),
        };
        for shot in training {
            decoder.check_inputs(&shot.detectors, Some(&shot.heralds))?;
            if shot.observables.len() != decoder.num_observables {
                return Err(format!(
                    "expected {} training observable bits, got {}",
                    decoder.num_observables,
                    shot.observables.len()
                ));
            }
            let logical: Vec<_> = shot
                .observables
                .iter()
                .enumerate()
                .filter_map(|(index, &bit)| bit.then_some(index))
                .collect();
            let counts = decoder.syndromes.entry(shot.detectors.clone()).or_default();
            *counts.marginal.entry(logical.clone()).or_default() += 1;
            let by_herald = counts.conditioned.entry(shot.heralds.clone()).or_default();
            *by_herald.entry(logical.clone()).or_default() += 1;
            *decoder.prior.entry(logical).or_default() += 1;
        }
        Ok(decoder)
    }

    /// Predict a joint logical flip vector from the reference-relative syndrome.
    /// Providing the raw observed checks conditions the prediction on their values.
    /// `None` marginalizes over all check patterns in the fit.
    pub fn predict(
        &self,
        detectors: &[bool],
        heralds: Option<&[bool]>,
    ) -> Result<Vec<bool>, String> {
        self.check_inputs(detectors, heralds)?;
        let counts = self.syndromes.get(detectors).map_or(&self.prior, |counts| {
            heralds
                .and_then(|bits| counts.conditioned.get(bits))
                .unwrap_or(&counts.marginal)
        });
        let best = most_likely(counts.iter().map(|(logical, &count)| (logical, count)))
            .expect("fitted distributions have positive counts");
        let mut prediction = vec![false; self.num_observables];
        for &index in best {
            prediction[index] = true;
        }
        Ok(prediction)
    }

    fn check_inputs(&self, detectors: &[bool], heralds: Option<&[bool]>) -> Result<(), String> {
        if detectors.len() != self.num_detectors {
            return Err(format!(
                "expected {} detector bits, got {}",
                self.num_detectors,
                detectors.len()
            ));
        }
        if let Some(bits) = heralds
            && bits.len() != self.num_heralds
        {
            return Err(format!(
                "expected {} herald bits, got {}",
                self.num_heralds,
                bits.len()
            ));
        }
        Ok(())
    }
}
