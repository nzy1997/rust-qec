# Atom-Loss and Delayed-Erasure Modeling, Conditioned Decoding, and Visual Debugging

This showcase walks a hardware or QEC researcher end-to-end through modeling
heralded atom loss and delayed erasures in `.stim`, comparing
erasure-conditioned decoding against unconditioned decoding on the exact same
seeded shots, and visually debugging a concrete shot with both Private/Public
SVG exports and the zero-install browser WASM Shot Lab.

## What This Shows

Physical atom loss differs from ordinary Pauli noise: a lost atom leaves an
empty trap (`LOSS`), subsequent gates touching that atom are skipped until
replenishment, and the erasure is only revealed later at a loss-visible
readout (`ML` or `MRL`, which emits adjacent `loss_flag,value_bit` records).
Between onset and readout, the erasure is *delayed* (latent) — known to the
simulator's ground truth (**Private** view) but unknown to a real decoder
(**Public** view), which only observes the herald flag and a causal backtrack
window.

This workflow connects three native RustQEC capabilities on one deterministic
`d = 3, r = 3` rotated surface-code fixture:

1. **Circuit modeling**: generate a loss-visible `d = 3, r = 3` rotated
   Z-memory surface-code circuit with `rstim gen` using
   `--operation_loss_probability` and `--measurement_loss_probability`.
2. **Conditioned vs. unconditioned decoding**: export a deterministic
   `measurements_blinded` dataset (`1,000` shots, `--seed 42`), decode it with
   the loss-aware `rstim decode --decoder envelope-matching` path (which builds
   a reweighted `rmatching` graph per observed loss pattern), and compare
   against decoding the exact same syndromes with all loss flags zeroed (one
   fixed unconditioned matching graph).
3. **Visual debugging**: render `--seed 7` of the same fixture with `rstim
   render_svg --sample_shot --visibility private` vs. `--visibility public` to
   inspect latent erasure spans, skipped gates, heralded readouts, and causal
   backtrack windows — or load the exact same `.stim` file directly in the
   hosted [WASM Shot Lab local-file entry](https://nzy1997.github.io/rust-qec/interactive/local/)
   with zero Rust installation.

## Run It

Run these commands from the repository root.

1. Generate the deterministic `d = 3, r = 3` loss-visible rotated surface-code
   fixture:

```sh
workdir="${TMPDIR:-/tmp}/rstim-atom-loss-debugging"
rm -rf "$workdir"
mkdir -p "$workdir"

cargo run -q -p rstim --features cli --bin rstim -- gen \
  --code surface_code \
  --task rotated_memory_z \
  --distance 3 \
  --rounds 3 \
  --before_round_data_depolarization 0.001 \
  --after_clifford_depolarization 0.001 \
  --before_measure_flip_probability 0.001 \
  --after_reset_flip_probability 0.001 \
  --operation_loss_probability 0.02 \
  --measurement_loss_probability 0.02 \
  --out "$workdir/surface-d3-r3-loss.stim"
```

2. Export a seeded `measurements_blinded` dataset (`1,000` shots, `--seed 42`)
   and run **erasure-conditioned** decoding (`envelope-matching`):

```sh
cargo run -q -p rstim --features cli --bin rstim -- dataset export \
  --circuit "$workdir/surface-d3-r3-loss.stim" \
  --shots 1000 \
  --seed 42 \
  --mode measurements_blinded \
  --logical-x-qubits 1,2,3 \
  --public-out "$workdir/public" \
  --private-out "$workdir/private"

cargo run -q -p rstim --features cli --bin rstim -- decode \
  --decoder envelope-matching \
  --dataset "$workdir/public" \
  --out "$workdir/conditioned-pred.b8" \
  --stats-out "$workdir/conditioned-stats.json"

cargo run -q -p rstim --features cli --bin rstim -- dataset score \
  --dataset "$workdir/public" \
  --private "$workdir/private" \
  --predictions "$workdir/conditioned-pred.b8" \
  --decode-stats "$workdir/conditioned-stats.json" \
  --format human
```

3. Run **unconditioned** decoding on the exact same `1,000` shots by clearing
   every even-indexed `loss_flag` bit in `public/shots.b8` (preserving every
   odd-indexed `value_bit` measurement outcome), importing that blinded-flag
   payload, decoding with the fixed base matching graph, and scoring against
   the same private answer bundle:

```sh
python3 - "$workdir/public/shots.b8" "$workdir/unconditioned-shots.b8" <<'PY'
import sys
data = bytearray(open(sys.argv[1], "rb").read())
for i in range(len(data)):
    data[i] &= 0xAA  # clear even bits (loss_flag), keep odd bits (value_bit)
open(sys.argv[2], "wb").write(data)
PY

cargo run -q -p rstim --features cli --bin rstim -- dataset import \
  --circuit "$workdir/surface-d3-r3-loss.stim" \
  --shots "$workdir/unconditioned-shots.b8" \
  --shots-format b8 \
  --out "$workdir/public-unconditioned"

cargo run -q -p rstim --features cli --bin rstim -- decode \
  --decoder envelope-matching \
  --dataset "$workdir/public-unconditioned" \
  --out "$workdir/unconditioned-pred.b8" \
  --stats-out "$workdir/unconditioned-stats.json"

cargo run -q -p rstim --features cli --bin rstim -- dataset score \
  --dataset "$workdir/public" \
  --private "$workdir/private" \
  --predictions "$workdir/unconditioned-pred.b8" \
  --format human
```

4. Render **Private** (ground truth) and **Public** (decoder-facing) SVG
   diagrams for a concrete seeded shot (`--seed 7`) of the same fixture:

```sh
cargo run -q -p rstim --features cli --bin rstim -- render_svg \
  --sample_shot \
  --seed 7 \
  --visibility private \
  --in "$workdir/surface-d3-r3-loss.stim" \
  --out "$workdir/shot-seed7-private.svg"

cargo run -q -p rstim --features cli --bin rstim -- render_svg \
  --sample_shot \
  --seed 7 \
  --visibility public \
  --in "$workdir/surface-d3-r3-loss.stim" \
  --out "$workdir/shot-seed7-public.svg"
```

5. Try the same fixture interactively in a browser without installing Rust by
   opening the hosted
   [WASM Shot Lab local-file entry](https://nzy1997.github.io/rust-qec/interactive/local/)
   and selecting `$workdir/surface-d3-r3-loss.stim` (all parsing and sampling
   runs locally in WebAssembly). For a local loopback server from this
   workspace, run `cargo run -p rstim --features shot-viewer --bin rstim -- shot_viewer`.

## Expected Result

### Conditioned vs. Unconditioned Decoding (`d = 3, r = 3`, `1,000` shots, `--seed 42`)

| Decoding mode | Observed loss patterns | Matching graph builds | Cache hits | Logical errors | Logical error rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Conditioned (`envelope-matching`) | `816` | `816` | `184` | `64 / 1000` | `6.4%` |
| Unconditioned (fixed base graph, loss flags cleared) | `1` | `1` | `999` | `91 / 1000` | `9.1%` |

Conditioning the matching graph weights on the observed herald flags eliminates
`27` logical errors on the exact same `1,000` shots (a `29.7%` relative
reduction in logical error rate).

### Private vs. Public SVG Output (`--seed 7`)

Both SVG files are non-empty, start with `<svg`, and preserve the same `2`
heralded loss readouts (`L=1`) and `4` fired detector blocks
(`stroke="#2563eb" fill="#dbeafe"`), while enforcing strict visibility
separation:

- **Private SVG (`shot-seed7-private.svg`)** carries
  `data-visibility="private"` and exposes hidden physical trajectories: `2`
  latent erasure spans (`erasure-span-latent`), `8` skipped-gate annotations
  (`gate-skipped`, `4` `skip-cross` markers), `2` private loss onset markers
  (`>L</text>`), and `0` `backtrack-window` elements.
- **Public SVG (`shot-seed7-public.svg`)** carries `data-visibility="public"`,
  replaces private onset/span information with `4` decoder-facing
  `backtrack-window` intervals, and contains `0` `erasure-span-latent`, `0`
  `gate-skipped`, `0` `skip-cross`, and `0` `>L</text>` markers.

## Code

- [`rstim/src/qp101_svg.rs`](rstim/src/qp101_svg.rs) implements
  `SvgVisibility::{Private, Public}` delayed-erasure SVG rendering.
- [`rstim/src/erasure_model.rs`](rstim/src/erasure_model.rs) defines the
  platform-neutral `ErasureModel` contract and `NeutralAtomLossModel`.
- [`docs/design/delayed-erasure-visualization.md`](docs/design/delayed-erasure-visualization.md)
  documents the Private/Public visibility boundary and `extensions.delayed_erasure`
  QP101-ZY overlay contract.
- [`renvelope/README.md`](renvelope/README.md) documents the reference
  atom-loss envelope decoders (`renvelope prepare`, `decode`, `matching`) that
  cross-validate `rstim decode`.
- [`rstim/tests/cli_render_svg.rs`](rstim/tests/cli_render_svg.rs) tests
  Private/Public delayed-erasure SVG rendering for both `.stim` and `.qp101.json`.
- [`rstim/tests/unified_decode.rs`](rstim/tests/unified_decode.rs) tests
  `rstim decode --decoder envelope-matching` and `rstim dataset score`.
- [`docs/showcases/rstim-render-svg-atom-loss.md`](docs/showcases/rstim-render-svg-atom-loss.md)
  covers basic `rstim render_svg` sample-shot and DEM-highlight rendering.

## Verification

1. Validate this showcase page and verify the conditioned vs. unconditioned
   decoding comparison plus Private/Public SVG visibility markers on the
   generated `d = 3, r = 3` fixture:

```sh
python3 tools/check_showcase_docs.py docs/showcases/atom-loss-erasure-debugging.md

workdir="${TMPDIR:-/tmp}/rstim-atom-loss-debugging"
python3 - "$workdir/conditioned-stats.json" "$workdir/unconditioned-stats.json" \
          "$workdir/shot-seed7-private.svg" "$workdir/shot-seed7-public.svg" <<'PY'
import json, sys

cond = json.load(open(sys.argv[1]))
uncond = json.load(open(sys.argv[2]))
assert cond["distinct_loss_patterns"] > 1 and cond["matching_graph_builds"] > 1
assert uncond["distinct_loss_patterns"] == 1 and uncond["matching_graph_builds"] == 1

priv = open(sys.argv[3]).read()
pub = open(sys.argv[4]).read()
assert 'data-visibility="private"' in priv and 'data-visibility="public"' in pub
for marker in ("erasure-span-latent", "gate-skipped", "skip-cross", ">L</text>"):
    assert marker in priv, f"private SVG missing {marker}"
    assert marker not in pub, f"public SVG leaked private marker {marker}"
assert "backtrack-window" in pub and "backtrack-window" not in priv
assert priv.count("L=1") == pub.count("L=1") > 0
print("ok: conditioned/unconditioned stats and Private/Public SVGs verified")
PY
```

2. Run the focused Rust test suites covering Private/Public SVG visibility and
   loss-conditioned decoding:

```sh
cargo test -p rstim --test cli_render_svg --test unified_decode -q
```

3. Negative control — render Private and Public SVGs on a minimal fixture with
   an **unheralded** erasure (`LOSS(1) 0` followed by ordinary `M 0 1`, with no
   loss-visible `ML`/`MRL` readout) and assert that private/unheralded erasure
   markers are present in the Private SVG and completely absent from the Public
   SVG:

```sh
python3 - <<'PY'
import subprocess

circuit = "R 0 1\nLOSS(1) 0\nH 0\nCX 0 1\nM 0 1\nDETECTOR rec[-2]\n"
def render(vis: str) -> str:
    proc = subprocess.run(
        ["cargo", "run", "-q", "-p", "rstim", "--features", "cli", "--bin", "rstim", "--",
         "render_svg", "--sample_shot", "--seed", "7", "--visibility", vis],
        input=circuit, text=True, capture_output=True, check=True,
    )
    return proc.stdout

priv = render("private")
pub = render("public")
for marker in ("erasure-span-latent", "gate-skipped", "skip-cross", ">L</text>", "1[L]"):
    assert marker in priv, f"private SVG missing unheralded marker {marker}"
    assert marker not in pub, f"public SVG leaked unheralded marker {marker}"
assert "backtrack-window" not in pub
print("ok: negative control confirmed zero private/unheralded leakage in Public SVG")
PY
```

## Limits

- **Small workflow fixture, not a benchmark campaign**: `d = 3, r = 3` with
  `1,000` shots is sized for fast local verification and visual debugging.
  Large-scale erasure benchmark campaigns are tracked separately in GitHub
  issue `#1363`.
- **Ideal loss-flag requirement for `rstim decode`**: `rstim decode --decoder
  envelope-matching` and `renvelope prepare` currently require ideal
  (argument-free) `ML`/`MRL` readouts and a `measurements_blinded` dataset with
  `TICK[rstim:logical_flip_point]`. Misclassification-aware decoding is not
  covered by this showcase.
- **Exact Envelope-MLE feature flag**: `rstim decode --decoder envelope-mle`
  requires building `rstim` with `--features ilp` (HiGHS solver prerequisites);
  the default `--features cli` build provides `envelope-matching`.
- **Interactive Shot Lab size caps**: `rstim shot_viewer` and the hosted WASM
  Shot Lab fully expand `REPEAT` blocks and enforce default limits (256 qubits,
  5,000 expanded operations, 5,000 noise events, 5,000 measurement results, and
  an estimated 100,000 SVG nodes).
- **Unconditioned baseline scope**: zeroing the `loss_flag` bits isolates the
  effect of loss conditioning within the same `envelope-matching` decoder and
  identical shot syndromes; it is not a cross-ecosystem comparison against
  external Python decoders.
