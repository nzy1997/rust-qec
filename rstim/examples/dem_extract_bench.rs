use std::env;
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use rstim::error_analyzer::ErrorAnalyzer;
use rstim::parser::parse_lines;
use serde_json::json;

struct Config {
    input: PathBuf,
    decompose: bool,
    warmup: usize,
    measure: usize,
    dump_dem: Option<PathBuf>,
}

fn parse_args() -> Result<Config, String> {
    let mut args = env::args().skip(1);
    let mut input: Option<PathBuf> = None;
    let mut decompose = false;
    let mut warmup: usize = 1;
    let mut measure: usize = 5;
    let mut dump_dem: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --input".to_string())?;
                input = Some(PathBuf::from(value));
            }
            "--decompose" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --decompose".to_string())?;
                decompose = match value.as_str() {
                    "true" | "1" => true,
                    "false" | "0" => false,
                    _ => return Err(format!("invalid boolean for --decompose: {value}")),
                };
            }
            "--warmup" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --warmup".to_string())?;
                warmup = value
                    .parse::<usize>()
                    .map_err(|err| format!("invalid --warmup {value}: {err}"))?;
            }
            "--measure" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --measure".to_string())?;
                measure = value
                    .parse::<usize>()
                    .map_err(|err| format!("invalid --measure {value}: {err}"))?;
            }
            "--dump-dem" => {
                let value = args
                    .next()
                    .ok_or_else(|| "missing value for --dump-dem".to_string())?;
                dump_dem = Some(PathBuf::from(value));
            }
            "--version" => {
                println!("rstim {}", rstim::version());
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let input = input.ok_or_else(|| "missing required --input <path>".to_string())?;
    if measure == 0 {
        return Err("--measure must be at least 1".to_string());
    }

    Ok(Config {
        input,
        decompose,
        warmup,
        measure,
        dump_dem,
    })
}

fn peak_rss_bytes() -> u64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    let rc = unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) };
    if rc != 0 {
        return 0;
    }
    let usage = unsafe { usage.assume_init() };
    let raw = usage.ru_maxrss.max(0) as u64;
    if cfg!(target_os = "macos") {
        raw
    } else {
        raw.saturating_mul(1024)
    }
}

fn median_u64(values: &[u64]) -> u64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[mid]
    } else {
        sorted[mid - 1].midpoint(sorted[mid])
    }
}

fn run(config: Config) -> Result<(), String> {
    let text = fs::read_to_string(&config.input)
        .map_err(|err| format!("failed to read {}: {err}", config.input.display()))?;

    let parse_start = Instant::now();
    let instrs = parse_lines(&text)?;
    let parse_elapsed_ns = parse_start.elapsed().as_nanos() as u64;

    for _ in 0..config.warmup {
        let dem = if config.decompose {
            ErrorAnalyzer::circuit_to_dem_decomposed(&instrs)?
        } else {
            ErrorAnalyzer::circuit_to_dem(&instrs)?
        };
        black_box(dem);
    }

    let mut samples_ns = Vec::with_capacity(config.measure);
    let mut last_dem = None;
    for _ in 0..config.measure {
        let start = Instant::now();
        let dem = if config.decompose {
            ErrorAnalyzer::circuit_to_dem_decomposed(&instrs)?
        } else {
            ErrorAnalyzer::circuit_to_dem(&instrs)?
        };
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        samples_ns.push(elapsed_ns);
        last_dem = Some(dem);
    }

    let rss_bytes = peak_rss_bytes();
    let dem = last_dem.expect("measure >= 1 guarantees a DEM");
    let num_detectors = dem.effective_num_detectors();
    let num_observables = dem.num_observables();

    if let Some(dump_path) = &config.dump_dem {
        fs::write(dump_path, format!("{dem}"))
            .map_err(|err| format!("failed to write {}: {err}", dump_path.display()))?;
    }

    let payload = json!({
        "engine": "rstim",
        "version": format!("rstim {}", rstim::version()),
        "decompose_errors": config.decompose,
        "warmup_rounds": config.warmup,
        "measure_rounds": config.measure,
        "parse_elapsed_ns": parse_elapsed_ns,
        "extract_elapsed_ns": samples_ns,
        "median_extract_ns": median_u64(&samples_ns),
        "peak_rss_bytes": rss_bytes,
        "num_detectors": num_detectors,
        "num_observables": num_observables,
    });
    println!("{payload}");
    Ok(())
}

fn main() -> ExitCode {
    let config = match parse_args() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };
    match run(config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
