use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use rand::{SeedableRng, rngs::StdRng};
use rmatching::Matching;
use rstim::{error_analyzer::ErrorAnalyzer, parser::parse_lines, sampler::sample_batch};

const DEFAULT_CIRCUIT: &str = "\
R 0 1 2 3 4
X_ERROR(0.02) 0 2 4
CX 0 1 2 3
CX 2 1 4 3
X_ERROR(0.02) 1 3
MR 1 3
DETECTOR(1, 0) rec[-2]
DETECTOR(3, 0) rec[-1]
REPEAT 2 {
    X_ERROR(0.02) 0 2 4
    CX 0 1 2 3
    CX 2 1 4 3
    X_ERROR(0.02) 1 3
    MR 1 3
    DETECTOR(1, 1) rec[-2] rec[-4]
    DETECTOR(3, 1) rec[-1] rec[-3]
}
X_ERROR(0.02) 0 2 4
M 0 2 4
DETECTOR(1, 2) rec[-3] rec[-2] rec[-5]
DETECTOR(3, 2) rec[-2] rec[-1] rec[-4]
OBSERVABLE_INCLUDE(0) rec[-1]
";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    circuit_path: Option<PathBuf>,
    shots: usize,
    threads: usize,
    seed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PipelineSummary {
    shots: usize,
    threads: usize,
    seed: u64,
    num_detectors: usize,
    num_observables: usize,
    logical_errors: usize,
}

fn parse_args<I>(mut args: I) -> Result<Config, String>
where
    I: Iterator<Item = String>,
{
    let mut config = Config {
        circuit_path: None,
        shots: 20_000,
        threads: 4,
        seed: 7,
    };
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--circuit" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing path after --circuit".to_string())?;
                config.circuit_path = Some(PathBuf::from(value));
            }
            "--shots" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing integer after --shots".to_string())?;
                config.shots = value
                    .parse::<usize>()
                    .map_err(|e| format!("invalid --shots value {value:?}: {e}"))?;
            }
            "--threads" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing integer after --threads".to_string())?;
                config.threads = value
                    .parse::<usize>()
                    .map_err(|e| format!("invalid --threads value {value:?}: {e}"))?;
            }
            "--seed" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing integer after --seed".to_string())?;
                config.seed = value
                    .parse::<u64>()
                    .map_err(|e| format!("invalid --seed value {value:?}: {e}"))?;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    if config.shots == 0 {
        return Err("--shots must be greater than 0".to_string());
    }
    if config.threads == 0 {
        return Err("--threads must be greater than 0".to_string());
    }
    Ok(config)
}

fn run_pipeline(
    circuit_text: &str,
    shots: usize,
    threads: usize,
    seed: u64,
) -> Result<PipelineSummary, String> {
    let circuit = parse_lines(circuit_text).map_err(|e| format!("circuit parse error: {e}"))?;
    let dem = ErrorAnalyzer::circuit_to_dem_decomposed(&circuit)
        .map_err(|e| format!("DEM analysis error: {e}"))?;
    let num_detectors = dem.num_detectors();
    let num_observables = dem.num_observables();
    let dem_text = dem.to_string();
    // Validate the graphlike DEM once before spawning worker threads.
    Matching::from_dem(&dem_text).map_err(|e| format!("rmatching DEM error: {e}"))?;

    let worker_count = threads.min(shots);
    let base_shots = shots / worker_count;
    let remainder = shots % worker_count;

    let worker_results: Vec<Result<usize, String>> = thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for worker_idx in 0..worker_count {
            let worker_shots = base_shots + usize::from(worker_idx < remainder);
            let worker_seed =
                seed.wrapping_add((worker_idx as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let circuit_ref = &circuit;
            let dem_ref = &dem_text;
            handles.push(scope.spawn(move || {
                let mut rng = StdRng::seed_from_u64(worker_seed);
                let mut matching = Matching::from_dem(dem_ref)
                    .map_err(|e| format!("worker {worker_idx} DEM error: {e}"))?;
                let samples = sample_batch(circuit_ref, worker_shots, &mut rng)
                    .map_err(|e| format!("worker {worker_idx} sampling error: {e}"))?;
                let mut errors = 0usize;
                let mut syndrome = vec![0u8; num_detectors];
                for shot in 0..worker_shots {
                    for (det, slot) in syndrome.iter_mut().enumerate() {
                        *slot = u8::from(samples.detections.get(det, shot));
                    }
                    let prediction = matching.decode(&syndrome);
                    let mismatch = (0..num_observables).any(|obs| {
                        let actual = u8::from(samples.observable_flips.get(obs, shot));
                        prediction.get(obs).copied().unwrap_or(0) != actual
                    });
                    if mismatch {
                        errors += 1;
                    }
                }
                Ok(errors)
            }));
        }
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .map_err(|_| "worker thread panicked unexpectedly".to_string())?
            })
            .collect()
    });

    let mut logical_errors = 0usize;
    for result in worker_results {
        logical_errors += result?;
    }

    Ok(PipelineSummary {
        shots,
        threads: worker_count,
        seed,
        num_detectors,
        num_observables,
        logical_errors,
    })
}

fn run() -> Result<(), String> {
    let config = parse_args(env::args().skip(1))?;
    let circuit_text = match &config.circuit_path {
        Some(path) => fs::read_to_string(path)
            .map_err(|e| format!("failed to read circuit {}: {e}", path.display()))?,
        None => DEFAULT_CIRCUIT.to_string(),
    };

    let started = Instant::now();
    let summary = run_pipeline(&circuit_text, config.shots, config.threads, config.seed)?;
    let elapsed_s = started.elapsed().as_secs_f64();
    let logical_error_rate = summary.logical_errors as f64 / summary.shots as f64;
    let shots_per_sec = if elapsed_s > 0.0 {
        summary.shots as f64 / elapsed_s
    } else {
        0.0
    };

    println!(
        "shots={} threads={} seed={} detectors={} observables={} logical_errors={} logical_error_rate={:.6} elapsed_ms={:.2} throughput_shots_per_sec={:.0}",
        summary.shots,
        summary.threads,
        summary.seed,
        summary.num_detectors,
        summary.num_observables,
        summary.logical_errors,
        logical_error_rate,
        elapsed_s * 1000.0,
        shots_per_sec,
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_pipeline_is_deterministic_for_fixed_seed() {
        let first =
            run_pipeline(DEFAULT_CIRCUIT, 2_000, 4, 42).expect("default circuit should run");
        let second =
            run_pipeline(DEFAULT_CIRCUIT, 2_000, 4, 42).expect("repeated run should succeed");
        assert_eq!(first, second);
        assert_eq!(first.shots, 2_000);
        assert_eq!(first.num_detectors, 8);
        assert_eq!(first.num_observables, 1);
    }

    #[test]
    fn parallel_pipeline_rejects_unsupported_gate_without_panicking() {
        let err = run_pipeline("NOT_A_REAL_GATE 0\nM 0\n", 16, 2, 7)
            .expect_err("unsupported gate must return Err");
        assert!(
            err.contains("unsupported instruction NOT_A_REAL_GATE"),
            "unexpected error message: {err}"
        );
    }

    #[test]
    fn parallel_pipeline_rejects_invalid_syntax_without_panicking() {
        let err = run_pipeline("REPEAT two {\n  M 0\n}\n", 16, 2, 7)
            .expect_err("invalid syntax must return Err");
        assert!(
            err.contains("circuit parse error"),
            "unexpected error message: {err}"
        );
    }
}
