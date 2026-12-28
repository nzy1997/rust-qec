# ML Decoder Dataset Generation and `rsinter replay` Evaluation

This showcase demonstrates an end-to-end machine-learning QEC workflow using
`rstim` and `rsinter`: generate aligned bit-packed (`b8`) detector and
observable datasets, load them in dependency-light Python (NumPy with a pure
standard-library fallback) ready for PyTorch or JAX, export custom decoder
predictions back to `b8`, and compare against `rmatching` on the exact same
frozen shots via `rsinter replay`.

## What This Shows

Machine-learning QEC researchers need both fast bit-packed training data
generation and a decoder-agnostic, reproducible evaluation harness that scores
custom neural decoders against classical baselines on identical shots.

This workflow exercises the full loop on a rotated surface-code memory-X
circuit (`distance=5`, `rounds=5`, `p=0.005`, `120` detectors, `1` observable,
`50,000` seeded shots):

1. `rstim gen`, `rstim stats`, and `rstim analyze_errors --decompose_errors`
   generate the circuit and its graphlike detector error model (DEM).
2. `rstim detect` writes aligned `dets.b8` (`50,000 * ceil(120 / 8) = 750,000`
   bytes) and `obs.b8` (`50,000 * ceil(1 / 8) = 50,000` bytes) while measuring
   dataset-generation throughput (`shots/s` and `MB/s`).
3. `rsinter replay --decoder rmatching` decodes the frozen `dets.b8` file
   without reading `obs.b8`, writing deterministic `rmatching_preds.b8` and a
   SHA-256-stamped `rmatching_stats.json` report.
4. A dependency-light Python loader unpacks `dets.b8` and `obs.b8` into
   bit matrices (ready for `torch.from_numpy` or `jnp.asarray`), exports a
   stand-in predictor's outputs back to Stim `b8` format (`ml_preds.b8`), and
   scores both the custom predictor and `rmatching` against `obs.b8`.
5. Two negative controls verify that truncated `b8` inputs are rejected with a
   non-zero exit code instead of silently scoring partial data.

## Run It

Run these commands from the repository root. Build the release binaries once so
dataset generation and replay run at native speed:

```sh
cargo build --release -p rstim --features cli -p rsinter --features rmatching-runner
```

Generate the circuit, inspect its dimensions, extract a decomposed DEM, and
sample `50,000` aligned `b8` shots while reporting generation throughput:

```sh
workdir="${TMPDIR:-/tmp}/ml-decoder-dataset-and-replay"
rm -rf "$workdir"
mkdir -p "$workdir"

./target/release/rstim gen \
  --code surface_code \
  --task rotated_memory_x \
  --distance 5 \
  --rounds 5 \
  --after_clifford_depolarization 0.005 \
  --after_reset_flip_probability 0.005 \
  --before_measure_flip_probability 0.005 \
  --before_round_data_depolarization 0.005 \
  --out "$workdir/surface_d5_r5.stim"

./target/release/rstim stats --in "$workdir/surface_d5_r5.stim"

./target/release/rstim analyze_errors \
  --decompose_errors \
  --in "$workdir/surface_d5_r5.stim" \
  --out "$workdir/surface_d5_r5.dem"

python3 - "$workdir" <<'PY'
import subprocess
import sys
import time
from pathlib import Path

workdir = Path(sys.argv[1])
shots = 50_000
t0 = time.perf_counter()
subprocess.run(
    [
        "./target/release/rstim",
        "detect",
        "--in", str(workdir / "surface_d5_r5.stim"),
        "--shots", str(shots),
        "--seed", "7",
        "--out", str(workdir / "dets.b8"),
        "--out_format", "b8",
        "--obs_out", str(workdir / "obs.b8"),
        "--obs_out_format", "b8",
    ],
    check=True,
)
elapsed = time.perf_counter() - t0
dets_bytes = (workdir / "dets.b8").stat().st_size
obs_bytes = (workdir / "obs.b8").stat().st_size
total_bytes = dets_bytes + obs_bytes
print(
    f"generated shots={shots} dets_bytes={dets_bytes} obs_bytes={obs_bytes} "
    f"elapsed_s={elapsed:.4f} throughput={shots / elapsed:,.0f} shots/s "
    f"({total_bytes / elapsed / 1e6:.2f} MB/s)"
)
PY
```

Run `rsinter replay` with `rmatching` on the frozen `dets.b8` file:

```sh
./target/release/rsinter replay \
  --dem "$workdir/surface_d5_r5.dem" \
  --dets "$workdir/dets.b8" \
  --shots 50000 \
  --decoder rmatching \
  --predictions-out "$workdir/rmatching_preds.b8" \
  --stats-out "$workdir/rmatching_stats.json"

cat "$workdir/rmatching_stats.json"
```

Load the aligned `b8` arrays in Python (using NumPy when available, or the
standard library otherwise), export a stand-in predictor's `ml_preds.b8`, and
compare logical error rates against `rmatching`:

```sh
python3 - "$workdir" <<'PY'
import json
import sys
from pathlib import Path

try:
    import numpy as np
except ImportError:
    np = None

workdir = Path(sys.argv[1])
shots = 50_000
num_detectors = 120
num_observables = 1


def load_b8(path: Path, num_bits: int, expected_shots: int):
    raw = path.read_bytes()
    row_bytes = (num_bits + 7) // 8
    expected_bytes = expected_shots * row_bytes
    if len(raw) != expected_bytes:
        raise SystemExit(
            f"Error: {path.name} has {len(raw)} bytes; expected {expected_bytes} "
            f"for {expected_shots} shots ({row_bytes} bytes/shot)"
        )
    if np is not None:
        packed = np.frombuffer(raw, dtype=np.uint8).reshape(expected_shots, row_bytes)
        return np.unpackbits(packed, axis=1, bitorder="little")[:, :num_bits]
    return [
        [(raw[s * row_bytes + b // 8] >> (b % 8)) & 1 for b in range(num_bits)]
        for s in range(expected_shots)
    ]


def save_b8(path: Path, bits, num_bits: int) -> None:
    if np is not None:
        packed = np.packbits(bits[:, :num_bits].astype(np.uint8), axis=1, bitorder="little")
        path.write_bytes(packed.tobytes())
        return
    row_bytes = (num_bits + 7) // 8
    out = bytearray(len(bits) * row_bytes)
    for s, row in enumerate(bits):
        for b in range(num_bits):
            if row[b]:
                out[s * row_bytes + b // 8] |= 1 << (b % 8)
    path.write_bytes(bytes(out))


dets = load_b8(workdir / "dets.b8", num_detectors, shots)
obs = load_b8(workdir / "obs.b8", num_observables, shots)
rmatching_preds = load_b8(workdir / "rmatching_preds.b8", num_observables, shots)

# Replace this trivial all-zero baseline with your PyTorch/JAX model inference.
if np is not None:
    ml_preds = np.zeros((shots, num_observables), dtype=np.uint8)
    save_b8(workdir / "ml_preds.b8", ml_preds, num_observables)
    reloaded_ml = load_b8(workdir / "ml_preds.b8", num_observables, shots)
    ml_errors = int(np.any(reloaded_ml != obs, axis=1).sum())
    mwpm_errors = int(np.any(rmatching_preds != obs, axis=1).sum())
    backend = f"numpy-{np.__version__}"
else:
    ml_preds = [[0] * num_observables for _ in range(shots)]
    save_b8(workdir / "ml_preds.b8", ml_preds, num_observables)
    reloaded_ml = load_b8(workdir / "ml_preds.b8", num_observables, shots)
    ml_errors = sum(int(p != o) for p, o in zip(reloaded_ml, obs))
    mwpm_errors = sum(int(p != o) for p, o in zip(rmatching_preds, obs))
    backend = "stdlib"

stats = json.loads((workdir / "rmatching_stats.json").read_text())
assert stats["num_shots"] == shots
assert stats["num_detectors"] == num_detectors
assert stats["num_observables"] == num_observables

print(f"loader_backend={backend} shots={shots} detectors={num_detectors} observables={num_observables}")
print(f"baseline_zero: logical_errors={ml_errors}/{shots} ler={ml_errors / shots:.6f}")
print(f"rmatching:     logical_errors={mwpm_errors}/{shots} ler={mwpm_errors / shots:.6f}")
PY
```

Negative controls: truncate `dets.b8` by one byte and pass it to `rsinter replay`,
and truncate `ml_preds.b8` by one byte and pass it to the byte-length check.
Both commands must exit non-zero:

```sh
head -c 749999 "$workdir/dets.b8" > "$workdir/dets_truncated.b8"
./target/release/rsinter replay \
  --dem "$workdir/surface_d5_r5.dem" \
  --dets "$workdir/dets_truncated.b8" \
  --shots 50000 \
  --decoder rmatching \
  --predictions-out "$workdir/bad_preds.b8" \
  --stats-out "$workdir/bad_stats.json"
```

```sh
head -c 49999 "$workdir/ml_preds.b8" > "$workdir/ml_preds_truncated.b8"
python3 - "$workdir/ml_preds_truncated.b8" <<'PY'
import sys
from pathlib import Path

path = Path(sys.argv[1])
raw = path.read_bytes()
expected = 50_000 * 1
if len(raw) != expected:
    raise SystemExit(f"Error: {path.name} has {len(raw)} bytes; expected {expected} for 50000 shots")
PY
```

## Expected Result

`rstim stats` reports the circuit dimensions:

```text
instruction_count: 1123
repeat_blocks: 0
max_repeat_depth: 0
num_qubits: 49
num_measurements: 145
num_detectors: 120
num_observables: 1
num_ticks: 36
num_sweep_bits: 0
```

Dataset generation writes exact packed sizes (`dets_bytes=750000`,
`obs_bytes=50000`). Timing varies by machine; on an Apple Silicon release build
this smoke run completed in ~0.014 s (~3.5M shots/s, ~55 MB/s):

```text
generated shots=50000 dets_bytes=750000 obs_bytes=50000 elapsed_s=0.0144 throughput=3,464,283 shots/s (55.43 MB/s)
```

`rsinter replay` writes `rmatching_preds.b8` (`50,000` bytes) and
`rmatching_stats.json` with deterministic SHA-256 digests for `--seed 7`:

```json
{
  "schema_version": 1,
  "decoder": "rmatching",
  "decoder_config": {},
  "num_shots": 50000,
  "num_detectors": 120,
  "num_observables": 1,
  "batch_size": 65536,
  "batches": 1,
  "detector_bytes": 750000,
  "prediction_bytes": 50000,
  "dem_sha256": "ff84872719809f7665d9404b706dbfe132dd5a2131390285b95febfbb2d1b9d2",
  "detectors_sha256": "efe670af769615f047bc2b03d25409efeab774c067bf4d2e3f5056ced5f328c6",
  "predictions_sha256": "2a69d0edf800251f554d5ccf5bfc5847760554c21464ec25774fb6aeebc36637"
}
```

The Python loader and comparison script prints deterministic error counts for
`--seed 7`:

```text
loader_backend=numpy-2.4.2 shots=50000 detectors=120 observables=1
baseline_zero: logical_errors=10005/50000 ler=0.200100
rmatching:     logical_errors=643/50000 ler=0.012860
```

The two negative controls exit non-zero with explicit mismatch diagnostics:

```text
Error: detector input has 749999 bytes, not divisible by row width 15
```

```text
Error: ml_preds_truncated.b8 has 49999 bytes; expected 50000 for 50000 shots
```

## Code

Primary training-data and replay documentation:

- [`rstim/doc/training-data.md`](rstim/doc/training-data.md)
- [`rstim/doc/examples/load_training_data.py`](rstim/doc/examples/load_training_data.py)
- [`docs/rsinter-replay.md`](docs/rsinter-replay.md)

Owning crates and replay implementation:

- [`rstim/src/cli.rs`](rstim/src/cli.rs)
- [`rsinter/src/replay.rs`](rsinter/src/replay.rs)
- [`rsinter/src/bin/rsinter.rs`](rsinter/src/bin/rsinter.rs)

## Verification

Validate this showcase page's required sections and repo-relative links:

```sh
python3 tools/check_showcase_docs.py docs/showcases/ml-decoder-dataset-and-replay.md
```

Run the commands in `Run It` and confirm:

1. `dets.b8` is exactly `750,000` bytes and `obs.b8` is exactly `50,000` bytes.
2. `rmatching_stats.json` records `num_shots = 50000`, `num_detectors = 120`,
   `num_observables = 1`, and the SHA-256 digests listed in `Expected Result`.
3. `rmatching` achieves `643/50000` logical errors (`0.012860`) versus
   `10005/50000` (`0.200100`) for the all-zero baseline.
4. Both truncated-file negative controls exit non-zero and print the mismatch
   diagnostics rather than silently scoring partial data.

## Limits

- This showcase uses an all-zero stand-in predictor rather than a trained
  neural network. Training and publishing a production ML decoder model is out
  of scope.
- `rsinter replay` intentionally reads only the DEM and `dets.b8` (never
  `obs.b8`) so replay stays blind to ground-truth answers; scoring predictions
  against `obs.b8` is performed in the separate evaluation step.
- `rmatching` requires a graphlike DEM (`--decompose_errors`); non-graphlike
  hyperedge components are rejected rather than approximated. For general LDPC
  codes, pass `--decoder rbposd` or `--decoder rbplsd` with `--features rbposd-runner`.
- Throughput (`shots/s`, `MB/s`) and `decode_seconds` depend on CPU
  architecture, build profile (`--release`), and disk I/O; only the packed byte
  sizes, SHA-256 digests, and error counts are hardware-independent for a fixed
  seed and binary version.
- Optional per-shot simulator ground truth (`--trace_out traces.jsonl`) is much
  larger and slower than packed `b8` sampling; see
  [`rstim/doc/training-data.md`](rstim/doc/training-data.md) before enabling it
  at scale.
