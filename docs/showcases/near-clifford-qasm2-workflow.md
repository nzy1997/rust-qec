# Near-Clifford and OpenQASM 2.0 Hybrid Simulation Workflow

Import an OpenQASM 2.0 circuit containing a non-Clifford `T` gate into `rstim`,
simulate it with the explicit `near-clifford` backend, verify sampled outcome
frequencies against the exact analytic distribution, round-trip export back to
OpenQASM 2.0 while preserving register layout, and bridge to `rmagna` for exact
non-Clifford phase-resource analysis.

## What This Shows

Fault-tolerant protocols such as magic-state preparation, distillation, and
cultivation mix Clifford stabilizer operations with a bounded number of
non-Clifford gates. This walkthrough demonstrates the hybrid non-Clifford
toolchain across `rstim` and `rmagna`:

1. **OpenQASM 2.0 import (`rstim --features qasm,unified-cli`)**: parse and
   type-check a two-qubit circuit (`H`, `T`, `H`, `CX`, `measure`) into a
   persistent semantic `qasm2-json` document targeting `--backend near-clifford`.
2. **Near-Clifford sampling and analytic verification**: sample `4096` shots
   (`--seed 7`, `--result-view classical`) and check that the empirical
   frequencies match the exact non-Clifford interference probabilities
   `P(00) = (2 + sqrt(2)) / 4 ≈ 0.853553`, `P(11) = (2 - sqrt(2)) / 4 ≈ 0.146447`,
   and `P(01) = P(10) = 0`.
3. **Register-preserving round-trip export**: export the semantic document back
   to portable OpenQASM 2.0 (`U` / `CX` primitives) while keeping `qreg q[2]`
   and `creg c[2]`.
4. **Exact global-network phase reduction (`rmagna`)**: run two fast `rmagna`
   examples (`phase_resource_selection` and `phase_t_pair_injection`) that show
   exact Walsh phase selection and T-pair injection reduction (`64 -> 8` terms)
   used in magic-state / cultivation analysis.

## Run It

Run these commands from the repository root. The OpenQASM 2.0 CLI commands
require building `rstim` with `--features qasm,unified-cli`.

```sh
cargo build -q --locked -p rstim --no-default-features --features qasm,unified-cli --bin rstim

workdir="${TMPDIR:-/tmp}/near-clifford-qasm2-workflow"
rm -rf "$workdir"
mkdir -p "$workdir"

RSTIM="$(pwd)/target/debug/rstim"

cat > "$workdir/magic_bell.qasm" <<'QASM'
OPENQASM 2.0;
include "qelib1.inc";
qreg q[2];
creg c[2];
h q[0];
t q[0];
h q[0];
cx q[0], q[1];
measure q[0] -> c[0];
measure q[1] -> c[1];
QASM

# 1. Import OpenQASM 2.0 to a semantic document targeting the near-Clifford backend
"$RSTIM" circuit import-qasm \
  --in "$workdir/magic_bell.qasm" \
  --out "$workdir/magic_bell.qasm2.json" \
  --backend near-clifford

# 2. Sample 4096 shots in classical-register view and verify against the exact analytic distribution
"$RSTIM" circuit sample \
  --in "$workdir/magic_bell.qasm2.json" --in-format qasm2-json \
  --backend near-clifford --result-view classical \
  --shots 4096 --seed 7 --out "$workdir/shots.01"

python3 - "$workdir/shots.01" <<'PY'
import collections, math, sys
lines = [line.strip() for line in open(sys.argv[1]) if line.strip()]
counts = collections.Counter(lines)
n = len(lines)
p00_exact = (2.0 + math.sqrt(2.0)) / 4.0
p11_exact = (2.0 - math.sqrt(2.0)) / 4.0
p00_emp = counts["00"] / n
p11_emp = counts["11"] / n
se = math.sqrt(p00_exact * (1.0 - p00_exact) / n)
z = abs(p00_emp - p00_exact) / se
print(f"shots={n} counts={dict(sorted(counts.items()))}")
print(f"P(00): empirical={p00_emp:.6f} exact={p00_exact:.6f} |diff|={abs(p00_emp - p00_exact):.6f} z={z:.2f}")
print(f"P(11): empirical={p11_emp:.6f} exact={p11_exact:.6f} |diff|={abs(p11_emp - p11_exact):.6f}")
assert counts["01"] == 0 and counts["10"] == 0, f"unexpected off-diagonal counts: {counts}"
assert z < 3.5, f"Monte Carlo deviation too large: z={z:.2f}"
PY

# 3. Round-trip export back to OpenQASM 2.0 preserving qreg/creg declarations
"$RSTIM" circuit export-qasm \
  --in "$workdir/magic_bell.qasm2.json" --in-format qasm2-json \
  --out "$workdir/roundtrip.qasm"
cat "$workdir/roundtrip.qasm"

# 4. Bridge to rmagna exact phase-resource selection and T-pair injection
cargo run -q --locked -p rmagna --example phase_resource_selection
cargo run -q --locked -p rmagna --example phase_t_pair_injection
```

### Negative Controls

1. **Non-Clifford circuit on Clifford-only `stabilizer` backend** (must exit
   non-zero with `qasm_backend_unsupported` rather than silently mis-simulating):

```sh
"$RSTIM" circuit import-qasm \
  --in "$workdir/magic_bell.qasm" \
  --out "$workdir/should_fail.qasm2.json" \
  --backend stabilizer
```

2. **Unsupported OpenQASM 2.0 construct (multi-bit classical condition)** (must
   exit non-zero with `qasm_unsupported_construct`):

```sh
cat > "$workdir/bad_cond.qasm" <<'QASM'
OPENQASM 2.0;
include "qelib1.inc";
qreg q[1];
creg c[2];
if(c==3) x q[0];
QASM
"$RSTIM" circuit import-qasm \
  --in "$workdir/bad_cond.qasm" \
  --out "$workdir/bad_cond.qasm2.json" \
  --backend near-clifford
```

## Expected Result

1. **`import-qasm` and `sample` JSON envelopes**: both report `"status": "ok"`,
   `"backend": "near-clifford"`, `"num_qubits": 2`, `"num_measurements": 2`,
   and register `c` of size `2`.
2. **Sampled statistics (4096 shots, `--seed 7`)**:

```text
shots=4096 counts={'00': 3489, '11': 607}
P(00): empirical=0.851807 exact=0.853553 |diff|=0.001747 z=0.32
P(11): empirical=0.148193 exact=0.146447 |diff|=0.001747
```

Both `01` and `10` occur `0` times, and `P(00)` is within `0.32` standard errors
of `(2 + sqrt(2)) / 4` (well inside the `3.5`-sigma assertion).

3. **Round-trip OpenQASM 2.0 output (`roundtrip.qasm`)**:

```qasm
OPENQASM 2.0;
qreg q[2];
creg c[2];
U(pi/2,0,pi) q[0];
U(0,0,pi/4) q[0];
U(pi/2,0,pi) q[0];
CX q[0],q[1];
measure q[0] -> c[0];
measure q[1] -> c[1];
```

4. **`rmagna` exact phase-resource examples**:

```text
Selected walsh: rank 3, table 32 logical bytes, 8 terms
Selected T-pair injection: 64 -> 8 terms, 12 groups, constraint rank 3
```

5. **Negative controls**: both commands exit with status `2` and emit structured
   JSON error envelopes (`"code": "qasm_backend_unsupported"` for the stabilizer
   backend and `"code": "qasm_unsupported_construct"` for the multi-bit
   condition).

## Code

Owning implementation and documentation:

- [`rstim/doc/qasm2.md`](rstim/doc/qasm2.md)
- [`rstim/doc/near-clifford.md`](rstim/doc/near-clifford.md)
- [`rstim/src/qasm/mod.rs`](rstim/src/qasm/mod.rs)
- [`rstim/src/near_clifford.rs`](rstim/src/near_clifford.rs)
- [`rmagna/README.md`](rmagna/README.md)
- [`rmagna/examples/phase_resource_selection.rs`](rmagna/examples/phase_resource_selection.rs)
- [`rmagna/examples/phase_t_pair_injection.rs`](rmagna/examples/phase_t_pair_injection.rs)
- [`rmagna/examples/paper_cultivation_exact3.rs`](rmagna/examples/paper_cultivation_exact3.rs)

## Verification

Validate the showcase document structure and links:

```sh
python3 tools/check_showcase_docs.py docs/showcases/near-clifford-qasm2-workflow.md
```

Run the commands in `Run It` and confirm:

- `import-qasm`, `sample`, and `export-qasm` all exit `0` with `"status": "ok"`
- `shots.01` has `4096` lines, zero `01`/`10` outcomes, and `z < 3.5` against
  `P(00) = (2 + sqrt(2)) / 4` (for `--seed 7`, `3489` `00` and `607` `11`, `z = 0.32`)
- `roundtrip.qasm` preserves `qreg q[2];` and `creg c[2];` and emits exact
  primitive `U` / `CX` operations
- Both `rmagna` examples exit `0` and print the Walsh (`rank 3`, `8 terms`) and
  T-pair injection (`64 -> 8 terms`, `constraint rank 3`) lines
- Both negative controls exit non-zero (status `2`) with
  `qasm_backend_unsupported` and `qasm_unsupported_construct`

## Limits

- **Supported OpenQASM 2.0 profile**: `rstim`'s QASM frontend supports OpenQASM
  2.0 declarations, `U`/`CX`, the bundled original `qelib1.inc`, custom unitary
  definitions, measurements/resets, barriers, and one-bit classical equality
  conditions on `X`/`Y`/`Z`. Multi-bit or non-Pauli conditions, executed opaque
  gates, OpenQASM 3.0, noise, and pulse syntax are explicitly rejected; see the
  full support table in [`rstim/doc/qasm2.md`](rstim/doc/qasm2.md).
- **Near-Clifford active-rank / T-count scaling**: `rstim` retains coherent
  stabilizer-rank amplitudes whose cost grows exponentially with active rank
  (not merely qubit count). The CLI enforces `--max-active-rank` (default `16`)
  and fails with an actionable error rather than silently raising the limit.
- **Separate circuit formats between `rstim` and `rmagna`**: `rstim` uses
  OpenQASM 2.0 / `.stim` circuits for Monte Carlo sampling, while `rmagna` uses
  exact cyclotomic scalar algebra and `.magna` / Rust phase-polynomial APIs for
  exact global-network magic-state and cultivation analysis.
- **Large-scale benchmarking out of scope**: cross-simulator near-Clifford and
  Magna throughput benchmarks are tracked separately in
  [#794](https://github.com/nzy1997/rust-qec/issues/794) and
  [#1345](https://github.com/nzy1997/rust-qec/issues/1345).
