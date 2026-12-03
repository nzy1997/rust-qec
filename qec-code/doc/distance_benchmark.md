# CSS code distance benchmark

This benchmark compares `tropidist`, `qec-code` random-window search, and
`qec-code` exact ILP with HiGHS. It covers Steane, rotated surface, square-lattice
toric, triangular 6.6.6 color, and bivariate bicycle (BB) codes. The five BB
inputs match the paper's benchmark matrices row for row. All three methods use
the same `Hx` and `Hz` for each case. [Paper](https://arxiv.org/abs/2611.08247)
· [MIT-licensed `tropidist` source and data](https://github.com/Fanerst/tropidist/tree/1b33fa5607d816eb11a340793e6b493adbdc0ffd)

### Results

`tropidist` certified both CSS sectors in all 12 cases. Random-window found a
witness at the certified minimum weight in all 36 runs. HiGHS certified the
seven non-BB cases within its 30-second limit. All five BB runs reached the
limit with a feasible witness, and the BB108 witness had weight 12 for a code
with exact distance 10.

| CSS code | Data and logical qubits `(n, k)` | `tropidist` exact `dX / dZ`, time | Random-window upper bound, hits, time | HiGHS result, time |
| --- | ---: | --- | --- | --- |
| Steane | 7, 1 | 3 / 3, 0.186 s | ≤3, 3/3, 0.003 s | exact 3, 0.023 s |
| Rotated surface d=5 | 25, 1 | 5 / 5, 0.198 s | ≤5, 3/3, 0.005 s | exact 5, 0.039 s |
| Rotated surface d=9 | 81, 1 | 9 / 9, 0.183 s | ≤9, 3/3, 0.020 s | exact 9, 1.615 s |
| Toric d=5 | 50, 2 | 5 / 5, 0.183 s | ≤5, 3/3, 0.010 s | exact 5, 1.821 s |
| Toric d=9 | 162, 2 | 9 / 9, 0.207 s | ≤9, 3/3, 0.067 s | exact 9, 14.849 s |
| 6.6.6 color d=5 | 19, 1 | 5 / 5, 0.181 s | ≤5, 3/3, 0.004 s | exact 5, 0.219 s |
| 6.6.6 color d=9 | 61, 1 | 9 / 9, 0.189 s | ≤9, 3/3, 0.013 s | exact 9, 9.461 s |
| BB72 | 72, 12 | 6 / 6, 0.198 s | ≤6, 3/3, 0.019 s | ≤6 at limit |
| BB90 | 90, 8 | 10 / 10, 0.200 s | ≤10, 3/3, 0.030 s | ≤10 at limit |
| BB108 | 108, 8 | 10 / 10, 0.213 s | ≤10, 3/3, 0.041 s | ≤12 at limit |
| BB144 (gross) | 144, 12 | 12 / 12, 0.252 s | ≤12, 3/3, 0.071 s | ≤12 at limit |
| BB288 (two-gross) | 288, 12 | 18 / 18, 1.909 s | ≤18, 3/3, 0.379 s | ≤18 at limit |

### Method

- `tropidist` runs the authors' `dp=2` adapter on both CSS sectors, with a
  30-second limit per sector. It uses the paper's verified translations for
  the BB cases. The table reports the median combined wall time of three X/Z
  pairs after one warm-up pair.
- Random-window runs the release `qec-code` through the repository's benchmark
  runner. Each seed (`7`, `11`, `17`) gets 500 iterations and one restart with no
  early-stop target. The table reports the best witness weight, the number of
  seeds that reached the certified minimum, and the median wall time.
- HiGHS runs once per case with one thread, a 30-second solver limit, and zero
  MIP gap. If it reaches the time limit, a feasible witness gives an upper
  bound. An exact result requires the solver to prove optimality.

The December 3, 2026 run used an Apple M4 with macOS 27.0.1, Python 3.12.13,
and release `qec-code` built from `3b1057821f569fa568054a74b3c3d15a586c0177`.
Both exact backends ran with one thread. Wall times include process startup and exclude
building the Rust binary and exporting the matrices. The runner checks reported
witness weights, zero syndrome and nontrivial logical action against the input
matrices. These measurements cover CSS code distance on one host and the listed
instances.

### Reproduce

Run from the repository root with Python 3.12, Rust, CMake, Clang/libclang, and a
C/C++ toolchain.
Use a fresh checkout and output directory for each run.

```sh
cargo build --locked --release -p qec-code --features cli,distance-ilp-highs
git clone https://github.com/Fanerst/tropidist.git benchmarks/out/tropidist
git -C benchmarks/out/tropidist checkout --detach 1b33fa5607d816eb11a340793e6b493adbdc0ffd
python3.12 -m venv benchmarks/out/tropidist-venv
benchmarks/out/tropidist-venv/bin/python -m pip install 'numpy==2.5.5' 'stim==1.16.0'
benchmarks/out/tropidist-venv/bin/python -m benchmarks.qec_code_random_window.compare_tropidist \
  --tropidist benchmarks/out/tropidist --out benchmarks/out/tropidist-comparison
```

The output directory contains `comparison.csv`, per-seed `random-window.jsonl`,
exact-solver commands and process timing in `runs.jsonl`, and the check
matrices and `tropidist` certificates for each case.
Each `X/` or `Z/` directory contains `qubit-map.json`, indexed by the reduced
column numbers in the certificates. Its values are zero-based qubit indices in
the original check matrices. The runner uses this map to verify each returned
`tropidist` witness against those matrices.
