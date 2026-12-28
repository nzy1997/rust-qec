# Surface-Code Threshold Workflow and Stim/Sinter/PyMatching Migration

This showcase walks through a complete rotated surface-code threshold sweep in
RustQEC — from circuit generation and decomposed DEM extraction to MWPM
decoding, CSV/SVG plotting, and `rsinter` harness integration — alongside a
side-by-side migration table for users coming from Stim, Sinter, and
PyMatching.

## What This Shows

Users arriving from the Python `Stim + Sinter + PyMatching` stack typically
want one copy-pasteable workflow that sweeps code distances and physical error
rates, decodes syndromes with minimum-weight perfect matching, and writes a
threshold plot.

In RustQEC, that end-to-end loop is built directly into the workspace crates:

1. `rstim surface-code-ler` orchestrates `rstim circuit gen` (rotated Z-memory
   surface code), `rstim circuit dem --decompose-errors`, `rstim circuit
   detect`, and `rstim circuit decode --decoder rmatching` across a grid of
   `(distance, rounds, physical_error_rate)` points, writing both
   `surface-code-ler.csv` and `surface-code-ler.svg` with likelihood-interval
   bands.
2. `rsinter plot-error-rate-csv` re-plots any measured CSV with the same
   columns (`distance`, `physical_error_rate`, `shots`, `logical_failures`),
   and `rsinter`'s `surface_code_threshold` example demonstrates programmatic
   `rsinter::plot::plot_error_rate` usage.
3. For multi-decoder sweeps (comparing `rmatching`, `rbposd`, `rilpqec`, and
   Python baselines), [`benchmarks/surface_decoder/spec.toml`](benchmarks/surface_decoder/spec.toml)
   defines the declarative `rsinter bench` specification.

### Stim + Sinter + PyMatching to RustQEC Migration Table

| Python (`Stim` + `Sinter` + `PyMatching`) | RustQEC CLI | RustQEC Library API |
| --- | --- | --- |
| `stim.Circuit.generated("surface_code:rotated_memory_z", distance=d, rounds=r, ...)` | `rstim circuit gen --code surface_code --task rotated_memory_z --distance <d> --rounds <r> ...` | `rstim::codegen::rotated_memory_z_with_params(d, r, params)` |
| `circuit.detector_error_model(decompose_errors=True)` | `rstim circuit dem --in circuit.stim --decompose-errors --out circuit.dem` | `rstim::error_analyzer::ErrorAnalyzer::circuit_to_dem_decomposed(&circuit)` |
| `circuit.compile_detector_sampler().sample(shots, separate_observables=True)` | `rstim circuit detect --in circuit.stim --shots <n> --out dets.01 --obs-out obs.01` | `rstim::sampler::sample_batch(&circuit, shots, &mut rng)` |
| `pymatching.Matching.from_detector_error_model(dem).decode_batch(dets)` | `rstim circuit decode --decoder rmatching --dem circuit.dem --in dets.01 --out pred.01` | `rmatching::Matching::from_dem(&dem.to_string())` and `matching.decode(&syndrome)` |
| `sinter.collect(tasks=..., decoders=["pymatching"], num_workers=4, ...)` | `rstim surface-code-ler ...` or `rsinter bench run --spec benchmarks/surface_decoder/spec.toml ...` | `rsinter::collect::collect(tasks, decoders, &options)` |
| `sinter.plot_error_rate(ax=..., stats=...)` | `rsinter plot-error-rate-csv --input surface-code-ler.csv --out threshold.svg` | `rsinter::plot::plot_error_rate(&stats, x_fn, group_fn, &out)` |

## Run It

Run these commands from the repository root. The entire smoke workflow finishes
in well under one minute on a modern laptop after the initial Cargo build.

1. Run a deterministic rotated surface-code threshold smoke sweep across
   distances `d = 3, 5, 7` (with `rounds = d`) and five physical error rates
   spanning below and above threshold:

```sh
workdir="${TMPDIR:-/tmp}/rstim-surface-threshold"
rm -rf "$workdir"
mkdir -p "$workdir"

cargo run -q -p rstim --features cli --bin rstim -- surface-code-ler \
  --distances 3,5,7 \
  --rounds 3,5,7 \
  --physical-error-rates 0.003,0.005,0.008,0.012,0.016 \
  --shots 1000 \
  --seed 86 \
  --out-dir "$workdir"

cat "$workdir/surface-code-ler.csv"
```

2. Re-plot the measured CSV with `rsinter` (requires the `plotting` feature):

```sh
cargo run -q -p rsinter --features plotting --bin rsinter -- \
  plot-error-rate-csv \
  --input "$workdir/surface-code-ler.csv" \
  --out "$workdir/rsinter-measured-threshold.svg"
```

3. Run the `rsinter` programmatic plotting example:

```sh
cargo run -q -p rsinter --features plotting --example surface_code_threshold -- \
  "$workdir/rsinter-example-threshold.svg"
```

4. Optional: inspect the declarative multi-decoder benchmark spec in
   [`benchmarks/surface_decoder/spec.toml`](benchmarks/surface_decoder/spec.toml)
   or run the full multi-decoder smoke harness via `make bench-surface-smoke`
   (see [`docs/showcases/benchmark-evidence.md`](docs/showcases/benchmark-evidence.md)).

## Expected Result

With `--seed 86` and `--shots 1000`, `rstim surface-code-ler` prints exact
deterministic failure counts and writes both `surface-code-ler.csv` and
`surface-code-ler.svg`:

```text
d=3 p=0.003: 9/1000 logical failures
d=3 p=0.005: 14/1000 logical failures
d=3 p=0.008: 43/1000 logical failures
d=3 p=0.012: 98/1000 logical failures
d=3 p=0.016: 142/1000 logical failures
d=5 p=0.003: 3/1000 logical failures
d=5 p=0.005: 11/1000 logical failures
d=5 p=0.008: 46/1000 logical failures
d=5 p=0.012: 121/1000 logical failures
d=5 p=0.016: 221/1000 logical failures
d=7 p=0.003: 1/1000 logical failures
d=7 p=0.005: 9/1000 logical failures
d=7 p=0.008: 50/1000 logical failures
d=7 p=0.012: 155/1000 logical failures
d=7 p=0.016: 290/1000 logical failures
```

Key threshold behavior visible in `surface-code-ler.csv` and the generated SVG:

- **Below threshold (`p = 0.003` and `p = 0.005`)**: logical error rates
  decrease strictly as distance increases:
  - At `p = 0.003`: per-round rate drops from `0.00302` (`d=3`) to `0.00060`
    (`d=5`) to `0.00014` (`d=7`); per-shot failures drop from `9` to `3` to
    `1`.
  - At `p = 0.005`: per-round rate drops from `0.00471` (`d=3`) to `0.00222`
    (`d=5`) to `0.00130` (`d=7`); per-shot failures drop from `14` to `11` to
    `9`.
- **Above threshold (`p = 0.016`)**: larger distances perform worse — per-round
  rate rises from `0.05269` (`d=3`) to `0.05506` (`d=5`) to `0.05828` (`d=7`),
  and per-shot failures rise from `142` to `221` to `290`.

Both `rsinter plot-error-rate-csv` and `surface_code_threshold` write non-empty
SVG files (`rsinter-measured-threshold.svg` and
`rsinter-example-threshold.svg`) starting with `<svg`.

## Code

- [`rstim/src/surface_code_ler.rs`](rstim/src/surface_code_ler.rs) implements
  `rstim surface-code-ler`, including per-round error-rate inversion,
  likelihood-ratio confidence bands, CSV export, and SVG plotting.
- [`rsinter/examples/surface_code_threshold.rs`](rsinter/examples/surface_code_threshold.rs)
  shows programmatic plotting via `rsinter::plot::plot_error_rate`.
- [`rsinter/README.md`](rsinter/README.md) documents `rsinter` features,
  `plot-error-rate-csv`, and `rsinter replay`.
- [`rmatching/README.md`](rmatching/README.md) documents the Sparse Blossom
  MWPM decoder and its DEM parser contract.
- [`benchmarks/surface_decoder/spec.toml`](benchmarks/surface_decoder/spec.toml)
  defines the multi-decoder `rsinter bench` smoke specification.
- [`examples/rust-consumer/src/main.rs`](examples/rust-consumer/src/main.rs)
  shows a standalone downstream Rust crate calling `rstim` and `rmatching`.
- [`rstim/doc/getting_started.md`](rstim/doc/getting_started.md) provides
  additional Rust library snippets for `rstim`, `rmatching`, and `rsinter`.

## Verification

1. Run the smoke sweep and verify strict monotonic decrease below threshold
   (`p = 0.003` and `p = 0.005`) plus non-empty SVG outputs:

```sh
workdir="${TMPDIR:-/tmp}/rstim-surface-threshold"
cargo run -q -p rstim --features cli --bin rstim -- surface-code-ler \
  --distances 3,5,7 \
  --rounds 3,5,7 \
  --physical-error-rates 0.003,0.005,0.008,0.012,0.016 \
  --shots 1000 \
  --seed 86 \
  --out-dir "$workdir"

python3 - "$workdir/surface-code-ler.csv" "$workdir/surface-code-ler.svg" <<'PY'
import csv, sys
rows = list(csv.DictReader(open(sys.argv[1])))
by_p = {}
for row in rows:
    by_p.setdefault(float(row["physical_error_rate"]), {})[int(row["distance"])] = float(
        row["logical_error_rate_per_round"]
    )
for p in (0.003, 0.005):
    assert by_p[p][3] > by_p[p][5] > by_p[p][7], f"expected monotonic drop at p={p}: {by_p[p]}"
assert by_p[0.016][3] < by_p[0.016][5] < by_p[0.016][7], f"expected rise above threshold: {by_p[0.016]}"
svg = open(sys.argv[2]).read()
assert svg.lstrip().startswith("<svg") and len(svg) > 1000
print("ok: threshold monotonic ordering and SVG verified")
PY
```

2. Run the `rsinter` threshold example and validate this showcase document:

```sh
cargo run -q -p rsinter --features plotting --example surface_code_threshold -- \
  "$workdir/rsinter-example-threshold.svg"
python3 tools/check_showcase_docs.py docs/showcases/surface-code-threshold-workflow.md
```

3. Negative control — strip the required `## Limits` section from a temporary
   copy and confirm `check_showcase_docs.py` exits non-zero with
   `missing required section: Limits`:

```sh
python3 - <<'PY'
import subprocess, tempfile
from pathlib import Path

src = Path("docs/showcases/surface-code-threshold-workflow.md").read_text(encoding="utf-8")
without_limits = src.split("\n## Limits\n", 1)[0] + "\n"
with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as tmp:
    tmp.write(without_limits)
    tmp_path = Path(tmp.name)
try:
    proc = subprocess.run(
        ["python3", "tools/check_showcase_docs.py", str(tmp_path)],
        text=True,
        capture_output=True,
    )
    assert proc.returncode != 0, "expected non-zero exit when Limits is removed"
    assert "missing required section: Limits" in proc.stderr, proc.stderr
    print("ok: negative control failed as expected with missing required section: Limits")
finally:
    tmp_path.unlink(missing_ok=True)
PY
```

## Limits

- **Smoke shot budget, not publication statistics**: `1,000` shots per
  `(distance, p)` point is chosen so the entire sweep completes in seconds.
  At low physical error rates (`p = 0.003`), confidence intervals are wide
  (`1/1000` at `d = 7`). Full-scale publication benchmark campaigns are tracked
  separately in GitHub issues `#1362` and `#601`.
- **Synthetic data in `surface_code_threshold.rs`**: the `rsinter` example in
  [`rsinter/examples/surface_code_threshold.rs`](rsinter/examples/surface_code_threshold.rs)
  plots hardcoded synthetic `TaskStats` to demonstrate the plotting API without
  running a decoder; use `rstim surface-code-ler` or `rsinter bench` for real
  sampled measurements.
- **Graphlike DEM requirement for `rmatching`**: `rmatching` rejects
  higher-degree hyperedges, so always extract DEMs with `--decompose-errors`
  (or `ErrorAnalyzer::circuit_to_dem_decomposed`).
- **Feature and native plotting prerequisites**: `rsinter`'s `plotting`
  feature (used by `plot-error-rate-csv` and `surface_code_threshold`) requires
  passing `--features plotting` and having native `fontconfig` / `pkg-config`
  prerequisites installed as listed in [`README.md`](README.md).
