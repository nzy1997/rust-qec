# RustQEC

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/static/brand/rustqec-logo-dark.svg">
    <img src="site/static/brand/rustqec-logo.svg" width="200" alt="RustQEC: a copper surface-code patch with four boundary checks">
  </picture>
</p>

[![CI](https://github.com/nzy1997/rust-qec/actions/workflows/ci.yml/badge.svg)](https://github.com/nzy1997/rust-qec/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/nzy1997/rust-qec/branch/master/graph/badge.svg)](https://codecov.io/gh/nzy1997/rust-qec)

RustQEC is a Rust workspace for quantum error correction. It brings together
the `rstim` Stim-like circuit simulator and CLI (`v0.4.1+`),
code-construction tools, decoder experiments, and reproducible benchmark
evidence.

> **Try RustQEC in your browser (zero install):** Open the hosted
> [WASM Shot Lab](https://nzy1997.github.io/rust-qec/interactive/) to step
> through a live detector circuit, or use the
> [local-file Shot Lab](https://nzy1997.github.io/rust-qec/interactive/local/)
> to load and debug any `.stim` file entirely in WebAssembly with no Rust
> toolchain required.

## Benchmarked Documentation Site

The [benchmarked documentation site](https://nzy1997.github.io/rust-qec/)
is the broad repository reference: workspace walkthroughs, benchmark evidence,
checked results, methodology and claims limits, plus the QP101 schema browser
and gallery that used to be the whole Pages surface.

Build and check the same Pages tree locally:

```sh
make build-site
python3 tools/check_site_build.py _site
```

Generated evidence bundles, documentation test reports and other large site
artifacts live in the companion [`rust-qec-docs`](https://github.com/nzy1997/rust-qec-docs)
repository. `make build-site` and the evidence workflow fetch the pinned
artifact revision automatically; use `make fetch-doc-artifacts` when running
those checks directly.

The site follows `master` and documents the `v0.4.1+` unified `rstim` CLI.
`make build-site` stages the canonical QP101 and support contracts into ignored
`site/generated/` before Zola renders them. Edit `rstim/doc/QP101-ZY.md` or
`docs/support-compatibility.md` to update those pages; do not edit the
generated copies.

## 5-Benchmark Summary

Every headline figure below is backed by a checked-in artifact in this
repository or an entry in [`site/benchmark-site.json`](site/benchmark-site.json).
Numbers are single-host release measurements for the named workloads and
recorded environments — not universal cross-machine speedups or rankings.

| Track | Workload & Comparison | Status | Recorded Result | Provenance & Artifacts |
| --- | --- | --- | --- | --- |
| **B1** | **Circuit & DEM sampling** (`rstim` vs. Stim, precompiled steady-state, surface `d=5..25` & `BB144`, `10^3..10^6` shots, 1 & 4 threads, `sample` / `detect` / `sample-dem`) | Checked (`v0.4.1`, Apple M4) | `2.62×–3.40×` higher throughput on `d=11..25` & `BB144` (`0.89×` on `d=5, b=1024, t=1`; `2.20×–3.01×` on `d=5, 10^5–10^6` shots), `4.46×–9.15×` on `sample-dem`, up to `57.5M shots/s` (`d=5, b=10^6, t=4`) | [`report.md`](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/report.md), [`provenance.json`](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/provenance.json) ([#1361](https://github.com/nzy1997/rust-qec/issues/1361)) |
| **B2** | **Surface-code MWPM decoding** (`rmatching` vs. PyMatching, rotated memory-X `d=3,5,7`, `p=0.002..0.01`, shared syndrome pools) | Checked (`v0.4.1`, Apple M4) | Identical LER on all 9 points (Fisher exact `p = 1.0000`); `0.123–9.990 µs/shot` (`100K–8.15M shots/s`) vs. PyMatching `0.173–5.999 µs/shot` (`167K–5.79M shots/s`) | [`summary.md`](benchmarks/surface_decoder_compare/results/mwpm-full/summary.md), [`provenance.json`](benchmarks/surface_decoder_compare/results/mwpm-full/provenance.json) ([#1362](https://github.com/nzy1997/rust-qec/issues/1362)) |
| **B3** | **qLDPC / BB circuit-level BP-OSD** (`rbposd` vs. `ldpc/bposd`, `BB72` & `BB144`, `p=0.003..0.006`) | Partial (checked paired run; full Bravyi curve open in [#110](https://github.com/nzy1997/rust-qec/issues/110)) | Matching LER across all 8 points; decode time `63.0–129.8 s` vs. `72.4–142.8 s` (`BB72`) and `774–4,797 s` vs. `780–5,195 s` (`BB144`) | [`summary.md`](benchmarks/bb_circuit_bposd_compare/results/full/summary.md), [`reference_gap_report.md`](benchmarks/bb_circuit_bposd_compare/results/full/reference_gap_report.md) ([#110](https://github.com/nzy1997/rust-qec/issues/110)) |
| **B4** | **Atom-loss & delayed-erasure simulation + decoding** (`rstim` / `renvelope`, Mid-SWAP `d=3..7` & dual-rail `d=3`) | Checked (`v0.4.1`, Apple M4) | Sampling overhead vs. Pauli-only `1.11×–1.26×` (Mid-SWAP) and `1.04×` (dual-rail); conditioned `envelope-matching-offline` cuts `d=5, p=0.01` LER from `5.20%` (`pymatching-fixed`) to `0.78%` (`6.7×` lower) at `9.3K–365K shots/s` | [`summary.md`](benchmarks/atom_loss/results/erasure-track/summary.md), [`provenance.json`](benchmarks/atom_loss/results/erasure-track/provenance.json) ([#1363](https://github.com/nzy1997/rust-qec/issues/1363)) |
| **B5** | **Near-Clifford & full-T cultivation** (`rstim` / `rmagna` vs. Magna, Clifft, SymFT) | Partial / pending ([#794](https://github.com/nzy1997/rust-qec/issues/794), [#1345](https://github.com/nzy1997/rust-qec/issues/1345), [#601](https://github.com/nzy1997/rust-qec/issues/601)) | Matched full-T cultivation (`p=0.001`, Apple M4): `rmagna` `1.31×–6.99×` faster total time than Magna (`Color`/`RP2` `d=3,5`); frozen near-Clifford 1-shot `1.10×–3.97×` vs. Clifft/SymFT (slower at 64/1,024 shots). Large-scale & multi-platform bundle open. | [Simulation benchmarks](https://nzy1997.github.io/rust-qec/benchmarks/simulation/#magna-cultivation-results), [`benchmarks/magna_reproduction/README.md`](benchmarks/magna_reproduction/README.md) |

## Role-Based Use-Case Index

Pick the end-to-end runnable walkthrough that matches your workflow:

| If you are… | Start here | What you run |
| --- | --- | --- |
| **Migrating from Stim + Sinter + PyMatching** | [Surface-Code Threshold Workflow](docs/showcases/surface-code-threshold-workflow.md) | Generate rotated surface-code circuits, decompose DEMs, decode with `rmatching`, plot threshold curves, and map Stim/Sinter/PyMatching APIs to RustQEC |
| **Modeling neutral-atom loss or delayed erasures** | [Atom-Loss & Delayed-Erasure Debugging](docs/showcases/atom-loss-erasure-debugging.md) | Simulate `LOSS` / `ML` circuits, compare conditioned `envelope-matching` vs. unconditioned decoding, and inspect Private/Public SVGs or WASM Shot Lab |
| **Designing qLDPC / bivariate-bicycle codes** | [qLDPC / BB Code & BP-OSD Workflow](docs/showcases/qldpc-bb-bposd-workflow.md) | Construct a BB CSS code with `qec-code`, prove exact distance via HiGHS (`qec-ilp-core`), generate a noisy memory circuit, and decode with `rbposd` |
| **Simulating non-Clifford / OpenQASM 2.0 circuits** | [Near-Clifford & OpenQASM 2.0 Workflow](docs/showcases/near-clifford-qasm2-workflow.md) | Import QASM2 with `T` gates, sample with `--backend near-clifford`, verify analytic interference probabilities, round-trip export, and run `rmagna` reductions |
| **Training or evaluating ML / neural QEC decoders** | [ML Decoder Dataset & `rsinter replay`](docs/showcases/ml-decoder-dataset-and-replay.md) | Generate aligned `b8` detector/observable datasets, load them in Python (PyTorch/JAX-ready), export predictions, and score against `rmatching` via `rsinter replay` |
| **Embedding QEC simulation/decoding in Rust** | [Pure-Rust Parallel Library Pipeline](docs/showcases/rust-library-parallel-pipeline.md) | Depend directly on `rstim` (`default-features = false`) and `rmatching` for zero-Python multi-threaded sampling and MWPM decoding |

Browse [`docs/showcases/README.md`](docs/showcases/README.md) for all showcase
categories, visual highlights, and verification contracts.

## What You Can Do

With RustQEC you can:

- [Import, sample and export OpenQASM 2.0 circuits](rstim/doc/qasm2.md),
  with checked register layouts, measurement/reset and classical feedback.

- [Trace a circuit through stats, detector events, detector-error-model
  extraction, and DEM sampling](docs/showcases/rstim-cli-dem-pipeline.md).
- [Render circuit diagrams as SVG, including seeded atom-loss sample-shot
  overlays](docs/showcases/rstim-render-svg-atom-loss.md).
- [Construct CSS code matrices and run small exact-distance
  checks](docs/showcases/qec-code-css-construction.md).
- [Inspect benchmark and reproduction evidence, including the checked-in
  surface-code decoder comparison plot](docs/showcases/benchmark-evidence.md).
- [Browse the full showcase index](docs/showcases/README.md) for runnable
  workflow categories and verification commands.

## Workspace Map

| Path | Role |
| --- | --- |
| `rstim/` | Simulator crate and unified `rstim` CLI for circuit parsing, sampling, DEM extraction, SVG rendering, dataset tools, decoding, and QP101 export |
| `rstim/doc/` | Simulator getting-started guide, CLI reference, QP101 notes, and parity documentation |
| `docs/showcases/` | Stable index for runnable workspace showcases |
| `rsinter/` | Parallel collection and benchmark harness for decoder experiments |
| `rmatching/` | Rust MWPM decoder for detector-error-model workflows |
| `renvelope/` | Reference decoders for explicit atom-loss Pauli envelopes (exact MLE and matching) |
| `rbposd/`, `rilpqec/` | Additional decoder components used by benchmark and comparison flows |
| `qec-code/`, `qec-ilp-core/` | Code construction helpers and ILP-backed checks |
| `benchmarks/surface_decoder_compare/` | Cross-decoder comparison harness and benchmark artifacts |
| `qp101-viz/` | Optional legacy/prototype Typst renderer and committed QP101 fixtures |

## Quick Start (`v0.4.1+` Unified CLI)

Starting with the `v0.4.1` release line, RustQEC ships a single unified `rstim`
executable that covers circuit generation, simulation, DEM extraction, decoding,
SVG rendering, QP101 export, and structured automation contracts. With Rust and
Cargo installed, install from the repository root:

```sh
cargo install --locked --path rstim --force
rstim --version
```

Create a circuit and inspect its detector output:

```sh
cat > pipeline.stim <<'STIM'
R 0
X_ERROR(1) 0
M 0
DETECTOR rec[-1]
OBSERVABLE_INCLUDE(0) rec[-1]
STIM
rstim circuit stats --format json --in pipeline.stim
rstim circuit detect --in pipeline.stim --shots 1 --out-format dets --append-observables --out events.dets
rstim circuit dem --in pipeline.stim --out pipeline.dem
cat events.dets pipeline.dem
```

The last two outputs are `shot D0 L0` and `error(1) D0 L0`. The same `rstim`
executable also supports `render_svg`, `surface-code-ler`, and `decode`, and
`rstim capabilities --format json` lists the structured command contract.

Optional [OpenQASM 2 conversion](rstim/doc/qasm2.md) supports checked import/export,
ordered measurement/reset, Pauli feedback, and explicit near-Clifford execution.
Enable it when installing:

```sh
cargo install --locked --path rstim --features qasm --force
rstim circuit import-qasm --in input.qasm --out program.qasm2.json --backend near-clifford
rstim circuit export-qasm --in program.qasm2.json --in-format qasm2-json --out output.qasm
```

Keep `program.qasm2.json` for register names, overwritten classical bits and
subsequent sampling. The [runnable QASM tutorial](rstim/doc/qasm2.md#first-qasm-round-trip)
shows both result views, backend selection and the supported export subset.

Want to explore circuits before installing Cargo? Launch the zero-install
[WASM Shot Lab](https://nzy1997.github.io/rust-qec/interactive/) or open a local
`.stim` file in the [browser local-file viewer](https://nzy1997.github.io/rust-qec/interactive/local/).

### Rust library users

For direct library integration, see the [independent consumer example](examples/rust-consumer/README.md).
The [crate guide](docs/crates-io.md) explains package boundaries, features, and
registry publication checks.

## Build From Source

RustQEC supports native source builds on these tested environments:

| Operating system | Native target | Rust toolchains |
| --- | --- | --- |
| Ubuntu 24.04 x86_64 | `x86_64-unknown-linux-gnu` | 1.88.0 (MSRV), stable |
| macOS 15 on Apple silicon | `aarch64-apple-darwin` | 1.88.0 (MSRV), stable |

Install the full-workspace native build prerequisites on Ubuntu 24.04:

```sh
sudo apt-get update
sudo apt-get install -y build-essential clang cmake libclang-dev pkg-config libfontconfig1-dev python3-venv
```

On macOS 15, install the Xcode Command Line Tools and the Homebrew packages:

```sh
xcode-select --install
brew install cmake fontconfig pkg-config python
```

Install Rust 1.88.0 with [rustup](https://rustup.rs/) for the minimum-version
configuration, or select the current stable toolchain:

```sh
rustup toolchain install 1.88.0 --profile minimal
rustup default 1.88.0
```

These prerequisites cover the full workspace feature selection, including the HiGHS-backed
ILP crates and `rsinter` plotting. A smaller `rsinter` build avoids both HiGHS
and plotting (as well as the other optional decoder runners):

```sh
cargo build --locked -p rsinter --no-default-features --features rbposd-runner
```

The complete test suite also invokes Stim through Python. Install it in an
isolated environment before running `make test`:

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install stim
```

The support promise is limited to the two native targets above. Windows and
other operating-system, architecture, and toolchain combinations are not part
of the validated matrix.

```sh
git clone https://github.com/nzy1997/rust-qec.git
cd rust-qec
cargo build --locked --workspace --features rstim/cli,rstim/codegen-css,rstim/shot-viewer,qec-code/cli,rstim/ilp,rsinter/full,rstim/benchmark-tools
```

Inspect a small circuit through the unified CLI:

```sh
printf 'H 0\nM 0\nDETECTOR rec[-1]\n' | \
  cargo run -p rstim --bin rstim -- circuit stats --format json
```

Discover the currently implemented automation contract:

```sh
cargo run -p rstim --bin rstim -- capabilities --format json
```

Automation clients can request structured errors independently of successful
output formatting by adding `--error-format json`. Capability discovery lists
the concrete argv path, supported arguments, error codes, and exit codes.

The existing crate-specific CLIs remain available. For example, the same
circuit can be inspected with `rstim stats`:

```sh
printf 'H 0\nM 0\nDETECTOR rec[-1]\n' | cargo run -p rstim --features cli --bin rstim -- stats
```

Run the Rust test suite:

```sh
make test
```

After a native-support workflow completes, validate its four jobs, compiler
identities, uploaded CLI evidence, and the checked-out package metadata with:

```sh
python3 tools/check_native_support_matrix.py --repo-root . --run-id RUN_ID
```

## Support And Compatibility

The [support and compatibility contract](docs/support-compatibility.md) states
the current supported boundaries, pre-1.0 compatibility policy, and known
exclusions for this release line.

## Primary Next Steps

- [Showcase index](docs/showcases/README.md): runnable workflow categories and
  the template used for future examples, including
  [rstim CLI DEM Pipeline](docs/showcases/rstim-cli-dem-pipeline.md),
  [rstim Render SVG Atom-Loss](docs/showcases/rstim-render-svg-atom-loss.md),
  [QEC-Code CSS Construction](docs/showcases/qec-code-css-construction.md), and
  [Benchmark Evidence](docs/showcases/benchmark-evidence.md).
- [Getting started with `rstim`](rstim/doc/getting_started.md): simulator and
  Rust API orientation.
- [`rstim` CLI reference](rstim/doc/cli.md): `stats`, `sample`, `detect`,
  `analyze_errors`, `render_svg`, `export_json`, and related commands.
- [OpenQASM 2.0 conversion](rstim/doc/qasm2.md): semantic import/export,
  near-Clifford execution, classical output views and supported-profile checks.
- [Local neural-decoder training data](rstim/doc/training-data.md): aligned
  detector/observable `b8` streams plus versioned per-shot simulator traces.
- [`rmatching` decoder docs](rmatching/README.md): MWPM decoder entry point for
  detector-error-model workflows.
- [`rsinter replay`](docs/rsinter-replay.md): decode frozen `.dem` plus b8
  detector rows into b8 predictions and a reproducibility report.
- [Surface decoder benchmark docs](benchmarks/surface_decoder_compare/README.md):
  benchmark setup, smoke commands, and generated artifacts.

## CLI And Visualization Notes

The CLI reads from `--in <path>` or stdin and writes to `--out <path>` or
stdout for most commands. For static circuit diagrams, prefer:

```sh
rstim render_svg --in circuit.stim --out circuit.svg
```

For an interactive single-shot view that can resample the fixed circuit, change
the realized outcome of existing noise instructions, and export SVG/PDF, run:

```sh
rstim shot_viewer
```

The hosted [Shot Lab](https://nzy1997.github.io/rust-qec/interactive/) shows one
repository-configured circuit. Its
[local-file entry](https://nzy1997.github.io/rust-qec/interactive/local/) starts
blank and processes a selected `.stim` file entirely in WebAssembly.

Use `export_json` when you need QP101 structured data for downstream tools,
fixtures, or the optional `qp101-viz` workflow:

```sh
rstim export_json --in circuit.stim --out circuit.json
```

Benchmark smoke runs are documented in
[`benchmarks/surface_decoder_compare/README.md`](benchmarks/surface_decoder_compare/README.md);
the README intentionally leaves algorithm details and benchmark implementation
notes to those dedicated docs.

## License

All tracked content in this repository, including the Rust workspace crates and
`qp101-viz`, is licensed under Apache-2.0. See [LICENSE](LICENSE) for the full
license text. Ignored or untracked drafts are outside this repository license
declaration.

Portions of `rstim` compatibility tests are adapted from
[Stim](https://github.com/quantumlib/Stim), and `rmatching` is ported from
[PyMatching](https://github.com/oscarhiggott/PyMatching). Both upstream projects
are Apache-2.0, and existing source-level provenance comments are preserved.
