# rstim-vs-Stim Simulator Evidence

This showcase is the reviewer-facing map for the `rstim`-vs-Stim simulator
evidence family. It explains the checked workload, the statistical correctness
workflow, the selected-case speed workflow, and the limits on any claim made
from those artifacts.

## What This Shows

The workload is the Stim-style surface-code sample case
`stim-style-surface-sample-d11-r100-b1024`. Its canonical circuit input is the
checked Stim-generated `.stim` fixture introduced by issue
[#385](https://github.com/nzy1997/rust-qec/issues/385), not a circuit regenerated
by `rstim`. The full fixture is
[`benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim`](benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim).

The evidence has two independent tracks:

- statistical sample-correctness checks compare Stim and `rstim` observable
  rates on shared checked circuit text;
- speed evidence reruns only the selected simulator comparison case and then
  summarizes raw records into reviewer-readable shots/s and report-only
  `rstim`-vs-Stim ratios.

The older umbrella issue
[#38](https://github.com/nzy1997/rust-qec/issues/38) is historical context for the
surface-code benchmark direction. This page narrows that umbrella to the
recorded simulator workloads, commands, and environments below.

## Run It

Run the expanded steady-state precompiled sampling matrix (smoke tier) and
validate its summary and canonical provenance:

```sh
python3 -m benchmarks.rstim_vs_stim_simulator.run_compiled_steady --tier smoke --out /tmp/b1-smoke
python3 -m benchmarks.rstim_vs_stim_simulator.validate_evidence_bundles --bundle /tmp/b1-smoke
```

Run the full release-profile steady-state matrix (surface distances `d=5, 11,
17, 25`, BB144 `[[144, 12, 12]]`, batch scaling `10^3` / `10^5` / `10^6`, 1 vs
4 threads, and `sample` / `detect` / `sample-dem`):

```sh
python3 -m benchmarks.rstim_vs_stim_simulator.run_compiled_steady \
  --tier full \
  --profile release \
  --out /tmp/b1-full
python3 -m benchmarks.rstim_vs_stim_simulator.validate_evidence_bundles --bundle /tmp/b1-full
```

Validate the smoke fixture catalog:

```sh
python3 -m benchmarks.rstim_vs_stim_simulator.validate_cases benchmarks/rstim_vs_stim_simulator/cases.smoke.toml
```

Run the smoke correctness verifier:

```sh
python3 -m benchmarks.rstim_vs_stim_simulator.verify_correctness \
  --cases benchmarks/rstim_vs_stim_simulator/cases.smoke.toml \
  --shots 20000 \
  --out /tmp/rstim-vs-stim-correctness.json
```

Run the selected CLI speed case (cold-start appendix):

```sh
cargo run -p rstim --features cli --bin rstim -- perf run \
  --case stim-style-surface-sample-d11-r100-b1024 \
  --warmup-rounds 2 \
  --measure-rounds 11 \
  --out /tmp/rstim-vs-stim-speed.jsonl
```

Summarize and render the speed evidence:

```sh
cargo run -p rstim --features cli --bin rstim -- perf summarize \
  --in /tmp/rstim-vs-stim-speed.jsonl \
  --out /tmp/rstim-vs-stim-summary.json
cargo run -p rstim --features cli --bin rstim -- perf report \
  --in /tmp/rstim-vs-stim-summary.json \
  --out /tmp/rstim-vs-stim-report.md
```

## Expected Result

The catalog validation command exits 0 and confirms that the smoke manifest
matches the checked fixtures.

The correctness verifier prints `PASS correctness smoke` for the current smoke
suite and writes `/tmp/rstim-vs-stim-correctness.json`. That JSON records each
case, selected rates and pair correlations, tolerances, sample counts, tool
status, stderr, and failure reasons. A future `WARN` or `FAIL` result should be
read as correctness evidence for that run, not hidden as a documentation
failure.

The selected speed run writes `/tmp/rstim-vs-stim-speed.jsonl` with records for
only `stim-style-surface-sample-d11-r100-b1024`. Available variants include
`stim-cli`, `rstim-interpreted`, `rstim-compiled`, and
`rstim-interpreted-atom-loss`; failed or unavailable variants are represented
with explicit statuses such as `tool_failed`, `timed_out`, or
`missing_variant`.

The summary JSON reports `median_shots_per_second` for completed sample
variants. The Markdown report contains the selected case label, `shots/s`, and
the phrase `report-only Stim comparison`. If `rstim` is slower than Stim, Stim
is unavailable, or a result is incomplete, that is still evidence when the
status and environment are recorded plainly.

Checked historical #406 speed evidence remains at
[`benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json`](benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json)
with its companion report
[`benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md`](benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md).
That artifact records the earlier debug-profile selected-case gap and is kept
separate from later release-profile evidence.

Checked post-optimization release evidence is published separately as
[`benchmarks/rstim_vs_stim_simulator/results/release/summary.json`](benchmarks/rstim_vs_stim_simulator/results/release/summary.json),
[`benchmarks/rstim_vs_stim_simulator/results/release/report.md`](benchmarks/rstim_vs_stim_simulator/results/release/report.md),
and
[`benchmarks/rstim_vs_stim_simulator/results/release/environment.json`](benchmarks/rstim_vs_stim_simulator/results/release/environment.json).
This release-profile run records only
`stim-style-surface-sample-d11-r100-b1024` with 2 warmup rounds, 11 measured
rounds, and the environment metadata captured by the selected-case runner.
For its atom-loss variant, one depolarization event and two independent
per-atom loss events after each two-qubit gate all use
`p = 1 - 0.999^(1/3) ~= 0.0003334445062`, keeping the probability of at least
one error equal to `0.001`.

## Expanded Checked Evidence

### Correctness evidence

The checked correctness area combines the existing d11/r100 full-fixture
summary with eight source-grounded small-circuit distribution cases. The
recorded distribution run used 100,000 shots per case and seed 12345; all eight
catalogued cases and the checked d11/r100 summary record a passing status. This
is evidence for those cases, commands, seeds, and recorded tool versions only.

- [Full-fixture correctness summary](benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json)
- [Distribution summary](benchmarks/rstim_vs_stim_simulator/results/distributions/summary.json)
- [Expanded correctness rollup](benchmarks/rstim_vs_stim_simulator/results/distributions/expanded-correctness.json)
- [Expanded correctness report](benchmarks/rstim_vs_stim_simulator/results/distributions/report.md)

### Steady-state precompiled multi-scale matrix (headline)

The checked [multi-scale steady-state matrix](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/summary.json)
([report](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/report.md),
[canonical provenance](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/provenance.json))
measures steady-state precompiled throughput (`median_shots_per_second`,
excluding process startup and one-time compilation) on Apple M4 (`macOS`
arm64, `rstim 0.4.1`, `Stim 1.15.0`, `release` profile, 2 warmups, 5 measured
rounds, `b8` output, zero `not_recorded` provenance fields):

| Case | Family | `d` | `r` | Workload | Batch | Threads | `rstim` median (ms) | `rstim` shots/s | Stim median (ms) | Stim shots/s | `rstim` vs Stim |
| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `surface-d5-r5-sample-b1024-t1` | surface Z | 5 | 5 | `sample` | 1,024 | 1 | 0.196 | 5,215,602.0 | 0.175 | 5,865,371.4 | 0.89x |
| `surface-d11-r11-sample-b1024-t1` | surface Z | 11 | 11 | `sample` | 1,024 | 1 | 0.552 | 1,855,771.7 | 1.642 | 623,629.7 | 2.98x |
| `surface-d17-r17-sample-b1024-t1` | surface Z | 17 | 17 | `sample` | 1,024 | 1 | 1.867 | 548,620.4 | 6.096 | 167,980.1 | 3.27x |
| `surface-d25-r25-sample-b1024-t1` | surface Z | 25 | 25 | `sample` | 1,024 | 1 | 6.077 | 168,505.4 | 20.116 | 50,904.1 | 3.31x |
| `surface-d11-r100-sample-b1024-t1` | surface Z | 11 | 100 | `sample` | 1,024 | 1 | 4.115 | 248,838.1 | 13.998 | 73,154.8 | 3.40x |
| `bb144-r12-sample-b1024-t1` | BB144 Z | 12 | 12 | `sample` | 1,024 | 1 | 0.868 | 1,179,780.6 | 2.491 | 411,059.4 | 2.87x |
| `surface-d5-r5-sample-b100000-t1` | surface Z | 5 | 5 | `sample` | 100,000 | 1 | 5.140 | 19,456,354.4 | 16.211 | 6,168,476.6 | 3.15x |
| `surface-d5-r5-sample-b100000-t4` | surface Z | 5 | 5 | `sample` | 100,000 | 4 | 2.489 | 40,180,813.7 | 5.476 | 18,260,811.1 | 2.20x |
| `surface-d5-r5-sample-b1000000-t4` | surface Z | 5 | 5 | `sample` | 1,000,000 | 4 | 17.403 | 57,460,809.1 | 52.428 | 19,073,807.6 | 3.01x |
| `surface-d11-r11-sample-b100000-t1` | surface Z | 11 | 11 | `sample` | 100,000 | 1 | 48.312 | 2,069,882.7 | 163.887 | 610,177.4 | 3.39x |
| `surface-d11-r11-sample-b100000-t4` | surface Z | 11 | 11 | `sample` | 100,000 | 4 | 15.539 | 6,435,403.6 | 52.861 | 1,891,768.8 | 3.40x |
| `bb144-r12-sample-b100000-t4` | BB144 Z | 12 | 12 | `sample` | 100,000 | 4 | 27.402 | 3,649,324.2 | 75.113 | 1,331,322.3 | 2.74x |
| `surface-d11-r11-detect-b1024-t1` | surface Z | 11 | 11 | `detect` | 1,024 | 1 | 0.609 | 1,682,594.4 | 1.691 | 605,484.0 | 2.78x |
| `surface-d17-r17-detect-b1024-t1` | surface Z | 17 | 17 | `detect` | 1,024 | 1 | 2.257 | 453,599.3 | 6.367 | 160,817.7 | 2.82x |
| `bb144-r12-detect-b1024-t1` | BB144 Z | 12 | 12 | `detect` | 1,024 | 1 | 0.962 | 1,064,771.1 | 2.517 | 406,786.5 | 2.62x |
| `surface-d5-r5-sample-dem-b1024-t1` | surface Z | 5 | 5 | `sample-dem` | 1,024 | 1 | 0.066 | 15,447,044.1 | 0.296 | 3,463,847.8 | 4.46x |
| `surface-d11-r11-sample-dem-b1024-t1` | surface Z | 11 | 11 | `sample-dem` | 1,024 | 1 | 0.793 | 1,291,774.5 | 3.731 | 274,457.2 | 4.71x |
| `surface-d11-r11-sample-dem-b100000-t1` | surface Z | 11 | 11 | `sample-dem` | 100,000 | 1 | 17.104 | 5,846,457.8 | 156.510 | 638,935.1 | 9.15x |

**`sample_dem` optimization note:** The historical CLI `sample_dem` run was
8.11x slower than Stim because `DetectorErrorModel::try_sample_batch` in
[`rstim/src/dem.rs`](rstim/src/dem.rs) previously allocated a per-instruction
`Vec<u64>` and drew one `f64` per shot per error mechanism (`O(errors * shots)`).
Replacing that inner loop with sparse geometric-skip sampling directly into
target detector/observable bit-table rows (`p <= 0.05`) and a reusable dense
scratch buffer closed the gap completely, reaching 4.46x–9.15x higher
steady-state `sample_dem` throughput than Stim across the checked `d=5` and
`d=11` DEM fixtures.

### Release CLI cold-start speed evidence (appendix)

The following observations are scoped to the checked release-profile runs,
their recorded measurement counts, and their recorded environments:

| Case | Workload | `rstim` variant | `rstim` median wall time | Stim variant | Stim median wall time | Throughput | Case-scoped result |
|---|---:|---|---:|---|---:|---:|---|
| [`stim-style-surface-sample-d11-r100-b1024`](benchmarks/rstim_vs_stim_simulator/results/release/summary.json) | sample | `rstim-compiled` | 8.926 ms | `stim-cli` | 243.594 ms | 114,717 vs 4,204 shots/s | `rstim` recorded 27.29x faster |
| [`rep-sample-d13-r13`](benchmarks/rstim_vs_stim_simulator/results/release-repetition-sample/summary.json) | sample | `rstim-compiled` | 1.738 ms | `stim-cli` | 86.111 ms | 11.51M vs 232k shots/s | `rstim` recorded 49.6x faster |
| [`surface-detect-d13-r13`](benchmarks/rstim_vs_stim_simulator/results/release-surface-detect/summary.json) | detect | `rstim-compiled` | 34.339 ms | `stim-cli` | 266.172 ms | n/a | `rstim` recorded 7.75x faster |
| [`stim-style-surface-dem-sample-d11-r100-b1024`](benchmarks/rstim_vs_stim_simulator/results/release-dem-sample/summary.json) | sample_dem | `rstim-sample-dem` | 3,112.766 ms | `stim-sample-dem` | 383.724 ms | 329 vs 2,669 shots/s | `rstim` recorded 8.11x slower |

In the same refreshed surface-sample run, `rstim-interpreted-atom-loss` records
1,203.424 ms versus 10.567 ms for `rstim-interpreted`, a 113.88x wall-time
ratio for this fixture.

The separate [split precompile/sample/`b8` evidence](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/summary.json)
records one-time precompilation separately, then splits each call into the
implementation's sampling path and `b8` output step. The headline total excludes
both precompilation and pipe transport. Across 7 measured 1,024-shot calls after
2 warmups, total medians are 4.481 ms for `rstim` precompiled, 16.128 ms for
Stim precompiled, 7.529 ms for `rstim` interpreted, 16.815 ms for Stim direct,
and 4.266 ms for `rstim` precompiled with atom loss. In this recorded run
`rstim` is 3.60x faster in the precompiled pair. The atom-loss result is in the
same roughly 4 ms range as `rstim` precompiled; its small lead is within
run-to-run variation and is not treated as an atom-loss speedup claim. Stim
returns bit-packed samples directly, so its packing work is inside its sampling
phase; the total remains the cross-implementation comparison boundary.

Companion reports and environments are checked at
[`results/release/`](benchmarks/rstim_vs_stim_simulator/results/release/report.md),
[`results/release-repetition-sample/`](benchmarks/rstim_vs_stim_simulator/results/release-repetition-sample/report.md),
[`results/release-surface-detect/`](benchmarks/rstim_vs_stim_simulator/results/release-surface-detect/report.md),
and
[`results/release-dem-sample/`](benchmarks/rstim_vs_stim_simulator/results/release-dem-sample/report.md).
The split five-path call-level report and environment are checked under
[`results/compiled-steady-release/`](benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/report.md).

These relationships describe only the named cases under the captured release
profiles and environments. They are not timing thresholds or cross-machine
gates.

### Historical debug gap

Issue #406's debug-profile selected d11/r100 sample remains a historical gap
record. Its checked [speed summary](benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json)
and [speed report](benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md)
are kept separate from the correctness area and all release-profile cards.

## Code

Fixture catalog and canonical circuit input:

- [`benchmarks/rstim_vs_stim_simulator/README.md`](benchmarks/rstim_vs_stim_simulator/README.md)
- [`benchmarks/rstim_vs_stim_simulator/cases.smoke.toml`](benchmarks/rstim_vs_stim_simulator/cases.smoke.toml)
- [`benchmarks/rstim_vs_stim_simulator/cases.full.toml`](benchmarks/rstim_vs_stim_simulator/cases.full.toml)
- [`benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim`](benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim)
- [`benchmarks/rstim_vs_stim_simulator/validate_cases.py`](benchmarks/rstim_vs_stim_simulator/validate_cases.py)

Correctness evidence:

- [`benchmarks/rstim_vs_stim_simulator/verify_correctness.py`](benchmarks/rstim_vs_stim_simulator/verify_correctness.py)
- [`benchmarks/rstim_vs_stim_simulator/tests/test_verify_correctness.py`](benchmarks/rstim_vs_stim_simulator/tests/test_verify_correctness.py)
- [`rstim/tests/sample_correctness_contract.rs`](rstim/tests/sample_correctness_contract.rs)

Speed evidence:

- [`rstim/src/perf/cases.rs`](rstim/src/perf/cases.rs)
- [`rstim/src/perf/runner.rs`](rstim/src/perf/runner.rs)
- [`rstim/src/perf/summary.rs`](rstim/src/perf/summary.rs)
- [`rstim/tests/cli_perf.rs`](rstim/tests/cli_perf.rs)
- [`rstim/tests/perf_summary.rs`](rstim/tests/perf_summary.rs)
- [`rstim/tests/fixtures/perf/stim_style_sample_raw.jsonl`](rstim/tests/fixtures/perf/stim_style_sample_raw.jsonl)
- [`benchmarks/rstim_vs_stim_simulator/run_speed_case.py`](benchmarks/rstim_vs_stim_simulator/run_speed_case.py)
- [`benchmarks/rstim_vs_stim_simulator/results/release/summary.json`](benchmarks/rstim_vs_stim_simulator/results/release/summary.json)
- [`benchmarks/rstim_vs_stim_simulator/results/release/report.md`](benchmarks/rstim_vs_stim_simulator/results/release/report.md)
- [`benchmarks/rstim_vs_stim_simulator/results/release/environment.json`](benchmarks/rstim_vs_stim_simulator/results/release/environment.json)

Issue context:

- [`#38 Performance Benchmarks on Surface Codes`](https://github.com/nzy1997/rust-qec/issues/38)
- [`#385 Add a shared rstim-vs-Stim simulator fixture catalog`](https://github.com/nzy1997/rust-qec/issues/385)
- [`#386 Add a statistical sample-correctness verifier against Stim`](https://github.com/nzy1997/rust-qec/issues/386)
- [`#390 Report shots/s and rstim-vs-Stim ratios for sample speed evidence`](https://github.com/nzy1997/rust-qec/issues/390)

## Verification

Run the showcase checker:

```sh
python3 tools/check_showcase_docs.py docs/showcases/rstim-vs-stim-simulator.md
```

Expected result: the command exits 0, and this page links to the speed command
and correctness command.

Negative controls for this page:

- removing the `Limits` section must fail with `missing required section:
  Limits`;
- removing `python3 -m benchmarks.rstim_vs_stim_simulator.verify_correctness`
  must fail with `missing rstim-vs-Stim correctness command link`;
- removing `cargo run -p rstim --features cli --bin rstim -- perf run` must fail with
  `missing rstim-vs-Stim speed command link`.

Run the checker self-test for the negative-control fixtures:

```sh
python3 tools/check_showcase_docs.py --self-test
```

Validate the checked steady-state matrix bundle and portable evidence catalog:

```sh
python3 -m benchmarks.rstim_vs_stim_simulator.validate_evidence_bundles \
  --bundle benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release
python3 -m benchmarks.rstim_vs_stim_simulator.validate_evidence_bundles \
  --catalog benchmarks/rstim_vs_stim_simulator/evidence_bundles.toml
```

Negative controls for the matrix bundle validator:

- removing `cpu_model` or `dependency_versions.value.stim_version` from
  `provenance.json` exits non-zero and reports the missing required provenance
  field;
- mutating any `fixture_sha256` entry in `summary.json` exits non-zero and
  reports `fixture_sha256 mismatch`.

## Limits

Evidence applies to recorded workloads and recorded environments only. A local
run on another machine, toolchain, Stim installation, or thermal state can
produce different timings and availability statuses.

The smoke correctness command is a statistical wiring and evidence check. It
does not prove all possible circuits, seeds, detector paths, or simulator
features agree with Stim.

The selected speed command is report-only `rstim`-vs-Stim context. It does not
make broad `rstim` performance parity claims, and it does not turn a
cross-machine Stim ratio into a CI gate. The same-run `rstim`
compiled-vs-interpreted comparisons remain the gating candidate.

The canonical fixture is checked Stim-generated circuit text. This page does
not claim that an `rstim` generator reproduces Stim's generator output.

Slow, bad, failed, or incomplete benchmark output is still valid evidence when
the raw record, summary, report, and environment make that status visible. This
documentation should publish that status plainly instead of blocking on
optimization work.
