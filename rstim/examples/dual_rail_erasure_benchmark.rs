//! Benchmark steady-state sampling overhead and conditioned vs. unconditioned decoding
//! for persistent dual-rail cavity erasures with delayed heralds.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use rand::{SeedableRng, rngs::StdRng};
use rstim::codegen::surface_code::rotated_memory_z_si1000;
use rstim::dual_rail_cavity::{
    CompiledDualRailCavity, DualRailParameters, DualRailShot, ErasureCheck,
};
use rstim::ir::StimInstr;
use rstim::transforms::flattened;

struct Config {
    out_path: PathBuf,
    train_shots: usize,
    eval_shots: usize,
    sample_shots: usize,
    repeats: usize,
    seed: u64,
}

fn parse_args() -> Result<Config, String> {
    let args: Vec<String> = env::args().collect();
    let mut out_path: Option<PathBuf> = None;
    let mut train_shots: usize = 4_096;
    let mut eval_shots: usize = 2_048;
    let mut sample_shots: usize = 1_024;
    let mut repeats: usize = 3;
    let mut seed: u64 = 20260920;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                out_path = Some(PathBuf::from(
                    args.get(i).ok_or("--out requires a path")?.as_str(),
                ));
            }
            "--train-shots" => {
                i += 1;
                train_shots = args
                    .get(i)
                    .ok_or("--train-shots requires an integer")?
                    .parse()
                    .map_err(|_| "invalid --train-shots")?;
            }
            "--eval-shots" => {
                i += 1;
                eval_shots = args
                    .get(i)
                    .ok_or("--eval-shots requires an integer")?
                    .parse()
                    .map_err(|_| "invalid --eval-shots")?;
            }
            "--sample-shots" => {
                i += 1;
                sample_shots = args
                    .get(i)
                    .ok_or("--sample-shots requires an integer")?
                    .parse()
                    .map_err(|_| "invalid --sample-shots")?;
            }
            "--repeats" => {
                i += 1;
                repeats = args
                    .get(i)
                    .ok_or("--repeats requires an integer")?
                    .parse()
                    .map_err(|_| "invalid --repeats")?;
            }
            "--seed" => {
                i += 1;
                seed = args
                    .get(i)
                    .ok_or("--seed requires an integer")?
                    .parse()
                    .map_err(|_| "invalid --seed")?;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }

    let out_path = out_path.ok_or("missing required --out <path>")?;
    if train_shots == 0 || eval_shots == 0 || sample_shots == 0 || repeats == 0 {
        return Err("shot counts and repeats must be positive".to_string());
    }
    Ok(Config {
        out_path,
        train_shots,
        eval_shots,
        sample_shots,
        repeats,
        seed,
    })
}

fn build_d3_r3_dual_rail_schedule() -> (Vec<StimInstr>, Vec<ErasureCheck>) {
    let mut circuit = flattened(&rotated_memory_z_si1000(3, 3, 0.0).unwrap());
    let ancillas: Vec<u32> = circuit
        .iter()
        .find(|instr| instr.name() == Some("M"))
        .unwrap()
        .targets()
        .unwrap()
        .iter()
        .map(|target| target.qubit_index().unwrap())
        .collect();
    let mut checks = Vec::new();
    for (index, instr) in circuit.iter_mut().enumerate() {
        let StimInstr::Op { name, targets, .. } = instr else {
            unreachable!("flattened circuit");
        };
        if name == "CZ" {
            for pair in targets.chunks_exact_mut(2) {
                if ancillas.contains(&pair[1].qubit_index().unwrap()) {
                    pair.swap(0, 1);
                }
            }
        }
        if name == "M" {
            let is_round_readout = targets.len() == ancillas.len();
            for q in 0..17 {
                checks.push(ErasureCheck {
                    before_instruction: index,
                    qubit: q,
                    replenish_on_flag: is_round_readout && !ancillas.contains(&q),
                });
            }
        }
    }
    (circuit, checks)
}

fn sample_shots(device: &CompiledDualRailCavity, count: usize, seed: u64) -> Vec<DualRailShot> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..count)
        .map(|_| device.sample(&mut rng).unwrap())
        .collect()
}

fn time_sampling(
    device: &CompiledDualRailCavity,
    shots: usize,
    repeats: usize,
    seed: u64,
) -> Vec<f64> {
    // 1 warmup + repeats timed runs
    let mut seconds = Vec::with_capacity(repeats);
    for rep in 0..=repeats {
        let mut rng = StdRng::seed_from_u64(seed + rep as u64);
        let started = Instant::now();
        for _ in 0..shots {
            let _ = std::hint::black_box(device.sample(&mut rng).unwrap());
        }
        let elapsed = started.elapsed().as_secs_f64();
        if rep > 0 {
            seconds.push(elapsed);
        }
    }
    seconds
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        0.5 * (sorted[mid - 1] + sorted[mid])
    }
}

fn main() -> Result<(), String> {
    let cfg = parse_args()?;
    let (circuit, checks) = build_d3_r3_dual_rail_schedule();

    let paper = DualRailParameters::published_cz_profile();
    let mut pauli_only = paper;
    pauli_only.cz_first.erasure = 0.0;
    pauli_only.cz_second.erasure = 0.0;
    let mut erasure_stress = paper;
    erasure_stress.cz_first.erasure *= 5.0;
    erasure_stress.cz_second.erasure *= 5.0;

    let pauli_device = CompiledDualRailCavity::compile(&circuit, &checks, pauli_only)?;
    let pauli_sample_secs = time_sampling(&pauli_device, cfg.sample_shots, cfg.repeats, cfg.seed);
    let pauli_median = median(&pauli_sample_secs);

    let mut profiles = Vec::new();
    for (idx, (name, params)) in [("paper", paper), ("erasure-stress", erasure_stress)]
        .into_iter()
        .enumerate()
    {
        let device = CompiledDualRailCavity::compile(&circuit, &checks, params)?;
        let sample_secs = time_sampling(
            &device,
            cfg.sample_shots,
            cfg.repeats,
            cfg.seed + 100 * (idx as u64 + 1),
        );
        let sample_median = median(&sample_secs);

        let training = sample_shots(&device, cfg.train_shots, cfg.seed + 1_000 + idx as u64);
        let evaluation = sample_shots(&device, cfg.eval_shots, cfg.seed + 2_000 + idx as u64);

        let fit_started = Instant::now();
        let decoder = device.fit_decoder(&training)?;
        let fit_seconds = fit_started.elapsed().as_secs_f64();

        let mut cond_secs = Vec::with_capacity(cfg.repeats);
        let mut blind_secs = Vec::with_capacity(cfg.repeats);
        let mut cond_preds = Vec::new();
        let mut blind_preds = Vec::new();
        for rep in 0..cfg.repeats {
            let t0 = Instant::now();
            let mut cp = Vec::with_capacity(evaluation.len());
            for shot in &evaluation {
                cp.push(decoder.predict(&shot.detectors, Some(&shot.heralds))?);
            }
            cond_secs.push(t0.elapsed().as_secs_f64());

            let t1 = Instant::now();
            let mut bp = Vec::with_capacity(evaluation.len());
            for shot in &evaluation {
                bp.push(decoder.predict(&shot.detectors, None)?);
            }
            blind_secs.push(t1.elapsed().as_secs_f64());

            if rep == 0 {
                cond_preds = cp;
                blind_preds = bp;
            }
        }

        let mut flagged_shots = 0usize;
        let mut cond_errors = 0usize;
        let mut blind_errors = 0usize;
        let mut cond_only_correct = 0usize;
        let mut blind_only_correct = 0usize;
        let mut disagreements = 0usize;

        for ((shot, cp), bp) in evaluation.iter().zip(&cond_preds).zip(&blind_preds) {
            if shot.heralds.iter().any(|&flag| flag) {
                flagged_shots += 1;
            }
            let c_wrong = *cp != shot.observables;
            let b_wrong = *bp != shot.observables;
            if c_wrong {
                cond_errors += 1;
            }
            if b_wrong {
                blind_errors += 1;
            }
            if !c_wrong && b_wrong {
                cond_only_correct += 1;
            }
            if c_wrong && !b_wrong {
                blind_only_correct += 1;
            }
            if cp != bp {
                disagreements += 1;
            }
        }

        let cond_decode_median = median(&cond_secs);
        let blind_decode_median = median(&blind_secs);

        profiles.push(serde_json::json!({
            "profile": name,
            "cz_first_erasure": params.cz_first.erasure,
            "cz_second_erasure": params.cz_second.erasure,
            "sampling": {
                "shots": cfg.sample_shots,
                "repeats": cfg.repeats,
                "seconds": sample_secs,
                "median_seconds": sample_median,
                "shots_per_second": (cfg.sample_shots as f64) / sample_median,
                "us_per_shot": (sample_median * 1e6) / (cfg.sample_shots as f64),
                "overhead_vs_pauli_only": sample_median / pauli_median,
            },
            "decoding": {
                "train_shots": cfg.train_shots,
                "eval_shots": cfg.eval_shots,
                "flagged_shots": flagged_shots,
                "fit_seconds": fit_seconds,
                "disagreements": disagreements,
                "conditioned_only_correct": cond_only_correct,
                "blind_only_correct": blind_only_correct,
                "conditioned": {
                    "errors": cond_errors,
                    "shots": cfg.eval_shots,
                    "logical_error_rate": (cond_errors as f64) / (cfg.eval_shots as f64),
                    "decode_seconds": cond_secs,
                    "median_decode_seconds": cond_decode_median,
                    "shots_per_second": (cfg.eval_shots as f64) / cond_decode_median,
                },
                "unconditioned": {
                    "errors": blind_errors,
                    "shots": cfg.eval_shots,
                    "logical_error_rate": (blind_errors as f64) / (cfg.eval_shots as f64),
                    "decode_seconds": blind_secs,
                    "median_decode_seconds": blind_decode_median,
                    "shots_per_second": (cfg.eval_shots as f64) / blind_decode_median,
                },
            },
        }));
    }

    let payload = serde_json::json!({
        "schema_version": 1,
        "workload": "dual_rail_cavity:rotated_memory_z_si1000_d3_r3",
        "distance": 3,
        "rounds": 3,
        "num_checks": checks.len(),
        "seed": cfg.seed,
        "pauli_only_sampling": {
            "shots": cfg.sample_shots,
            "repeats": cfg.repeats,
            "seconds": pauli_sample_secs,
            "median_seconds": pauli_median,
            "shots_per_second": (cfg.sample_shots as f64) / pauli_median,
            "us_per_shot": (pauli_median * 1e6) / (cfg.sample_shots as f64),
        },
        "profiles": profiles,
    });

    if let Some(parent) = cfg.out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    fs::write(
        &cfg.out_path,
        serde_json::to_vec_pretty(&payload).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
