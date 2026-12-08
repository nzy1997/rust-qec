# BB144 Circuit-Level BP-OSD Reproduction Evidence

This note records the fixed-budget BB144 comparison requested in issue #110
and the earlier lower-budget checks from issue #123.

## Fixed 50,000-trial benchmark

This benchmark addresses [#110](https://github.com/nzy1997/rust-qec/issues/110)
for the `[[144,12,12]]` code at `p = 0.003` with 12 noisy syndrome cycles and
two final noiseless cycles. Both implementations use parallel minimum-sum BP,
10,000 maximum iterations, the LDPC `osd_cs` combination sweep of order 7,
and the adaptive min-sum scale selected by the upstream factor of 0. A trial
fails if the decoded residual logical Pauli is non-identity.

Each implementation ran 50 shards of 1,000 trials using independent seeds
with fixed trial counts. The Rust and Python runs sampled their own noisy
circuits. The [per-shard counts][shards] record the seed and failures for each
shard. The confidence intervals use the 95% Wilson score interval for each
rate and the 95% Newcombe score interval for the difference between
independent rates.

| Implementation | Trials | Logical failures | Per-trial failure rate | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Rust | 50,000 | 215 | 0.430% | 0.376% to 0.491% |
| Bravyi reference | 50,000 | 163 | 0.326% | 0.280% to 0.380% |

The estimated Rust-minus-Bravyi difference is +0.104 percentage points,
with a 95% interval of +0.028 to +0.181 percentage points.
The interval excludes zero for these independent runs. The cause of the
fixed-budget difference remains open.

Both runs used Ubuntu 22.04 under WSL2 on x86-64. Rust was built in release
mode with Rust 1.93.1 from commit
[`c4593a9365e1d649f3148e1a3cb7b91c837cdd81`][rust]. The Bravyi reference used
commit [`fa77e3333d3ec44c79d8f914dd24c040d1da471b`][bravyi], Python 3.10.12,
NumPy 1.26.4, SciPy 1.13.1, `ldpc` 2.4.1 and `bposd` 2.1. The upstream
model was generated with its `decoder_setup.py`. The wrapper sets the shard
trial count and seeds NumPy before executing `decoder_run.py`.

The prepared Bravyi model has SHA-256
`ad132356d2d732860d501ce6520a63328eed527a2fc871d1daf8a5f61ea36c93`.
An additional 100-trial run at seed `2026120899` produced identical
cumulative failure counts on Ubuntu x86-64 and macOS ARM64.

The syndrome matrices have 1,008 rows and 8,857 X-fault columns or 8,785
Z-fault columns in each implementation. We compared the Rust
`--json-model-audit` export and the prepared upstream matrices. After
excluding the all-zero augmented column, the detector supports and grouped
channel weights match as multisets in each basis. A GF(2) map fitted on
uniquely matched columns keeps the syndrome fixed and has rank 12 on the
logical coordinates. It aligns all 8,856 X-fault and 8,784 Z-fault nonzero
augmented columns, including their logical rows and weights. The all-zero
column has grouped weight 1.3824 upstream and is capped at `1 - 1e-15` in
Rust. Both forms of the column contribute zero to syndrome and logical
output. Each campaign used its native model.

A paired diagnostic reused 4,000 Rust shots from seeds `2026128000` through
`2026128003`.
Replaying their syndromes and mapped logicals through the pinned Bravyi
model gave 12 failures in common, 0 Rust-only failures,
and 0 Bravyi-only failures. This diagnostic shares the sampled
circuits and is separate from the two independent 50,000-trial runs.

### Reproduce the fixed trials

From the workspace root, clone the pinned reference and prepare its data once.
Use Rustup with the Rust 1.93.1 toolchain and a project-local Python 3.10
environment. Set the BLAS and OpenMP thread limits before running the setup
and shards.

```sh
mkdir -p drafts
rust_checkout="$PWD/drafts/bb144-rust"
git worktree add --detach "$rust_checkout" c4593a9365e1d649f3148e1a3cb7b91c837cdd81
(cd "$rust_checkout" && cargo +1.93.1 build --locked --release -p rsinter --features rbposd-runner --bin rsinter)
rust_binary="$rust_checkout/target/release/rsinter"
python3.10 -m venv drafts/bb144-python
python="$PWD/drafts/bb144-python/bin/python"
"$python" -m pip install numpy==1.26.4 scipy==1.13.1 ldpc==2.4.1 bposd==2.1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 OMP_NUM_THREADS=1

git clone https://github.com/sbravyi/BivariateBicycleCodes.git drafts/bravyi-bb144
git -C drafts/bravyi-bb144 checkout --detach fa77e3333d3ec44c79d8f914dd24c040d1da471b
mkdir drafts/bravyi-bb144/TMP
(cd drafts/bravyi-bb144 && "$python" decoder_setup.py)
```

For shard indices `0` through `49`, use `2026128000 + shard` for Rust and
`2026129000 + shard` for the reference. Here are the commands for shard zero.
Sum the fourth field and verify that the third field sums to 50,000 for each
implementation. Independent shards may run in parallel.

```sh
"$rust_binary" bb-circuit-bposd-memory \
  --code-id bb144 --physical-error-rate 0.003 --num-cycles 12 \
  --num-trials 1000 --seed 2026128000 --max-bp-iterations 10000 \
  --osd-order 7 --osd-method osd_cs
"$python" -m benchmarks.bb_circuit_bposd_compare.run_bravyi_reference_shard \
  drafts/bravyi-bb144 drafts/bb144-reference-0 1000 2026129000
cat drafts/bb144-reference-0/CODE_144_12_12/result
```

A single-process Rust run can use `--num-trials 50000` with one explicit seed.
The result table uses the 50 seeds listed above.

### Reproduce the native-model audit and paired diagnostic

Use the prepared reference model and build the audit binary from the current
checkout. The fixed trials above use the archived binary. The replay export
with the current binary also reports the effective Rust OSD method. The audit
checks each native decoder matrix against the detector rows of its augmented
matrix, checks the shard models and requires LDPC OSD-CS order 7 before
decoding. The four shards give 9, 2, 1 and 0 common failures, with zero
disagreements.

```bash
CARGO_TARGET_DIR="$PWD/drafts/bb144-audit-target" cargo +1.93.1 build --locked --release \
  -p rsinter --features rbposd-runner --bin rsinter
replay_binary="$PWD/drafts/bb144-audit-target/release/rsinter"
bb_args=(bb-circuit-bposd-memory --code-id bb144 --physical-error-rate 0.003
         --num-cycles 12 --max-bp-iterations 10000 --osd-order 7 --osd-method osd_cs)
"$replay_binary" "${bb_args[@]}" --json-model-audit > drafts/bb144-rust-model.json
for shard in 0 1 2 3; do
  "$replay_binary" "${bb_args[@]}" --num-trials 1000 --seed "$((2026128000 + shard))" \
    --json-compare-case > "drafts/bb144-rust-shard-$shard.json"
done
"$python" -m benchmarks.bb_circuit_bposd_compare.audit_fixed_bb144_reference \
  drafts/bravyi-bb144/TMP/mydata_144_12_p_0.003_cycles_12 \
  drafts/bb144-rust-model.json drafts/bb144-rust-shard-{0,1,2,3}.json
```

[shards]: ../benchmarks/bb_circuit_bposd_compare/results/fixed_bb144/shards.csv
[rust]: https://github.com/nzy1997/rust-qec/tree/c4593a9365e1d649f3148e1a3cb7b91c837cdd81
[bravyi]: https://github.com/sbravyi/BivariateBicycleCodes/tree/fa77e3333d3ec44c79d8f914dd24c040d1da471b

## Reference Targets

- `docs/figures/bb144_reference/small_ldpc.png` is the small LDPC family
  target. For this issue, it contributes the red [[144,12,12]] LDPC curve in
  the log-log plot of logical error rate `p_L` versus physical error rate `p`.
- `docs/figures/bb144_reference/ldpc_vs_surface.png` is the LDPC versus
  surface-code target. For this issue, it contributes the red-diamond LDPC
  [[144,12,12]] curve. This note does not claim agreement with the plotted
  surface-code curves because those comparison runs were not reproduced here.

The first target point for both figures is the BB144 default
`p = 0.003`, `num_cycles = 12`, `num_trials = 50_000`. The plotted rates are
per cycle. The fixed comparison above reports per-trial rates.

## Historical lower-budget check

The full 50,000-trial run was too expensive for this Agent Desk worker. The
issue's 100-trial reviewer command was also too expensive here: a dev-profile
attempt ran for 495s without producing a result, and a release-profile attempt
ran for 403s without producing a result. I therefore recorded the stricter
default-parameter smoke point below with the same `p`, cycle count, BP
iteration limit, and OSD order, but with `num_trials = 5`. This historical
command uses the CLI’s default OSD selection. The fixed comparison passes
`--osd-method osd_cs` explicitly.

```bash
cargo run -p rsinter --features rbposd-runner --offline -- bb-circuit-bposd-memory \
  --physical-error-rate 0.003 \
  --num-cycles 12 \
  --num-trials 5 \
  --seed 12345 \
  --max-bp-iterations 10000 \
  --osd-order 7
```

Observed stdout:

```text
0.003	12	5	0
```

Random seed policy: this checked evidence uses `--seed 12345` so the smoke
sample is reproducible. Omitting `--seed` keeps the CLI's entropy-seeded
behavior, matching the upstream script's unseeded Monte Carlo policy.

### Interpretation of the lower-budget check

The observed lower-budget failure fraction is `0 / 5 = 0`. For a binomial
logical-failure count, 0 failures in 5 trials has a 95% one-sided Clopper-Pearson upper bound of approximately `0.451`. That interval is far too wide to estimate
the BB144 logical error rate shown in the reference figures.

This lower-budget point is therefore implementation smoke evidence: it checks
that the merged circuit-level path accepts the upstream default physical error
rate, cycle count, BP iteration count, and OSD order, runs with an explicit
seed, and emits the expected four-column result line. It does not claim statistical agreement with the upstream 50,000-trial Monte Carlo point.

Relative to `small_ldpc.png`, the smoke result exercises the same BB144 red
[[144,12,12]] LDPC curve point at `p = 0.003`, but it is not precise enough to
place a new marker on that curve. Relative to `ldpc_vs_surface.png`, it
exercises the same red-diamond LDPC [[144,12,12]] curve point, and it makes no
claim about the surface-code curves.

## Smaller Local Sanity Check

For a quick CI or local sanity check that exercises the same CLI path without
the default decoder budget, run:

```bash
cargo run -p rsinter --features rbposd-runner -- bb-circuit-bposd-memory \
  --physical-error-rate 0.003 \
  --num-cycles 12 \
  --num-trials 1 \
  --seed 12345 \
  --max-bp-iterations 10 \
  --osd-order 0
```

This command is an implementation check only. It changes decoder parameters
and is not a reproduction point.

## Negative Control

Invalid physical error rates are rejected before a completed result line is
printed:

```bash
cargo run -p rsinter --features rbposd-runner -- bb-circuit-bposd-memory \
  --physical-error-rate -0.1 \
  --num-cycles 12 \
  --num-trials 100
```

Expected stderr includes:

```text
physical_error_rate must be finite and lie in [0, 1)
```

## See Also

- [Benchmark Evidence showcase](showcases/benchmark-evidence.md)
- [Showcase index](showcases/README.md)
