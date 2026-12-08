//! Shared preparation for the pinned full-T RP2 d5 benchmark.
use super::cultivation_flow::{self, DetectorClosure};

use num_rational::BigRational;
use num_traits::One;
use rmagna::circuit::{ParseOptions, parse_circuit};
use rmagna::costs::{ExecutionLimits, ExecutionMeter};
use rmagna::instrument::{InsertionPreparation, QueryPreparation};
use rmagna::noise::{OriginalNoiseCategory, OriginalNoiseOptions, original_noise_categories};
use rmagna::phase::{NativePhaseOptions, NativeTransportMode};
use rmagna::runtime::HistorySampler;
use rmagna::task::{EvaluationOptions, TaskEvaluator, TaskOptions, parse_task};
use rmagna::unitary::{CompilerStrategy, InsertionPreparationOptions};
use sha2::{Digest, Sha256};
use std::{error::Error, path::Path};

pub(crate) struct PreparedRp2 {
    pub(crate) evaluator: TaskEvaluator,
    pub(crate) categories: Vec<OriginalNoiseCategory>,
    pub(crate) closure: DetectorClosure,
}

fn check_input(path: &Path, bytes: &[u8], sha256: &str) -> Result<(), Box<dyn Error>> {
    if format!("{:x}", Sha256::digest(bytes)) != sha256 {
        return Err(format!(
            "expected the pinned public Magna RP2 d5-T input at {}",
            path.display()
        )
        .into());
    }
    Ok(())
}

pub(crate) fn prepare(input: &Path) -> Result<PreparedRp2, Box<dyn Error>> {
    let physical_path = input.join("physical.magna");
    let task_path = input.join("task.json");
    let target_path = input.join("target.magna");
    let physical_text = std::fs::read_to_string(&physical_path)?;
    let task_text = std::fs::read_to_string(&task_path)?;
    check_input(
        &physical_path,
        physical_text.as_bytes(),
        "b96a03334391c439e3497702e8037cf410cd1f4e83f1df87bc538a17ca04253c",
    )?;
    check_input(
        &task_path,
        task_text.as_bytes(),
        "23b9d9a1b9ea570a183abe07e3b588ae11bf42fec24847ef113983e2cbfb2f08",
    )?;
    check_input(
        &target_path,
        &std::fs::read(&target_path)?,
        "7a22a487ecd642413901c4d8bcd61d32288f54e1b80671a3220659e2f87a67b3",
    )?;
    let parse = ParseOptions {
        source: Some(physical_path.display().to_string()),
        ..Default::default()
    };
    let physical = parse_circuit(&physical_text, &parse)?;
    let spec = parse_task(&task_text, input, &TaskOptions::default())?;
    let modules = spec.load_modules(&physical, &parse)?;
    let categories = original_noise_categories(&physical, &OriginalNoiseOptions::default())?;
    let closure = cultivation_flow::prepare(&physical, &categories)?;
    if categories.len() != 2405
        || closure.retained.len() != 102
        || closure.offset.ones().next().is_some()
    {
        return Err("the pinned noise categories or signed detector constraints changed".into());
    }

    let p = BigRational::new(1.into(), 1000.into());
    for category in &categories {
        let count = category.channels.len();
        if count == 0 || 15 % count != 0 {
            return Err("unexpected alternative count at a pinned noise category".into());
        }
        let channel_probability = &p / BigRational::from_integer(count.into());
        if category.guard.is_some()
            || category.identity_probability.value() != &(BigRational::one() - &p)
            || category
                .channels
                .iter()
                .any(|c| c.probability.value() != &channel_probability)
        {
            return Err(
                "expected independent equal-probability alternatives at each category".into(),
            );
        }
    }

    let mut native = NativePhaseOptions::default();
    native.selection.max_quotient_rank = 0;
    native.selection.max_signature_work = 1 << 34;
    native.selection.preparation.max_terms = 1;
    native.transport.mode = NativeTransportMode::Prepared;
    let mut options = EvaluationOptions::default();
    options.runtime.history_sampler = HistorySampler::AffineSupport;
    options.runtime.sampling.max_terms = 1;
    options.runtime.compile.compiler_strategy = CompilerStrategy::SharedCommutingLayer;
    options.runtime.compile.max_path_bits = 65536;
    options.runtime.compile.insertion_preparation =
        InsertionPreparation::Prepared(InsertionPreparationOptions {
            max_table_bytes: 128 << 20,
            ..Default::default()
        });
    options.runtime.compile.probability_preparation = QueryPreparation::Native(native);
    options.runtime.compile.density_preparation = QueryPreparation::Native(native);
    options.runtime.compile.moment_preparation = QueryPreparation::Native(native);
    let meter = ExecutionMeter::new(ExecutionLimits::default());
    let evaluator =
        TaskEvaluator::new_linear_prescribed_with_costs(&physical, &modules, options, &meter)?;
    let prepared = evaluator.prepare_sampling_queries(Default::default(), &meter);
    prepared.result.clone()?;
    if !prepared.all_families_retained() {
        return Err("exact query preparation did not retain all families".into());
    }
    Ok(PreparedRp2 {
        evaluator,
        categories,
        closure,
    })
}
