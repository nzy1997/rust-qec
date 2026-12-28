# qLDPC / Bivariate-Bicycle Code Construction, Exact Distance, and BP-OSD Workflow

Build a bivariate-bicycle (BB) CSS code with `qec-code`, verify its exact
minimum distance with `qec-ilp-core` (HiGHS), generate a noisy memory circuit
and detector error model (DEM) with `rstim`, and estimate circuit-level logical
error rates with `rbposd` through `rsinter`.

## What This Shows

This end-to-end walkthrough connects all four qLDPC stages in one RustQEC
workspace without external Python tooling:

1. **CSS / BB code construction (`qec-code`)**: export `H_X` and `H_Z` as
   `sparse_rows` JSON for the small `[[18, 2, 3]]` bivariate-bicycle instance
   `bb:lx=3,ly=3,a=0:0|1:0,b=0:0|0:1` (`A = 1 + x`, `B = 1 + y` on a `3 x 3`
   periodic lattice) and check CSS orthogonality (`H_X H_Z^T = 0 mod 2`).
2. **Exact minimum distance (`qec-ilp-core`)**: run the HiGHS binary-ILP exact
   CSS distance solver (`--features cli,distance-ilp-highs`) directly on the
   exported `hx.json` and `hz.json` files.
3. **Circuit and DEM generation (`rstim`)**: build a 3-round noisy Z-basis CSS
   memory circuit (`--features cli,codegen-css`) and extract its `.dem` file
   with `analyze_errors`.
4. **Circuit-level BP-OSD decoding (`rbposd` / `rsinter`)**: sample seeded
   detector/observable shots with `rstim detect`, decode them with `rsinter
   replay --decoder rbposd` (`--features rbposd-runner`), and emit a two-point
   smoke logical error rate table.

For larger `bb72` / `bb144` circuit-level BP-OSD curves and Rust-vs-Python
comparison harnesses, see
[`benchmarks/bb_circuit_bposd_compare/README.md`](benchmarks/bb_circuit_bposd_compare/README.md)
and [`docs/bb144_circuit_bposd_reproduction.md`](docs/bb144_circuit_bposd_reproduction.md).

## Run It

Run these commands from the repository root. The required feature flags are
`cli,distance-ilp-highs` on `qec-code` (for the `qec-ilp-core` HiGHS backend),
`cli,codegen-css` on `rstim` (for CSS memory circuit generation), and
`rbposd-runner` on `rsinter` (for BP-OSD replay decoding).

```sh
cargo build -q -p qec-code --features cli,distance-ilp-highs --bin qec-code
cargo build -q -p rstim --features cli,codegen-css --bin rstim
cargo build -q -p rsinter --features rbposd-runner --bin rsinter

workdir="${TMPDIR:-/tmp}/qldpc-bb-bposd-workflow"
rm -rf "$workdir"
mkdir -p "$workdir"

QEC="$(pwd)/target/debug/qec-code"
RSTIM="$(pwd)/target/debug/rstim"
RSINTER="$(pwd)/target/debug/rsinter"

# 1. Construct the [[18, 2, 3]] BB code and verify H_X H_Z^T = 0 (mod 2)
spec="bb:lx=3,ly=3,a=0:0|1:0,b=0:0|0:1"
"$QEC" code css export "$spec" hx > "$workdir/hx.json"
"$QEC" code css export "$spec" hz > "$workdir/hz.json"
python3 - "$workdir/hx.json" "$workdir/hz.json" <<'PY'
import json, sys
hx = json.load(open(sys.argv[1]))
hz = json.load(open(sys.argv[2]))
assert hx["num_cols"] == hz["num_cols"]
mismatches = sum(
    1 for rx in hx["rows"] for rz in hz["rows"]
    if len(set(rx) & set(rz)) % 2 != 0
)
print(f"n={hx['num_cols']} rows_x={len(hx['rows'])} rows_z={len(hz['rows'])} H_X*H_Z^T_nonzeros={mismatches}")
assert mismatches == 0
PY

# 2. Compute exact CSS distance with qec-ilp-core (HiGHS backend)
"$QEC" code css-distance exact \
  --hx "$workdir/hx.json" --hz "$workdir/hz.json" \
  --backend highs --json

# 3. Generate a noisy 3-round Z-basis CSS memory circuit and DEM, then decode with BP-OSD
printf "p\tshots\tlogical_errors\tler\n"
for p in 0.002 0.005; do
  "$RSTIM" gen --code css --task memory \
    --hx "$workdir/hx.json" --hz "$workdir/hz.json" \
    --basis z --rounds 3 \
    --after_clifford_depolarization "$p" \
    --before_measure_flip_probability "$p" \
    --after_reset_flip_probability "$p" \
    --out "$workdir/bb18_p${p}.stim"
  "$RSTIM" analyze_errors --in "$workdir/bb18_p${p}.stim" --out "$workdir/bb18_p${p}.dem"
  "$RSTIM" detect --in "$workdir/bb18_p${p}.stim" --shots 250 --seed 7 \
    --out "$workdir/dets_p${p}.b8" --out_format b8 \
    --obs_out "$workdir/obs_p${p}.b8" --obs_out_format b8
  "$RSINTER" replay --dem "$workdir/bb18_p${p}.dem" --dets "$workdir/dets_p${p}.b8" \
    --decoder rbposd --shots 250 \
    --predictions-out "$workdir/preds_p${p}.b8" --stats-out "$workdir/stats_p${p}.json"
  python3 - "$p" "$workdir/obs_p${p}.b8" "$workdir/preds_p${p}.b8" 250 <<'PY'
import sys
p, obs_path, preds_path, shots = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
obs = open(obs_path, "rb").read()
preds = open(preds_path, "rb").read()
assert len(obs) == len(preds) and len(obs) % shots == 0
row_bytes = len(obs) // shots
errors = sum(
    1 for s in range(shots)
    if obs[s*row_bytes:(s+1)*row_bytes] != preds[s*row_bytes:(s+1)*row_bytes]
)
print(f"{p}\t{shots}\t{errors}\t{errors / shots:.6f}")
PY
done

"$RSTIM" stats --in "$workdir/bb18_p0.005.stim"
head -n 5 "$workdir/bb18_p0.005.dem"
```

### Negative Control (Non-Commuting CSS Pair)

Passing a non-commuting CSS pair (`H_X H_Z^T != 0 mod 2`, where row `[0, 1]`
overlaps row `[0, 2]` on one qubit) into the CSS validation/distance step must
exit non-zero and reject the invalid code:

```sh
cat > "$workdir/bad_hx.json" <<'JSON'
{"format":"sparse_rows","num_cols":4,"rows":[[0,1]]}
JSON
cat > "$workdir/bad_hz.json" <<'JSON'
{"format":"sparse_rows","num_cols":4,"rows":[[0,2]]}
JSON
"$QEC" code css-distance exact \
  --hx "$workdir/bad_hx.json" --hz "$workdir/bad_hz.json" \
  --backend highs --json
```

## Expected Result

1. **CSS orthogonality check**:

```text
n=18 rows_x=9 rows_z=9 H_X*H_Z^T_nonzeros=0
```

2. **Exact ILP distance JSON (`qec-ilp-core` / HiGHS)**:

```json
{"status":"completed","distance":3,"method":"rstim-ilp-exact","bound_type":"exact","logical_class":"x_like","witness":{"x":[1,1,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"z":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],"weight":3},"requested_backend":"highs","backend":"highs","solver_status":"optimal",...}
```

3. **Two-point BP-OSD logical error rate smoke table (250 shots per point, `--seed 7`)**:

```text
p	shots	logical_errors	ler
0.002	250	2	0.008000
0.005	250	11	0.044000
```

4. **Circuit stats and DEM excerpt (`bb18_p0.005.stim` / `bb18_p0.005.dem`)**:

```text
instruction_count: 557
repeat_blocks: 0
max_repeat_depth: 0
num_qubits: 36
num_measurements: 72
num_detectors: 54
num_observables: 2
num_ticks: 37
num_sweep_bits: 0
```

The generated DEM (`bb18_p0.005.dem`, 974 lines) starts with valid `error(...)`
mechanisms referencing detector labels `D0..D53` and logical observables
`L0..L1`. Each `stats_p*.json` records `"decoder": "rbposd"`,
`"num_shots": 250`, `"num_detectors": 54`, and `"num_observables": 2`.

5. **Negative control**: exits with status `1` and prints:

```text
CSS X/Z checks are not orthogonal
```

## Code

Owning crates and CLI entry points:

- [`qec-code/src/cli.rs`](qec-code/src/cli.rs)
- [`qec-code/src/codes/built_in_css.rs`](qec-code/src/codes/built_in_css.rs)
- [`qec-code/src/distance_exact.rs`](qec-code/src/distance_exact.rs)
- [`qec-ilp-core/src/lib.rs`](qec-ilp-core/src/lib.rs)
- [`rstim/src/codegen/css.rs`](rstim/src/codegen/css.rs)
- [`rstim/src/cli.rs`](rstim/src/cli.rs)
- [`rbposd/src/lib.rs`](rbposd/src/lib.rs)
- [`rsinter/src/replay.rs`](rsinter/src/replay.rs)
- [`rsinter/src/bb_circuit_memory.rs`](rsinter/src/bb_circuit_memory.rs)

Related showcases and benchmark docs:

- [`docs/showcases/qec-code-css-construction.md`](docs/showcases/qec-code-css-construction.md)
- [`benchmarks/bb_circuit_bposd_compare/README.md`](benchmarks/bb_circuit_bposd_compare/README.md)
- [`docs/bb144_circuit_bposd_reproduction.md`](docs/bb144_circuit_bposd_reproduction.md)

## Verification

Validate the showcase document structure and links:

```sh
python3 tools/check_showcase_docs.py docs/showcases/qldpc-bb-bposd-workflow.md
```

Run the pipeline block in `Run It` and confirm:

- `H_X*H_Z^T_nonzeros=0` with `n=18`, `rows_x=9`, `rows_z=9`
- `qec-code code css-distance exact --backend highs --json` exits `0` with
  `"status":"completed"`, `"distance":3`, `"bound_type":"exact"`, and
  `"solver_status":"optimal"`
- `bb18_p0.005.stim` reports `36` qubits, `54` detectors, and `2` observables,
  and `bb18_p0.005.dem` is non-empty and parses cleanly in `rsinter replay`
- The BP-OSD LER table has both `p=0.002` and `p=0.005` rows with `250` shots
  each (`2/250 = 0.008000` and `11/250 = 0.044000` for `--seed 7`)
- The negative control command with `bad_hx.json` and `bad_hz.json` exits
  non-zero and prints `CSS X/Z checks are not orthogonal`

## Limits

- **Smoke budget, not a threshold study**: 250 shots per `p` point on a small
  `[[18, 2, 3]]` BB code is a fast (<1 minute, ~5 seconds after build) pipeline
  smoke check, not a high-precision threshold curve.
- **Exact ILP distance scaling**: `qec-ilp-core` with HiGHS (`distance-ilp-highs`)
  solves small codes (`n = 18`) in under a second, but exact binary-ILP distance
  does not scale directly to large qLDPC instances such as `bb72` or `bb144`;
  use `code css-distance random-window-upper-bound` for larger codes.
- **Default replay decoder configuration**: `rsinter replay --decoder rbposd`
  without `--decoder-config` uses default minimum-sum BP (`max_bp_iterations=30`)
  and `osd0` (`osd_order=0`). Full `bb72` / `bb144` circuit-level BP-OSD
  reproduction with `osd_cs` order 7 and 50,000-trial budgets is tracked
  separately in [#110](https://github.com/nzy1997/rust-qec/issues/110) and
  documented in
  [`benchmarks/bb_circuit_bposd_compare/README.md`](benchmarks/bb_circuit_bposd_compare/README.md).
- **Feature-gated binaries**: `distance-ilp-highs` compiles the bundled HiGHS
  C++ solver (`highs-sys`), so the first build requires a C++ toolchain and
  takes longer than subsequent runs.
