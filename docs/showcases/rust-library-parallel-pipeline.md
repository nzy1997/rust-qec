# Pure-Rust Library Integration and Multi-Threaded Sampling/Decoding

This showcase demonstrates how an external Cargo project can depend directly on
`rstim` (with `default-features = false`) and `rmatching` to parse a `.stim`
circuit, extract a decomposed detector error model, and run multi-threaded
sampling and MWPM decoding with deterministic per-thread seeding and zero
Python runtime dependencies.

## What This Shows

Systems engineers and performance-critical QEC applications often want to embed
simulation and decoding inside a standalone Rust binary without pulling in a
Python runtime, CLI parsers, or native ILP solvers.

The independent workspace in [`examples/rust-consumer/`](examples/rust-consumer/)
shows:

1. **Minimal Cargo dependency setup**: `rstim = { version = "0.4.1", default-features = false }`,
   `rmatching = "0.4.1"`, and `rand = "0.8"` (no `clap`, no solver crates, no
   Python).
2. **Packaged-crate smoke check** (`src/main.rs`): validates Bell-state
   measurement parity and 128 seeded detector/observable predictions.
3. **Multi-threaded sampling + MWPM decoding** (`src/bin/parallel_pipeline.rs`):
   parses a `.stim` circuit (built-in distance-3, 3-round repetition-code
   memory circuit or `--circuit <path>`), extracts a decomposed DEM via
   `ErrorAnalyzer::circuit_to_dem_decomposed`, validates the matching graph
   once, and fans out sampling and `rmatching::Matching::decode` across
   `std::thread::scope` worker threads with deterministic per-worker seeds.
4. **Structured error handling**: invalid syntax tokens or unsupported gates
   return `Err(...)` and exit non-zero cleanly without panicking.

### Minimal `Cargo.toml`

```toml
[workspace]

[package]
name = "rustqec-consumer-example"
version = "0.1.0"
edition = "2024"
publish = false
default-run = "rustqec-consumer-example"

[dependencies]
rand = "0.8"
rmatching = "0.4.1"
rstim = { version = "0.4.1", default-features = false }
```

To test against an unpublished local checkout of this repository instead of
crates.io, add a temporary `[patch.crates-io]` section pointing to `../../rstim`
and `../../rmatching` (documented in
[`examples/rust-consumer/README.md`](examples/rust-consumer/README.md)).

### Core Parallel Pipeline Pattern

```rust
let circuit = parse_lines(circuit_text).map_err(|e| format!("circuit parse error: {e}"))?;
let dem = ErrorAnalyzer::circuit_to_dem_decomposed(&circuit)
    .map_err(|e| format!("DEM analysis error: {e}"))?;
let dem_text = dem.to_string();
Matching::from_dem(&dem_text).map_err(|e| format!("rmatching DEM error: {e}"))?;

let worker_results: Vec<Result<usize, String>> = std::thread::scope(|scope| {
    let mut handles = Vec::with_capacity(worker_count);
    for worker_idx in 0..worker_count {
        let worker_shots = base_shots + usize::from(worker_idx < remainder);
        let worker_seed =
            seed.wrapping_add((worker_idx as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let (circuit_ref, dem_ref) = (&circuit, &dem_text);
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
                    prediction.get(obs).copied().unwrap_or(0)
                        != u8::from(samples.observable_flips.get(obs, shot))
                });
                if mismatch {
                    errors += 1;
                }
            }
            Ok(errors)
        }));
    }
    handles.into_iter().map(|h| h.join().map_err(|_| "worker panicked".to_string())?).collect()
});
```

## Run It

Run these commands from the repository root. Zero Python invocations are
required for building or executing the consumer binaries.

Run the default packaged-crate consumer check:

```sh
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release
```

Run the multi-threaded sampling and MWPM decoding pipeline twice with the same
seed and thread count to verify deterministic shot and error counts:

```sh
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release --bin parallel_pipeline -- \
  --shots 20000 --threads 4 --seed 7

cargo run --manifest-path examples/rust-consumer/Cargo.toml --release --bin parallel_pipeline -- \
  --shots 20000 --threads 4 --seed 7
```

Negative controls: pass a circuit containing an unsupported gate or an invalid
syntax token to `parallel_pipeline`. Both commands must return a structured
`Err` and exit non-zero without panicking:

```sh
workdir="${TMPDIR:-/tmp}/rust-library-parallel-pipeline"
rm -rf "$workdir"
mkdir -p "$workdir"

printf 'UNSUPPORTED_GATE 0\nM 0\n' > "$workdir/bad-gate.stim"
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release --bin parallel_pipeline -- \
  --circuit "$workdir/bad-gate.stim"
```

```sh
printf 'REPEAT two {\n  M 0\n}\n' > "$workdir/bad-syntax.stim"
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release --bin parallel_pipeline -- \
  --circuit "$workdir/bad-syntax.stim"
```

## Expected Result

The default consumer binary exits 0 and prints:

```text
validated Bell parity and 128/128 observable predictions
```

Both runs of `parallel_pipeline --shots 20000 --threads 4 --seed 7` exit 0 and
print identical shot, detector, observable, and logical-error counts (wall-clock
`elapsed_ms` and `throughput_shots_per_sec` vary by machine):

```text
shots=20000 threads=4 seed=7 detectors=8 observables=1 logical_errors=227 logical_error_rate=0.011350 elapsed_ms=2.98 throughput_shots_per_sec=6709626
```

The unsupported-gate negative control exits non-zero (exit status 1) with no
panic backtrace:

```text
Error: DEM analysis error: error_analyzer: unsupported instruction UNSUPPORTED_GATE
```

The invalid-syntax negative control exits non-zero (exit status 1) with no
panic backtrace:

```text
Error: circuit parse error: line 1: bad repeat count
```

## Code

Independent consumer workspace and binaries:

- [`examples/rust-consumer/Cargo.toml`](examples/rust-consumer/Cargo.toml)
- [`examples/rust-consumer/src/main.rs`](examples/rust-consumer/src/main.rs)
- [`examples/rust-consumer/src/bin/parallel_pipeline.rs`](examples/rust-consumer/src/bin/parallel_pipeline.rs)
- [`examples/rust-consumer/README.md`](examples/rust-consumer/README.md)

Crate boundaries and packaging guides:

- [`docs/crates-io.md`](docs/crates-io.md)
- [`tools/check_crate_consumer.py`](tools/check_crate_consumer.py)

## Verification

Validate this showcase page's structure and repo-relative links:

```sh
python3 tools/check_showcase_docs.py docs/showcases/rust-library-parallel-pipeline.md
```

Run formatting, unit tests (covering determinism and both negative-control
error paths), and the release binaries:

```sh
cargo fmt --manifest-path examples/rust-consumer/Cargo.toml --check
cargo test --manifest-path examples/rust-consumer/Cargo.toml
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release
cargo run --manifest-path examples/rust-consumer/Cargo.toml --release --bin parallel_pipeline -- \
  --shots 20000 --threads 4 --seed 7
```

Expected: the showcase checker prints `ok:` for this page, `cargo fmt --check`
exits 0, all 3 unit tests in `parallel_pipeline` pass, the default binary
prints `validated Bell parity and 128/128 observable predictions`, and repeated
`parallel_pipeline` runs with `--shots 20000 --threads 4 --seed 7` report
`logical_errors=227`.

## Limits

- `examples/rust-consumer/Cargo.toml` resolves `rstim` and `rmatching` `0.4.1`
  from crates.io by default; offline environments or unreleased workspace
  changes require a `[patch.crates-io]` override or a pre-populated Cargo cache.
- Determinism holds for a fixed `(circuit, shots, threads, seed)` tuple;
  changing `--threads` partitions the shot count into different per-worker RNG
  streams and produces a different statistically equivalent sample.
- `rmatching` accepts graphlike DEMs only; circuits whose decomposed DEM still
  contains hyperedges touching more than two detectors return an explicit
  `rmatching DEM error`.
- Each worker constructs its own `Matching` instance from the DEM text because
  `Matching::decode` mutates internal scratch state per thread; for very large
  DEMs, per-thread graph construction overhead should be amortized over larger
  shot batches.
- Wall-clock latency (`elapsed_ms`) and throughput (`throughput_shots_per_sec`)
  depend on CPU core count, clock speed, and release optimization.
