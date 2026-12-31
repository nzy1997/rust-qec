# End-to-End Multi-Core `rsinter` vs. Python `Sinter` Benchmark

Reproducible end-to-end parallel sampling-and-decoding threshold-sweep benchmark comparing:

- **Rust `rsinter`** (`target/release/rsinter collect`, `rstim` + `rmatching`, Rayon thread pool)
- **Python `Sinter`** (`sinter.collect`, `stim` + `pymatching`, `multiprocessing` worker pool)

Both harnesses execute on the exact same pinned rotated surface-code memory-X `.stim` fixtures
in `benchmarks/rsinter_vs_sinter/fixtures/`, measuring:

1. Total end-to-end wall-clock seconds across worker counts (`1, 4, 8` in `full`; `1, 4` in `smoke`)
2. Aggregate throughput (`shots/s`)
3. Peak resident set size (`MB`) via `/usr/bin/time -l` (macOS) / `/usr/bin/time -v` (Linux)
4. Per-circuit logical error rate (LER) statistical agreement via two-sided Fisher exact tests (`alpha = 0.01`)

## Pinned Fixtures

`benchmarks/rsinter_vs_sinter/fixtures/` contains deterministic rotated surface-code memory-X
circuits (`surface_code:rotated_memory_x`) at:

- `d=5, r=5` for `p in {0.002, 0.003, 0.005, 0.007}`
- `d=9, r=9` for `p in {0.002, 0.003, 0.005, 0.007}`

## Commands

Build the release `rsinter` binary with `rmatching-runner`:

```bash
cargo build --release -p rsinter --features rmatching-runner --bin rsinter
```

Run the smoke tier and verify:

```bash
python3 -m benchmarks.rsinter_vs_sinter.run --tier smoke --out /tmp/rsinter-smoke
python3 -m benchmarks.rsinter_vs_sinter.run verify --dir /tmp/rsinter-smoke
```

Run the full tier (8 circuits x 100,000 shots = 800,000 shots/sweep across 1, 4, 8 workers):

```bash
python3 -m benchmarks.rsinter_vs_sinter.run --tier full --out benchmarks/rsinter_vs_sinter/results/full
python3 -m benchmarks.rsinter_vs_sinter.run verify --dir benchmarks/rsinter_vs_sinter/results/full
```

Run the unit tests (smoke run, verifier PASS, and negative controls):

```bash
python3 -m unittest benchmarks.rsinter_vs_sinter.test_rsinter_vs_sinter -v
```

> Note: `verify` uses only the Python standard library (zero optional dependencies). Running
> `run` requires `stim`, `sinter`, and `pymatching` (and `matplotlib` unless `--skip-plot` is
> passed); pass `--sinter-python /path/to/venv/bin/python3` if needed.

## Caveats

- `rsinter` parallelizes across tasks via Rayon threads inside a single OS process, so
  `/usr/bin/time -l` captures its full multi-threaded peak RSS.
- `Sinter` distributes batches across `num_workers` separate Python worker subprocesses via
  `multiprocessing`, so `/usr/bin/time -l` captures only the parent process peak RSS (a lower
  bound on Sinter's total multi-process memory footprint).
