# Magna reproduction reference

This harness pins the original Magna implementation and paper archive before
an independent Rust backend is compared with them. It inventories 31 packaged
tasks, 57 upstream test modules and every deposited paper file. Rust simulation
is provided by `rmagna`; completed simulator and paper-curve claims require
independent source-bound execution receipts.

## Current coverage

The source-bound ledger currently has 341 verified, 7 partial and 4 unmapped
original methods, with zero architecture-specific core exclusions. It requires
394 distinct Rust witnesses from 441 declarations across 116 targets. Strict
complete parity intentionally exits 2. The detailed per-change sections below
retain their historical inventory snapshots; `coverage.json` is authoritative.

## Outstanding requirements and the first paper pilot

`remaining-contracts.json` catalogs all 11 outstanding original methods without
promoting their parity status. It records the complete source-bound method,
readable assertions and loops, module helper/import context, Rust owners and
the linked issue DAG. The full pinned source manifest binds transitive helpers,
including the native C++ suites; helper lists are not a minimal call graph.
The five categories are next-work assessments: validation first (`V`), confirmed
corresponding-service gaps (`G`), unestablished reuse/integration contracts (`P`),
Rust contract adaptations (`E`), and aggregate suites with unresolved subcontracts (`U`).
None is an architecture exclusion or an executable parity certificate.
The source-derived catalog summaries retain MPL-2.0 attribution in
`remaining-contracts.NOTICE.md`; the bundled license is linked there.

```sh
python3 benchmarks/magna_reproduction/remaining_contracts.py check \
  --upstream "$MAGNA_UPSTREAM"
python3 -I -m unittest discover -s benchmarks/magna_reproduction -p test_remaining_contracts.py
```

The first command prints `PASS`, the current outstanding requirement counts, the reconciled ledger counts,
31 tasks, 435 paper files and 18 issue nodes. Without `--upstream`, it checks the
catalog and local owners but explicitly reports `upstream_verified=false`.
Changed source pins, missing methods, unsupported status promotions and cyclic
dependencies are rejected. Reconcile this snapshot explicitly when later PRs
close methods. The primary paper is v1, the public reference and historical
deposit kernels are distinct, and v2 remains a separate, unassessed delta.

### Completed R03 boundary and resource facades

The remaining six R03 methods are covered in the same
`remaining_kernel_contracts` target (19 tests total). `FloatingTaskDraw` is the
public finite-binary64 summary import. `OriginalRecordAssignment` is the dynamic
ordinary-record import: only JSON integer 0/1 is accepted, including rejection
of boolean `true` and floating `0.0`. `evaluate_record_assignments` is lazy and
stops on the first error; its empty-stream input, compiled-branch, collected
callback-decision and value counters are all zero. These counters replace the
original empty-stream feedback timing; this does not establish packing or cache
reuse contracts owned by later roadmap issues.

`CertifiedPathTensor` preserves ordered caller provenance and appends executed
radical-contraction stages. Its decomposition facade selects an explicit
catalogue or Fourier backend, returns elapsed `Duration` and typed term reports,
and can absorb before final resource admission. The full original forged
zero/one cases, exact rank-two to rank-zero tensor and rank-zero empty-database
unit are checked. Quotient refusals now report the complete rank after the
already-admitted bounded scan. Explicit zero bypasses final selection.

`PhaseSelectionOptions::max_table_and_coefficient_bytes` adds an opt-in portable
admission model: `2^rank * (4 + 8 + 32 * ceil((rank+1)/64))` bytes for core values
and dense Fourier numerator-limb/exponent slots. This conservative charge also
applies to database routes and is checked before core/coefficient allocation.
It excludes allocator headers, certificate geometry and other memory already
covered by separate bounds; it does not reproduce native C++ ABI bytes. A
rank-zero unit therefore refuses the original four-byte limit and admits the
Rust model's 44-byte boundary under either absorption ordering. The old
`max_core_table_bytes` remains the separate four-bytes-per-value bound. Opt-in
limits appear in effective preparation configuration; default fingerprints
remain unchanged.

Both completed-marginal source circuits retain all eight seeds, actual physical
faults/report flips and literal exact masses under both compilers. A same-Rust-
RNG reference schedule compares words, masses, query/entropy counts and final
RNG state. The commuting source fixture has deterministic sector `a XOR b=0`,
which consumes no sector RNG word; the other fixture has no common sector. This
is full coverage of those source schedules, without a generic automatic
commuting-sector discovery claim or Python RNG sequence identity.

### First R03 kernel contract batch

`cargo test --locked -p rmagna --test remaining_kernel_contracts` covers ten
complete original methods and supplemental admission/linear-sum controls. The
four optimization schedules are unchanged: 157 inverse calls (including the
dependent-row refusal), 140 common-support overlaps, 240 sparse contractions
and 108 five-column pullbacks checked at all 32 assignments. Exact expectations
use exhaustive tensor paths and direct quadratic evaluation. The public raw
boundary importer and heterogeneous-width sum preserve signed/complex
cancellation without an additional absolute square. Other original scenarios
cover fresh callbacks with unchanged versions, four-worker Native query reuse,
original wire lifetime and all warmed prepared-query invalid masks/RHS cases.

The captured 71 KiB input fixture records source, generator and identified native
binary hashes. Regeneration uses the retained source and prebuilt helper:

```sh
python3 benchmarks/magna_reproduction/original_optimization_inputs.py \
  --upstream "$MAGNA_UPSTREAM" --native-helper "$MAGNA_TEST_HELPER" \
  --out /absolute/path/to/new-optimization-inputs.json
```

The generator executes all original assertions before writing a fresh output;
it never falls back to rebuilding the helper. Attribution and typed Rust
substitutions are in `rmagna/tests/fixtures/original_optimization_inputs.NOTICE`.
At that historical merge, R03 remained open for six methods, including raw floating
summaries, complete resource-facade admission and completed-marginal scheduling.
It makes no claim about paper curves or full Native API parity.

`paper/pilot.json` selects eight representative tasks, eight physical-noise draws
per engine/task, two same-assignment replays and a 45-second limit per child.
It requires BH2-T and BH2-S to complete; every other selected negative outcome
must still be retained. TQD requires the hash-pinned author decoder files before
any task starts. Use the existing reference environment and original fetcher
described below; do not rebuild or copy an environment merely for this pilot.

Build `evaluate_task` once, or reuse an existing binary built from these sources:

```sh
cargo build --locked -p rmagna --example evaluate_task
python3 benchmarks/magna_reproduction/paper_benchmark.py run \
  --manifest benchmarks/magna_reproduction/paper/pilot.json \
  --upstream "$MAGNA_UPSTREAM" --python "$MAGNA_PYTHON" \
  --rust-example "$MAGNA_RUST_WORKER" --out "$MAGNA_NEW_OUT"
python3 benchmarks/magna_reproduction/paper_benchmark.py check \
  --manifest benchmarks/magna_reproduction/paper/pilot.json --results "$MAGNA_NEW_OUT"
python3 -I -m unittest discover -s benchmarks/magna_reproduction -p test_paper_benchmark.py
```

`MAGNA_RUST_WORKER` is the absolute path to `evaluate_task`, and `MAGNA_NEW_OUT`
must not exist. If `CARGO_TARGET_DIR` is set, reuse that target directory rather
than creating a second build tree. On macOS, existing provenance tests require
`TMPDIR` to name a physical scratch directory without symlink ancestors.

Each task first compares exact no-fault masses and the complete decoder
transcript against the original implementation, replaying its prescribed
history in Rust. It then runs independent real-noise streams in both engines.
Eight-draw means are not required to match across languages. The Rust worker's
`--pilot-shots` accepts 2 through 64 and cannot be combined with a prescribed
history or constant entropy. Its no-fault setup remains separate from its
physical-noise batch. The evidence retains preparation, first-query and replay
timings, decoder time, phase resource ranks/terms, cache and execution counts,
input/decoder/runner/executable identities, process failures and partial runs.
Replay timings reset the same assignment; they are not independent performance
rounds. Cold compilation, first query and physical-noise sampling are distinct
timer scopes and must not be added into a claimed warm throughput figure.

The offline checker recomputes exact comparisons and outcomes, verifies selected
cell coverage and artifact/input identities, and prints actual completed/negative
counts. `PASS` means a valid bounded pilot with its required successes; it does
not mean every selected task succeeded or that the paper is reproduced. The
corruption tests reject altered inputs, omitted cells, mixed output contracts,
wrong exact values/transcripts, dishonest counts and removed negative outcomes.
The nested Rust metrics must agree with the outer diagnostic's status, counts,
seed, failures, resource counts, timings and execution costs, including partial
failed batches. Recomputing an artifact hash cannot hide those contradictions.
No million-draw campaign runs in PR CI. The later BH/cultivation/decoder campaigns
and publication evidence are separate issues in the catalog; #794 and #601
provide related evidence conventions without becoming completed by this pilot.

The capped-support witness generator captures complete small observation sets,
not Monte Carlo precision estimates. Regenerate into a new path and compare the
result with `rmagna/tests/data/capped-support-reference.json`:

```sh
python3 benchmarks/magna_reproduction/capped_support_vectors.py \
  --upstream /absolute/path/to/magna --out /absolute/path/to/new-capped-vectors.json
```

Use the pinned reference Python environment, then repeat with `-O`. The two
captures must agree. Each artifact binds the native extension and source-manifest
hashes. The committed witnesses contain all 31 distinct proposals for four cases,
including affine-certified cancellation, biased T measurements, genuine
nonaffine zeros and a flipped adaptive observation.

The public implementation is
[`56847478c840395735146ef1e1ccdc3d8aedc10f`](https://github.com/itpyi/magna/tree/56847478c840395735146ef1e1ccdc3d8aedc10f).
The [paper data deposit](https://doi.org/10.5281/zenodo.23386778) records an older
development kernel, `853fa2369817e1be65a710b42ff80606e219e464`. Its `.stimx` inputs
were converted to the public `.magna` files. Historical and public input hashes
are different; do not claim byte-identical replay of the historical kernel.

## File runtime control, original batches and reuse

`file_runtime_control` ports the original hold-decoder event ordering through
an explicit exclusive facade while retaining the safe concurrent immutable Rust
API. Busy guards cover complete active calls and release on success, error and
unwind. Shared-API rejection differences remain recorded as expected diagnostic
failures. Sticky batch cancellation is independent of progress intervals and
retains zero/one-row provisional prefixes without extra RNG or decoder work.
The original ten-million request/progress interval runs in a bounded Rust child.
The unchanged native signal method runs in a separate Python process; Rust
cancellation does not establish Python SIGALRM exception identity. That complete
original method is partial with an explicit Rust/Python architecture distinction and remaining gap.
No core exclusion is widened.

`original_file_batches_and_reuse` owns both original NativeBatch methods and
two FileReuse methods. The 79-draw method with seed 391 and the H/T/Z-error/MX
circuit runs all 16 compiler/causal/history/noise configurations and preserves
per-draw reported-MX anchors and all record rows. Independent exact full-list
centering checks paired ratio variance, complete-weight ESS/mean and actual
versus L/W-corrected residual coefficients. Ordinary/scientific JSON estimates
and standard errors use an independent coefficient evaluation and a 1e-11
absolute-plus-relative tolerance. Comparisons using a query budget of 11,
20 requested draws and seed 99 include real preparation-normalization work in
the same query collector as sampling, retain only committed rows and check the
first failed attempt. Reuse methods keep the fourth-callback failure in runs
with 70 draws and seed 8, explicit query budgets of 10000 and two, and the
original preparation boundary of two compilations for 20 draws with seed 4.
Actual re-preparation controls detect additional work. These are finite
contracts, with independent Rust RNG semantics, not native cache-object
identity, peak-memory or paper-throughput equivalence.

## Original file decoder moments and XOR marginalization

`original_file_decoder_moments` owns both complete original FileApi decoder
methods across both compilers, both causal strategies and both history samplers.
It retains the literal CS/CH/CY circuit, all three choose-decoder outputs, original
Z/X/Y mask order and all eight seeded compiled-file calls. Independent exact
Bloch rotations give initial (X,Y,Z)=(s,s,0) and changed (0,-s,s), with
s=sqrt(2)/2. Typed and JSON file reports preserve absent error metrics without
a target. These are global conditional moments, not individual Pauli outcomes.

The original XOR method retains all three record parents, echo feedback, the
zero target, postselection and all four seeded compiled-file calls. Independent
masses are A=1/2, E=bit/2 and S=(1-bit)/2. Public canonical control expressions,
endpoint probes and paired Rust runtime/task draws establish one consumed
history word, one observation group and no requested raw record materialization.
Observation groups do not count every scalar marginal contraction. Preparation
and inspection invoke no decoder; complete callback traces and immutable source
operations/files are checked. Rust SplitMix64 seed trajectories are independent
of the original native Random(seed). Wrong controlled gate, Bloch sign and
removed postselection mutations each compile and fail exact assertions.

## Original file gate matrices and task ownership

`original_file_matrix_reference.py` captures the two complete pinned gate
methods using their original NumPy helpers, preparation prefix and method
bodies. It imports NumPy and Stim for reference generation. The generator
executes no Magna code. The 28 fixed-input circuits contain 312 nonidentity
Pauli moments. Finite algebraic matrix components are lifted into exact
Fraction arithmetic in Q(omega), checked for exact unitarity and compared
with every original NumPy expectation. The artifact binds the pinned method
source, generator and Python/NumPy/Stim versions.

Regenerate into a new path with the retained reference environment, repeat
with `-O`, and compare both captures with
`rmagna/tests/data/original-file-matrices.json`.

```sh
python3 -I -B benchmarks/magna_reproduction/original_file_matrix_reference.py \
  --upstream /absolute/path/to/pinned/magna --out /absolute/path/to/new-matrices.json
```

The owning Rust target executes both compilers, causal settings and history
samplers through typed/JSON file results and direct no-entropy draws. The
63-moment cases explicitly request 65 statistics dimensions. Default-64 runs
reject during run validation, and raised-budget runs retain all moments in
fresh and compiled/reused tasks. Existing constructor fingerprint/content
validation remains covered by the file API regressions.

The same target retains the complete sparse/compact recovery protocols and
1200-parent XOR/owned-task methods. Exact sparse/compact A/E/S totals are
1/2, 1/4 and 1/4. The owning witness now requires coherent widths 7/7,
compared with the retained pre-optimization 14/7 observation in #1080. The
matrix fixture covers the original fixed prepared inputs.

### Sparse vacuum task execution

Task evaluation starts from the vacuum. After physical/recovery composition,
a private layout retains every potential quantum operand and every selected
output, including idle outputs. Only untouched, unobserved factorized zero
wires are omitted. Both linear and causal task execution use the layout;
cold prefixes reuse the full potential layout so callbacks cannot change
wire addresses between histories. Parsed operations, physical IDs, noise
anchors, records, controller slots, output order and source text remain
unchanged. Supplied Pauli actions are validated against the original source
before the task layout is constructed.

Generic instrument/runtime compilation retains every physical wire. Explicit
stabilizer inputs keep their complete public width and BitVector contracts;
an untouched wire may be entangled. Omitting task outputs still selects all
physical wires and therefore retains every idle output. This is not dead-gate
or reset-lifetime elimination. The physical lookup table still scales with
the source width; coherent-network width is the optimized resource.

For the original sparse case the three retained initial wires are physical
3 and 5 plus recovery auxiliary 9. Compact labels retain physical 0 and 1
plus recovery auxiliary 2. Each has two measurement-record wires and one
feedback-work wire. The public `coherent_width` also includes the compiler's
phase/query coordinate, giving seven in both cases. `max_coherent_qubits`
continues to bound instrument lowering before compiler phase coordinates,
as it does in the generic API; this change preserves that budget contract.

Run the independent sparse-index width/resource diagnostic with an optional
coherent-lowering budget (default 16):

```sh
cargo run --locked -p rmagna --example sparse_task_width -- 16 > sparse-width.json
```

It records both compilers at source output labels 0, 3, 63, 1023 and 16383,
ambient composed width up to 32770, actual coherent geometry, resource
rejections and exact A/E/S checks. With vacuum task lowering all ten rows
complete at width seven within the same budget. Reverting to ambient-wire
retention gives widths 7/14 for the original pair and rejects the larger
gaps at budget 16. Single-run compilation/enumeration times are diagnostic
only; neither peak-memory improvement nor paper-scale performance parity
is claimed. `sparse_vacuum_tasks` separately checks all ordered three-output
Paulis against a four-wire dense oracle, independent idle X/Y/Z factors,
resource failures, explicit entangled inputs, source-addressed supplied
noise, records/callbacks, correlated products, resets and the empty task.

## Verify the reference

Clone upstream outside the repository (or in ignored `drafts/`), check out the
pinned commit, and extract `magna-data-deposit.zip` from the deposit. Verify its
SHA-256 against `paper.archive_sha256` in `reference.json` before extraction.
The data-directory argument is the extracted `magna-data-deposit` directory.

```sh
python3 benchmarks/magna_reproduction/reference.py verify \
  --upstream /absolute/path/to/magna \
  --paper-data /absolute/path/to/magna-data-deposit
python3 -I -m unittest discover -s benchmarks/magna_reproduction -p 'test_*.py'
python3 -I -O -m unittest discover -s benchmarks/magna_reproduction -p 'test_*.py'
```

Verification rejects missing, altered or symlinked inputs and unlisted source
files in executable source directories. Standard `__pycache__` bytecode and
the native extension/build receipts in `core/magna` are allowed; unlisted
sourceless bytecode and other compiled modules are rejected. Downloaded TQD decoder modules
must match the pinned author provenance, and all required modules must exist
before capturing any TQD task.

## Capture upstream smoke results

Use a dedicated Python environment with NumPy, Stim, PyMatching and SciPy.
`reference-requirements.txt` pins the tested CPython 3.12 runtime dependencies;
install it with that environment's package manager before building. Each result
records the installed versions, interpreter, platform and actual native hash.
Build the extension with upstream's `scripts/build_native_core.py` using that
environment's interpreter. Download TQD sources with upstream's
`scripts/fetch_author_decoder.py`; it verifies the authors' pinned hashes.

```sh
python3 benchmarks/magna_reproduction/reference.py run \
  --upstream /absolute/path/to/magna \
  --python /absolute/path/to/reference-env/bin/python \
  --out /absolute/path/to/new-results-directory
python3 benchmarks/magna_reproduction/reference.py check \
  /absolute/path/to/new-results-directory --all-tasks
```

The default captures all 31 tasks with 1024 draws and seed 20261008. Use repeated
`--case bh2-T --case color3` options for a subset, `--shots` for a smaller smoke
run and `--timeout` for the per-task process bound. Results remain marked
`scope: smoke`; 1024 draws do not establish rare logical-error accuracy.

Each task runs in a new isolated Python process and temporary working directory,
with a fresh cache prefix so existing source-tree bytecode is never consumed.
The child imports only the explicitly selected source and decoder paths, hashes
the actual native extension before and after execution, and retains complete
result JSON and stderr. Source files are checked before and after the capture.
The offline `check` command binds result bytes, seeds, source-verification
evidence and task coverage to the receipt; completed receipts with failure
metadata are rejected. It runs
without importing the simulator. Omit `--all-tasks` only for a declared subset.
The output directory must be new. Failures retain a failed receipt and completed
task results rather than overwriting earlier evidence. Store output in ignored
`benchmarks/out/` or outside the repository.

## Historical experiment coverage

`paper_items` maps Tables I-II, Figs. 3-5 and the deposited code-switching and TQD
extensions to their bundles. Redrawing these bundles verifies the deposited
plotting inputs; independent simulation must generate new results instead.
Some historical experiment drivers and specialized importance proposals are
identified only by hashes. Recover or independently reconstruct and validate
those proposals before claiming independent precision-curve reproduction.

The accepted/error masses are integrated over unrequested measurement outcomes.
RNG stream equality with another language is not required: differential
correctness checks must prescribe faults, reports and feedback histories instead.
Keep accepted probability, accepted error mass and conditional error distinct.

## Observed upstream test boundary

### Source-bound Rust coverage ledger

`coverage.json` enumerates every canonical `module.Class.test_method` from the
pinned 57 core modules (352 cases). The current ledger has 69 verified, zero
partial and 283 unmapped core methods, requiring 82 successful Rust witnesses.
These include all ten original static circuit-file methods, the complete roundtrip and
expansion-budget contracts, the independent
controller binding/config-isolation method, and the complete GF2/quadratic method
(162 packed, 143 factorization and 26 quadratic cases). Other owning mappings
cover the finite native-core, phase-quotient, history, pilot, capped-support,
low-weight, feedback and selection-syntax contracts documented below.
A mapping describes a manually reviewed semantic contract, not a claim that a
similarly named Rust test proves every native assertion.
The three RM15 example-fixture tests are listed separately with their source
hashes and reasons; they never reduce the core denominator.

```sh
python3 -I benchmarks/magna_reproduction/coverage_ledger.py \
  --upstream /absolute/path/to/pinned/magna \
  --ledger benchmarks/magna_reproduction/coverage.json \
  --out /absolute/path/to/new-coverage-report.json
```

Inventory mode returns zero for this honestly incomplete ledger. The report
separates `inventory_valid` from `parity_complete`, includes per-module and
per-status counts, source hashes and declaration lines, and lists exact missing,
duplicate or unknown IDs on an inventory error. It verifies all pinned source
files before enumerating declarations without importing Magna. Unknown input
fields, duplicate JSON keys, changed hashes and invented completion flags are
rejected, including with Python `-O`. Reports require a new output path.

Use `--complete-parity` as a strict gate. It returns nonzero until every core case
is mapped and all referenced Rust tests have successful source-bound execution
evidence. `architecture_specific` entries require a platform, concrete contract
and reviewed reason and still block full parity. Skipped and ignored cases do
not count as executed passes. The original 12 installed-wheel skips remain
unmapped requirements, not successful reproduction evidence.

`partial` entries require a concrete `contract`, nonempty `rust_tests`, and a
nonempty `remaining_gap`. Their source-bound witnesses must execute just like
verified witnesses, but a partial entry never counts as verified or complete
parity. Missing, failed or ignored partial witnesses remain execution failures.

Optional `--rust-run /absolute/path/to/run.json` accepts schema
`rstim.magna-rust-tests.v1` with exactly these fields:

```json
{
  "schema": "rstim.magna-rust-tests.v1",
  "source_files": {"Cargo.lock": "sha256", "Cargo.toml": "sha256", "rmagna/...": "sha256"},
  "targets": [{
    "package": "rmagna",
    "target": "circuit",
    "binary": {"path": "/absolute/path/to/retained-test-binary", "sha256": "sha256"},
    "list": {"stdout": "complete --list output", "stderr": "", "exit_code": 0},
    "run": {"stdout": "complete --format pretty output", "stderr": "", "exit_code": 0}
  }]
}
```

`source_files` must equal `coverage_rust.source_identity(repository_root)`: all
files under `rmagna`, the root Cargo manifest/lockfile and any `.cargo` files.
Capture it before compilation, verify it again after running, and retain the
compiler and process receipts with the artifact. Use default features, build
with `cargo test --locked -p rmagna --test <target> --no-run`, then run the actual
compiler-reported binary with `--list` and `--format pretty`; store the complete
raw streams and actual exit codes. The validator checks retained binary bytes,
source identity, test names, summary counts and outcomes. It preserves supplied
raw evidence and diagnostics for failed or missing executions. Evidence is an
auditable producer attestation: JSON and hashes cannot authenticate that a
process actually ran, so original compiler/run receipts require independent
review. The synthetic run strings in unit tests are parser fixtures only.

Integration witnesses accept explicit unconditional top-level `#[test]`
functions with ordinary ASCII identifiers in `rmagna/tests/<target>.rs`.
The reserved target `lib` instead uses a fully qualified test name, resolved
from `rmagna/src/lib.rs` through explicit external module declarations. Ordinary
module paths, `#[cfg(test)]`, and literal safe relative `#[path = "file.rs"]`
registrations are supported; the leaf file still requires an unconditional
flat `#[test]` function and matching SHA-256. The complete `source_files` identity
binds all registration files. Build with `cargo test --locked -p rmagna --lib
--no-run` and retain the actual library harness's qualified `--list` and run
observations under target `lib`.

Inline modules, macro-generated declarations, other configurations/attributes,
ambiguous registrations, unsafe paths and symlinks refuse library witnesses.
Raw identifiers (including `r#name`), non-ASCII names and ignored or otherwise
unsupported tests remain unsupported. Identifier prefixes, strings and comments
cannot invent witnesses. Source declarations establish existence; only matching
actual execution establishes a pass.

At the pinned revision the source-tree runner discovers 352 tests: 340 pass and
12 installed-wheel tests are skipped without `MAGNA_INSTALLED_PYTHON`. Running
those 12 against a separately built wheel gives 9 passes and 3 failures:
`test_installed_external_decoder_binding`,
`test_installed_nonlinear_postselection_api_and_console`, and
`test_three_file_evaluation_with_installed_native_engine`. They request the
absent `magna_example_decoders` module through legacy fixture bindings.
The portable task-local decoder test passes. Retain this upstream discrepancy
in the later compatibility ledger; do not treat it as a Rust regression or
silently edit the reference to turn it green.

## Compare prepared insertion execution

After building `cargo build --release --locked -p rmagna --example evaluate_task`,
the bounded differential drivers can explicitly select prepared noise and
controller insertions:

```sh
python3 benchmarks/magna_reproduction/affine_task_compare.py \
  --upstream /absolute/path/to/magna \
  --rust-example /absolute/path/to/protected/evaluate_task \
  --compiler shared --probability-preparation fixed --density-preparation fixed \
  --insertion-preparation prepared --max-insertion-table-bytes 268435456 \
  --warm-replays 2 --out /absolute/path/to/new-affine-results.json
python3 benchmarks/magna_reproduction/controller_task_compare.py \
  --upstream /absolute/path/to/magna \
  --rust-example /absolute/path/to/protected/evaluate_task \
  --compiler shared --probability-preparation fixed --density-preparation fixed \
  --insertion-preparation prepared --max-insertion-table-bytes 1073741824 \
  --warm-replays 2 --timeout 600 --out /absolute/path/to/new-controller-results.json
```

The controller driver also accepts `native` and `native_injection` independently
for `--probability-preparation`, `--density-preparation` and
`--moment-preparation`. For a bounded diagnostic of all five packaged tasks:

```sh
python3 benchmarks/magna_reproduction/controller_task_compare.py \
  --upstream /absolute/path/to/pinned/magna \
  --rust-example /absolute/path/to/fresh/evaluate_task \
  --probability-preparation native --density-preparation native \
  --moment-preparation native --timeout 20 \
  --out /absolute/path/to/new-native-controller-results.json
```

Use `--native-transport prepared` to request retained boundary geometry. Its
`--native-transport-max-terms`, `--native-transport-max-geometry-words` and
`--native-transport-max-construction-work` bounds can independently force an
optional preparation skip; exact evaluation then recomputes the boundary.
Selection/construction/core limits use the same `--native-*` flags as the main
CLI; `--injection-*` limits require at least one `native_injection` family.
`--help` lists the complete set. Orphan limits are rejected before decoder import.

The diagnostic reports each family's effective policy in
`configuration.<family>_preparation_options`. Work limits wider than 64 bits are
decimal strings. Native caches report actual retained `native_routes`
(direct/product/Walsh/injected and injection budget skips) and
`native_transports` (prepared/budget skipped). Warm replay checks retained moment
caches along with probability, density and insertion caches. These are preparation
counts, not counts of transport queries or speedup measurements.

The two native uint64 seed endpoints may produce the same history. Each actual
controller history is replayed explicitly in Rust, without assuming identical
random trajectories. Both cases and source provenance survive result-validation
failures; failed or timed-out children retain stdout/stderr. Budget failures and
timeouts produce partial receipts and nonzero exit status. A 20-second capture
does not require every large task to finish and does not establish paper-scale
Monte Carlo or performance results.

Use the pinned reference Python environment to run these commands. Keep the
binary unchanged during a capture; its receipt binds its content hash. The
drivers validate the applied mode, effective limits and retained catalog size;
custom byte/entry limits require prepared mode. Defaults remain direct
propagation. These prescribed no-fault comparisons validate conditional task
results and decoder histories. They do not establish noisy Monte Carlo
throughput or reproduce paper precision curves. Warm replays exclude first-query
preparation and report the same prescribed history separately.

The controller command allows a 1 GiB insertion-table estimate and a 600-second
per-Rust-history bound so it can check the larger TQD5 example. The table cap
excludes the existing program, temporary input catalog and query caches; it is
not a process-memory cap. Use `--tasks tqd3` to select one controller example.
Preparation refusals and timed-out histories remain failed cases in the receipt.

## Native sampler-decision witnesses

`rmagna/tests/fixtures/sampler_decision_native.json` contains 24 tiny binary64
witnesses captured from the pinned native `decide_file_sampler` binding. It
records source revision and native-extension SHA-256, input/output float bits,
and rejected nonfinite/range cases. These are decision-contract fixtures, not
performance or paper-precision results. Regenerate with the reference environment:

```sh
python3 benchmarks/magna_reproduction/sampler_decision_reference.py \
  --magna-root /absolute/path/to/magna --output /absolute/path/to/new-decisions.json
```

Repeat under `python3 -O` and compare the two files byte for byte. The largest
count witness stays within the native Python binding's signed-size input range;
Rust pilot shot counts remain `u64`. The capture checks the strict `Gamma > 1`
exact-marginal recommendation, including the affine-support tie rule and the
native multiplication/division order at floating-point limits.

## Native core primitive contracts

`rmagna/tests/fixtures/native_core.json` binds the pinned source/manifest,
production native extension and capture producer identities. Regenerate it with
the pinned Python environment:

```sh
python3 -I -B benchmarks/magna_reproduction/native_core_reference.py \
  --upstream /absolute/path/to/pinned/magna \
  --manifest benchmarks/magna_reproduction/reference.json \
  --out /absolute/path/to/new-native-core.json
cargo test --locked -p rmagna --test native_core
```

Repeated captures, including Python `-O`, must be byte-identical for the same
source/native environment. The capture reproduces the original Python seeds
26091461/26091462/26091463, including all early breaks before continuing the
second stream into the 300-bit scalar inputs. It retains 162 contraction cases,
92 overlap pairs, eight explicit zero-contraction skips from 100 attempts,
28 closed-product Gaussian sums, 100 scalar pairs and 90 packed-width cases.
All small-boundary amplitudes and every finite large-boundary image are retained
with exact cyclotomic coefficients and binary powers. Gaussian expectations use
a finite closed product through 257 paths, never a 2^257 enumeration.

The expected values come from the pinned independent Python dense/scalar oracle;
production native contraction, norm and scalar APIs cross-check them. The
internal test-only overlap and scalar helpers are not called. Their mathematical
assertion roles are translated to Rust with literal expected values. Malformed
column/diagonal/dimension roles become Rust constructor failures; a negative
Python tuple base has no representation in unsigned Rust words and does not
justify a tuple compatibility API.

Run the source-frozen coverage gate with real binary evidence using the current
`--rust-run <run.json> --complete-parity` flags documented above. The 82 mapped
Rust witnesses for 69 verified and zero partial upstream cases must execute successfully,
while the overall gate must still return nonzero because 283 core contracts remain
unmapped. These finite
primitive witnesses establish neither full interface parity nor paper precision
or performance.

## Original phase-quotient assertion contracts

`rmagna/tests/phase_quotient_contracts.rs` translates the five methods in pinned
`tests/core/test_phase_quotient_optimization.py`. Its literal fixture is produced
by compiling only that hash-checked module's pure integer `phase` and `normalize`
functions, with independent finite differences for the small radical ranks:

```sh
python3 -I -B benchmarks/magna_reproduction/phase_quotient_reference.py \
  --upstream /absolute/path/to/pinned/magna \
  --out /absolute/path/to/new-phase-quotient-literals.json
cargo test --locked -p rmagna --test phase_quotient_contracts
```

The producer never imports the upstream module or invokes its source-mutating
test-only native builder. Repeat with `-O` into a new path: the bytes must agree.
Changed module bytes and existing output paths are rejected in both modes.
The committed fixture binds the module, producer and source revision identities.

Every quotient-basis image is checked to form the complete physical input domain,
so reconstruction covers every physical input.

The tests reconstruct all values for 139 small signatures and both original
passes over 16 four-variable sign updates, including even and cancelling axes.
They check exact prepared sums, the entire finite radical sets, all 70 singleton
axes/lifts and their Clifford remainder without exponential expansion, and
retention after invalid inputs. Original low-rank terms have sum
`(1+i)*2^(n-2)`; dimensions 3 through 14, then 3 again, and concurrent shared
queries at widths 3,4,65,129 check dimension separation and owned immutability.

Rust's quotient coordinate convention and immutable preparations replace the
native mutable eight-entry cache; these witnesses do not assert native tuple ABI,
cache hits or evictions. Only the singleton identity gauge is compared directly.
The five assertion-specific ledger mappings, together with the other verified contracts, leave 283 cases unmapped and zero partial, so the
actual source-bound `--rust-run <run.json> --complete-parity` audit must retain its
nonzero incomplete result. These finite contracts establish no paper precision
or performance result.

### Finite history-efficiency arithmetic contracts

The two source-bound witnesses in `rmagna/tests/history_efficiency_contracts.rs`
map only `test_weighted_residuals_and_noise_correction` and
`test_extreme_common_scale_and_zero_cases`. The four original weighted rows are
checked with independent centered `BigRational` sums, including the noise
likelihood correction `L/W`, literal exact results and a negative control that
omits `L`. The original two error/no-error rows use direct binary scales
`2^-10000`, `1` and `2^10000`; they retain `kappa = 1` and both variance
coefficients `1/4`. Two zero draws retain the original unavailable diagnostics.
The broader existing scale-invariance test also doubles the scalar sqrt(2)
exponent to reach those actual binary endpoints.

These tests import no upstream test module and invoke no native test-only builder.
The progress contract below adds one mapping and the pilot/CLI contracts add
three more. The separate incomplete-pilot/unavailable-metrics method is
verified with the explicitly declared diagnostic policy described below. The current ledger contains
69 verified, zero partial, 283 unmapped and zero architecture-specific core cases,
backed by 82 Rust witnesses; the strict `--rust-run <run.json>
--complete-parity` gate must still exit 2 for incomplete parity. These mappings
establish finite arithmetic contracts, without changing runtime statistics,
claiming native floating-range behavior or reproducing paper performance.

### Original progress and record-sampling semantics

The owning `history_progress_contracts` witness maps only
`test_default_progress_preserves_draws_and_manual_born`. It uses the original
`H 0; T 0; MX 0` circuit, `H 0` target, sampled record 0, 21 draws, seed 42,
and progress interval 8. Fresh, reused and prepared paths retain identical
complete statistics, records, efficiency and operation counts; events occur
at exactly 8, 16 and 21 completed draws. The file default is `affine_support`,
whose present `sampling.exact_marginal_records` value is null. Explicit
`exact_marginal` reports `true conditional distribution` and kappa 1.
Independent first/second moments of the affine proposal weights additionally
detect an unreported change to unit-weight conditional draws.

The same mapping also includes the owning `cli_progress` witness
`original_twenty_one_draws_keep_one_stdout_report_and_three_manual_hint_lines`.
It emits one final stdout JSON and three stderr events containing
the manual sampler flag and variance/cost caveat. Both witnesses are required:
the typed file observer alone does not exercise printed CLI progress.
Existing callback and malformed
argument controls remain in place. Exact enumeration retains its integrated
history description and has no sampled-record claim. These finite contracts
add no pilot, native floating-range or paper-performance coverage.

### Original sampler pilot and CLI entry-point contracts

`history_pilot_contracts` and `history_pilot_cli_contracts` map only the three
original pilot/configuration, CLI JSON/progress, and invalid-count/native-decision
methods. The `X_ERROR(1/2) 0` circuit with `I 0` target uses 32 draws and seed 13
for the immutable caller test. Both independent channels complete with kappa 1,
positive preparation time, and Gamma matching their per-draw sampling-time ratio.
The file task explicitly uses fixed scalar families for the prepared-family
role; this does not equate the two implementations' planner defaults. Identity
pilots of two draws are inconclusive, without Gamma or a recommendation.

The CLI witness checks eight draws with progress every four and a sixteen-draw
comparison. Complete stdout JSON and stderr progress are separately asserted.
Invalid counts, boolean/fractional strings, missing payloads, and retired sampler
names fail before decoder imports; a valid-argument canary proves the decoder
would otherwise import. An absent payload represents Python `None`; omitting the
entire CLI option retains Rust's documented two-draw default. Rust static
integer/nonzero types and early typed count admission replace Python object
validation. A zero-preparation-budget canary separates count rejection from
quantum preparation and callback failures.

The invalid-input mapping also executes `SamplerDecision::from_pilot_totals`
against the original literal native examples: `(4,2,4,10)` gives Gamma 2 and
exact marginal; `(1,2,4,10)` gives Gamma 1/2 and affine support. Both have per-draw
point times 1/5 and 2/5. This is the existing stateless calculation, exposed for
observed totals, and makes no automatic switch or confidence guarantee. The
unchanged library comparison fixture additionally checks all 24 pinned native
binary64 decision cases.

All four pilot/CLI witnesses are required by the source-bound coverage gate,
alongside the existing sixteen, the three diagnostic-domain witnesses below and the two
capped recovery/feedback witnesses, the report-noise/postselection witness and
the three categorical/mandatory-tail and three feedback/failure witnesses below. The ledger
has 69 verified, zero partial, 283 unmapped and zero architecture-specific cases,
with 82 required Rust witnesses. Strict complete parity still exits 2. These
finite checks establish no full M6 or paper-performance result.

### Original incomplete-pilot and declared tiny-error diagnostic contract

`history_incomplete_contracts` witnesses the original `H 0; T 0; MX 0` circuit,
`H 0` target, record 0, four pilot draws and one-query cap. Explicit prepared
families preserve the Rust preparation role. The failed comparison retains both
named pilot receipts, without Gamma, recommendation, automatic switching or a
production run. An `I 0` run of two draws without a target/error metric reports
`no_error_metric` and absent kappa.

The native scientific tuple `(.5, -100000)` represents `2^-100001`. Independent
BigInt rational arithmetic checks this identity and the centered residuals.
Two identical tiny errors have exactly zero residual variance, so Rust reports
`zero_residual_variance`. The native method expects
`diagnostic_range_exceeded`. The optional `ScientificEfficiency` wrapper now
reports this status under an explicit binary64 scientific-mantissa ratio policy
with inclusive frexp exponent floor -510, observed on the pinned Apple ARM
reference. `history_scientific_domains::original_tiny_error_reports_declared_range_without_clamping_exact_moments`
completes this finite original method with the two existing witnesses. The
embedded exact summary still reports zero residual variance. The wrapper makes
no arbitrary host-long-double, native residual bit-identity or tuple ABI claim.

A distinct zero/tiny pair retains strictly positive exact variance coefficient
`2^-200004` and kappa one. This control detects accidental clamping or fabricated
unavailability. Both finite witnesses are required by the source-bound audit;
the unresolved native status still blocks full parity.

### Original capped recovery and guarded-feedback contracts

`capped_affine_contracts` maps only the original terminal-recovery and conditional
noise/Pauli-feedback methods from `test_capped_affine.py`; its other seven methods
remain unmapped. Both compiler strategies and fixed-template/cold-prefix causal
configurations exercise the finite contracts.

For physical `H 0`, the original `M 0; DETECTOR rec[-1]; CONTROL[echo] det[-1] ->
ctrl[0]; CX ctrl[0] 0` recovery and `I 0` target retain acceptance one, error zero,
one actual recovery controller call, proposal probability one half and exact
target normalization one on all sixteen draws with seed nine. Both prescribed
measurement branches independently have mass one half and recover to the target.

The original guarded-feedback circuit uses output 3, records 0/1/2 and an `I 0`
target. The independent Clifford/conditional-noise calculation gives:

| Records [M0, MX1, M2] | Physical probability | Output error |
| --- | --- | --- |
| [0, 0, 0] | 1/2 | 0 |
| [1, 0, 0] | 1/4 | 0 |
| [1, 1, 0] | 1/6 | 0 |
| [1, 1, 1] | 1/12 | 1 |

Prescribed evaluations reproduce all four masses and actual echo inputs. Exact
enumeration independently gives acceptance one, error 1/12 and target success
11/12, with no omitted physical probability. Each 512-draw seed-100 batch has
acceptance one and error within the original 0.04 tolerance; retained records
check controller inputs and the exact empirical error contribution. Rust uses
its own SplitMix64 stream, without a Python Random trajectory claim.

The audit requires these two witnesses alongside the prior twenty-two and the
report-noise/postselection witness and three categorical/mandatory-tail plus three feedback/failure witnesses below.
It has 69 verified, zero partial, 283 unmapped and zero architecture-specific
core cases, with 82 required witnesses and strict complete-parity exit 2. The
separate declared diagnostic-domain contract is described above. No native tensor/cache
counter ABI, full M6 completion or paper-performance result is claimed.

### Original report-noise and covered-sector conditional error

`enumeration_conditional_point` maps only the complete original
`test_report_noise_and_postselection_are_joint_contributions` method. Its literal
`X_ERROR(1/10) 0; M(1/5) 0; DETECTOR rec[-1]; POSTSELECT det[0]` circuit, `I 0`
target and Z observable have accepted contributions 36/50 and 1/50. Their sum is
37/50, the joint target-error contribution is 1/50, and the signed moment is
35/50 = 7/10. The separately retained exact
`conditional_error_within_enumerated_sector` is therefore 1/37. Fresh and reused
owned reports and the actual CLI retain its ordinary value, scientific value
and exact coefficients.

The typed point is calculated once with the evaluator's existing field budget.
Undefined error metrics and zero covered acceptance return None/null; defined
zero error remains an explicit zero. Covered masses and rigorous full-distribution
bounds retain their existing meaning. Two X-noise sites with probabilities 1/10
and 1/5 at weight one have covered mass 49/50, error mass 13/50 and covered-sector
point 13/49; the full conditional bounds remain [13/50,7/25]. Separate controls
retain the [0,1] full bounds for an empty mandatory-error sector, distinguish
missing metrics from defined zero error, and preserve an observable-only error
2^-1200 exactly and scientifically when its ordinary float is null.

The current 82 required witnesses support 69 verified, zero partial and 283
unmapped core methods, with zero architecture-specific exclusions. The actual
source-bound strict coverage audit must still exit 2. The other original
low-weight methods remain outside this mapping; no complete M6 or paper-performance claim is made.

### Original low-weight categories and mandatory suffix

`low_weight_categories_contracts` maps three complete original methods, each to
one owning Rust test. Literal repeated X errors 1/10 and 1/5 on the same output
remain two distinct physical categories. At weight one the independent pattern
masses are 18/25, 2/25 and 9/50: acceptance is 49/50, error is 13/50 and full error
bounds are [13/50,7/25]. Both single-site patterns remain retained; full weight
two adds the double flip without changing the error mass. Original category
definitions, exact first X action and a content-sensitive 64-hex circuit
fingerprint are checked on fresh and reused owned reports.

The literal Pauli channel has exclusive masses [2/5,1/10,1/5,3/10]; only X and Y
flip the zero target, giving error 3/10. The correlated X/else-Z chain instead has
exclusive masses [7/10,1/10,1/5]. Its second supplied probability 2/9 is conditional:
(1-1/10)*(2/9)=1/5. Exact raw pattern responses and exported channel metadata
independently match these values; they never include simultaneous alternatives.

The final witness uses the original 200 optional [9/10,1/10] categories followed
by four mandatory [0,1] categories. With max_patterns=1, weight three is empty;
weight four retains exactly choices [(200,0),(201,0),(202,0),(203,0)]. Its mass is
9^200/10^200, with the exact complementary omitted mass. The cap bounds retained
final patterns, permitting mandatory-suffix pruning before optional prefixes can
exhaust the cap. No native binding ABI or new enumeration algorithm is claimed.

All 82 required Rust witnesses support 69 verified, zero partial and 283 unmapped
core cases, with zero architecture-specific exclusions. The actual source-bound
strict gate remains incomplete and must exit 2. Other low-weight methods remain explicitly unverified;
these finite checks establish neither complete M6 parity nor paper performance.

### Original low-weight feedback and failure contracts

`low_weight_feedback_contracts` maps exactly three complete original methods.
The literal H/T/H, CX, two-measurement and AND-controller circuit has two
positive branches with inputs 00 and 11. Their independent masses are
(2+sqrt(2))/4 and (2-sqrt(2))/4. Controlled X on output two gives acceptance one,
error (2-sqrt(2))/4 and complementary target success, with matching ordinary
and exact JSON on fresh and repeatedly reused owned plans.

Physical X_ERROR(1/10) on output zero followed by the literal terminal H1,
measurement, echo controller and controlled X0 has error 1/2. The separate
literal H1, M1, guarded X_ERROR(1/5) rec[-1] 0 input has error 1/10. Every latent
noise assignment retains both positive measurement histories; the guarded
case invokes no decoder callback. Pattern probabilities, exact responses and
original physical category/channel/action/guard/source metadata are checked.
Both compiler strategies and fixed-template/cold-prefix execution are exercised.

Two X_ERROR(1/10) sites with weight two and max_patterns=3 fail; the echo
feedback circuit with max_branches=1 also fails. Fresh and reused failure
reports have a typed error and JSON result null, never complete masses or a
partial pattern estimate. Rust's no-result contract represents the native
zero-completed-pattern/totals-none failure without claiming a native cursor ABI.
The same prepared plans subsequently succeed at adequate budgets: four noise
patterns give error 9/50 and success 41/50, while both echo histories recover
to zero with error zero and success one.

All 82 required witnesses support 69 verified, zero partial and 283 unmapped
core methods, with zero architecture-specific exclusions. Actual source-bound
strict complete parity must still exit 2. The separate declared diagnostic policy is described above; these checks establish no complete M6 or paper result.

### Original low-weight endpoints and CLI boundaries

`low_weight_endpoints_contracts` completes the two remaining methods in the
pinned nine-method low-weight module. Literal I0 and X_ERROR(0)0 at weight zero
have one supported pattern and zero error. Forced X_ERROR(1)0 at weight zero
has no supported patterns, zero covered probability, no covered conditional
point and full conditional bounds [0,1]. Weight one and the literal original
1<<64 decimal cutoff have exact error one. Fresh and reused owned plans agree
for both compilers and both causal strategies.

The existing CLI parser already accepts arbitrary nonnegative ASCII decimal
cutoffs, an optional plus and leading zeros. This change preserves that parser
and documents its effective ceiling: reported options and their fingerprints
contain min(input cutoff, usize::MAX). Ordinary in-range cutoffs retain their
values; numerically equivalent large spellings share the ceiling fingerprint.
A cutoff larger than the finite site count does not bypass pattern, site or
stored fault-entry quotas. A 4,096-digit token is exercised without allocating
a correspondingly large sector.

Rust's typed usize API cannot represent negative, Boolean, fractional or null
cutoffs. Equivalent CLI inputs are rejected before loading missing circuits or
tasks, importing a configured decoder or creating output. Empty/missing values,
non-ASCII digits, whitespace and a malformed suffix after overflow also reject.
The literal original X_ERROR(1/10)0, M0 command with outputs[0], an owned I0
zero target, weight one and JSON succeeds with exact error 1/10.

All nine original low-weight methods now have source-bound semantic witnesses.
The complete ledger still has 69 verified, zero partial and 283 unmapped core
methods, requiring 82 successful Rust witnesses and strict complete-parity exit
2. This does not establish native object-ABI identity, M6 completion or any
paper-performance result.

### Original selection syntax and migration contracts

`selection_syntax_contracts` maps all seven complete original selection methods.
The literal H/T/H plus X_ERROR(1/10) detector selections have exact complementary
masses 1/2 +/- sqrt(2)/5. Three noisy repeated measurements with a majority
controller give equal acceptance 1/2 for a complemented register selection and
its explicit NOT spelling. A separate literal X_ERROR(1/5) plus three independent
readout flips of probability 1/10 has majority-observable error 271/1250, since
the report-majority error is 7/250. Format magna-0.1, exact/ordinary JSON and
fresh/reused plans are checked under both compilers and causal strategies.

Observable register values are captured at their declaration line: overwriting
one to zero does not change an earlier constant-one observable. A record XOR
its copied register cancels to zero. DETECTOR accepts only non-complemented
record targets, and OBSERVABLE_INCLUDE only non-complemented records/registers.
POSTSELECT accepts detector/register targets with optional complements, with
specific numeric-argument migration guidance. External CONTROL rejects raw
records and names detector/register alternatives; built-in XOR/NOT and Pauli
controls still admit records. Invalid-target diagnostics retain source line,
column and repeat context, and invalid input does not contaminate valid reuse.

Removed root task fields detectors, postselection, outcomes, error_checks and
decoded_error identify their names and supported circuit spelling before loading
ideal/recovery modules. Typed parsing, owned FileTask loading and the actual CLI
are checked; nested ideal_state.postselection remains valid. Strict task JSON
feature combinations retain their raw-token validation. Two existing fixtures
are aligned with the grammar: the preparation fixture reads the final record
instead of its identical detector alias in its observable, and module tests
expect earlier grammar diagnostics for forbidden detector-observable inputs.

All 82 required witnesses support 69 verified, zero partial and 283 unmapped
core methods. Strict complete parity still exits 2. These finite contracts do
not establish native object-ABI identity, full M6 or paper performance.


### Original controller binding and nested configuration isolation

`controller_binding_contracts` reproduces the complete original
`CircuitFileTests.test_bindings_are_versioned_and_config_isolated` method.
A persistent independent Python decoder captures the literal `{"a":[1]}`
configuration. After capture, the caller value and configuration file are
changed to zero. The callback also mutates its own nested list, but both
invocations still return one because every invocation receives a deep copy.

The captured `r1` and `r2` versions produce distinct `controllers`
fingerprints while identical circuit text keeps the same `circuit`
fingerprint. This is the existing independent Rust fingerprint encoding;
it is not the native circuit hash or Python object-layout identity. Duplicate
registration rejects the decoder name and preserves the original version.
All four original malformed returns, `(2,)`, `(0.0,)`, `()` and
`None`, fail through a causal one-output binding and name `broken`.
The worker declares its quantum backend unavailable and imports no Magna
quantum backend.

Run the actual process contracts with:

```sh
cargo test --locked -p rmagna --test controller_binding_contracts --test controller_process
```

The unmodified original method was separately executed in ordinary and
optimized CPython 3.12 using a freshly compiled pinned native extension.
Including the inherited-record contract below, the ledger has 69 verified, zero partial
and 283 unmapped core cases, with 82 required Rust witnesses and zero
architecture-specific exclusions. Strict complete parity still exits 2.
They establish neither complete M6 parity nor paper precision or performance.


### Owned inherited record distributions (#1000)

`CompiledUnitary::stabilizer_expansion` owns the actual compiled view's exact
Clifford-fiber side kets, including normalized stabilizer input, frozen phase
constants and Pauli insertions. `retained_records` forms the ordered conjugate
product, enforces equality on every physical wire and physically traces those
wires before returning classical mass contributions. Ordered dependent parity
rows, report flips and unnormalized signed/complex cross terms remain exact.
Diagnostics report actual side entries, pair work and retained contributions;
the retained count cannot exceed the square of the actual side-entry count.

The one newly mapped original method is
`SingleTraceTests.test_retained_labels_preserve_inherited_rank_squared_bound`.
Its CCZ/three-plus/X-record example has two side entries, four visited pairs,
at most four retained contributions, total one, and all eight exact 9/16 or
1/16 probabilities, both without flips and with r1 flipped. Both Rust compiler
strategies run the complete witness. The unchanged original native method also
passes normal and optimized Python using a freshly built pinned production
extension, with the test-only extension loader denied.

Separate independent three-qubit literal matrix tests check noncommuting
H/T/CS/CCZ gates, a complex normalized input, all eight common global phases and
an inserted Y. Additional tests cover raw complex and negative cross terms,
physical trace, redundant/inconsistent events, no records, vacuum, physical and
label widths across 64-bit word boundaries, scalar errors and finite path,
geometry, side, record, pair and event bounds. A factory-injection unit test
requires pair/geometry rejection before any pair matrices are constructed.

The ledger now has 69 verified, zero partial and 283 unmapped core cases, with
82 required Rust witnesses and zero architecture-specific exclusions. Strict
complete parity still exits 2. This explicit unitary expansion is not full
NativeInstrumentIR/environment parity, arbitrary quantum output density,
automatic runtime integration or complete single-trace caching; event queries
currently rebuild their constraint factorizations. No paper timing or rare-event
precision result follows from these finite correctness checks.


### Completed coherent record marginals (#1002)

`CompletedRecordSpec` owns ordered physical record and event rows. Given
caller-supplied exact coherent `AffineKet` terms, it returns an owned
`CompletedProbability` or a distinct signed `CompletedMoment`. It preserves
relative complex phases, common global phases, subnormalization and coherent
cancellation. Output moments require a Hermitian Pauli commuting with every
record and physical event. Only probabilities expose sampling.

Both completed and inherited distributions share the same pair trace. Physical
wire equality and event equations are formed directly in joint path coordinates;
there is no synthetic n-by-2n wire-equality mask. A 16,385-wire fixed-support test
fits a declared geometry budget below the former square-mask payload while
checking exact probabilities, event mass and signed output moments. Caller row
masks still occupy O(n*(records+events)) bits, and retained/query geometry,
scalar arithmetic and structural construction work have separate admission
checks. Work bounds are logical estimates, not wall-time or process-RSS limits.

The three newly mapped `NativeRecordTests` methods are
`test_dense_events_and_hermitian_moments`,
`test_sampling_completed_marginal` and `test_reject_noncommuting_pauli`.
The first retains every original event, record and I/Z/X/Y assertion against
independently enumerated literal complex amplitudes. Sampling uses all 2048
original draws, seed739 and tolerance0.04, together with exact analytic masses;
Rust declares SplitMix64 words and exact conditional-ratio refinement rather
than PythonRandom stream identity. Each result reports its joint selected mass,
conditioning mass, entropy words, mass-query count and actual Gaussian sums.
The unchanged original three methods separately pass ordinary and optimized
CPython 3.12 with a freshly compiled pinned production extension. Their
build-capable scalar-test loader is replaced only by a read-only exact Gaussian
constructor; no test assertion, source or expected value is changed.

Additional exact-vector checks cover all eight common phases, complex relative
weights, dependent/zero labels, physical conditioning, cancellation, vacuum and
empty source sums. Other checks cover negative Hermitian moments, noncommuting
physical events, finite dimensions/storage/work/query/entropy budgets,
adversarial entropy exhaustion, deterministic zero-entropy draws, owned-result
lifetime and continuation of caller-owned random streams after failures.

```sh
cargo test --locked -p rmagna --test completed_records --test inherited_record_expansion
```

The current ledger has 69 verified, zero partial and 283 unmapped core cases,
with 82 required Rust witnesses and zero architecture-specific exclusions.
Strict complete parity still exits 2. Caller-supplied expansions receive no
phase-rank certificate. Event queries still rebuild Gaussian factorizations;
this change does not establish prepared-query caching, original InstrumentIR,
automatic runtime routing, complete M6 parity or paper timing/precision results.


### Complete explicit original-operation branches (#1004)

`OriginalInstrument` owns signed wire labels, named operations/records, a
normalized independent initial stabilizer state and declared callback metadata.
Construction and complete assignment admission precede callback invocation.
True records and XOR report flips remain distinct; callbacks receive only
ordered declared earlier reported parents, including duplicate declarations.
Each extraction invokes the actual callbacks again, while previously compiled
branches retain their own immutable operations, decisions and exact phases.

The explicit route lowers the actual branch into the existing coherent compiler.
Callbacks may emit measurement-free preparation, reset and discard operations.
Outputs follow declared wire order; old reset/discard wires become chronological
environment legs, and destructive X/Z readouts are contracted. Signed Pauli
projectors, parity phases in pi/4 units, original fault anchors and same-anchor
fault order preserve global phases. Typed origins keep generated emissions and
faults distinct from literal user operation IDs. Identity faults retain order
without requiring a live wire. Source/control metadata, emitted operations,
physical slots, lowered gates and exact query geometry have finite admission
limits; arbitrary callback computation and its returned allocation are caller
work, outside those limits.

`OriginalBranch` exposes direct coherent-network amplitudes and independently
projected owned side kets, branch probability, physical output Pauli moments and
coherent target projection weights with environments traced. Diagnostics come
from the actual underlying compiler; no cache or resource certificate is added
to arbitrary completed terms. Target terms can cancel or be subnormalized.

```sh
cargo test --locked -p rmagna --test original_instrument
```

The two mapped original `UnifiedTests` methods cover all eight record assignments
and every output/environment amplitude of the complex small instrument, plus
the Bell/reset output moments and target projection. Literal exact vectors are
independent of GF(2), Gaussian and path kernels. Both original methods separately
pass ordinary and optimized Python using the freshly built pinned native module.
Additional tests cover metadata admission, callbacks, lifetimes, phases, quotas,
fault order, immutable reuse and targets. The current ledger has 69 verified,
zero partial and 283 unmapped core cases, with 82 required Rust witnesses and
zero architecture-specific exclusions. Strict complete parity still exits 2.
Dynamic PhaseFeedback template reuse, online causal sampling, automatic Gaussian
caching, Python bindings, runtime integration and paper benchmarks remain
separate work.


### Static original-operation coherent trace (#1005)

`OriginalInstrument::compile_trace` retains physical measurement records instead
of fabricating a complete zero assignment. It rejects unresolved controls before
any callback. `OriginalStaticTrace::with_assignment` replaces the immutable
reference with named faults and XOR report flips. Sparse wire-lifetime histories
resolve reset/preparation/dead-wire semantics. Original anchor order survives
zero-gate operations; same-anchor faults retain their supplied order and phases.

Views accept ordered `OriginalRecordParity` rows and `OriginalRecordEvent`
conditions, including repeated names, constants and contradictory events.
`probability` returns a `CompletedProbability`; `output_moment` returns a signed
`CompletedMoment` and cannot be sampled. Only declared physical outputs carry
the requested Hermitian Pauli; records and chronological reset/discard
environments are traced. Original signed measurement offsets and report flips
are applied independently to retained parities and event outcomes.

The actual owned side expansion supplies `OriginalTraceResult::side`; completed
statistics count the real inherited ordered pairs. CCZ followed by all three
X readouts retains two side entries and four pairs for every original mass and
report flip. `OriginalTraceOptions` selects a supplied catalogue explicitly;
absence or a missing key uses the existing deterministic fiber policy. No
stabilizer simulator or Gaussian cache is introduced. Requested name bytes are
admitted before lookup or copying unknown identities into errors. Row/occurrence/physical
slot/gate/path/geometry/side/pair/query limits fail before their corresponding
allocations, leaving immutable references reusable.

```sh
cargo test --locked -p rmagna --test original_trace
```

The complete original12-trial seeded static method preserves both equivalent
input bases, all original operations, faults/flips, a retained under a XOR b,
and I/X/Y/Z output moments. Source-bound native tables are also checked with
independent literal exact matrices and every output/environment amplitude.
The three unchanged original methods passed both ordinary and optimized Python
against a fresh pinned production extension. The ledger has69 verified,
zero partial and283 unmapped methods, requiring82 successful Rust witnesses;
strict complete parity still exits2. Automatic Gaussian caching, optional dynamic
feedback, online causal integration, Python bindings and paper timing/precision
benchmarks remain separate work.


## Explicit prepared original-record geometry

`OriginalTraceView::prepare_records` owns one actual source expansion and every
ordered conjugate pair's support projection, reported boundary map and affine
Gaussian contraction program. Preparation fixes the fault/report assignment,
retained parities and event parities. Supply a complete reported `BitVector` of
event outcomes to each prepared probability or output-moment call. Event values
used at preparation do not select a branch. Changing event RHS or a compatible
commuting Hermitian output Pauli reuses these actual plans; no scalar result is
memoized. Duplicate, dependent, inverted and constant rows retain their order.
Zero coefficients, zero Gaussian references and inconsistent initial events do
not replace structural preparation with an empty or fabricated certificate.

`statistics()` reports actual successful support and pairing constructions.
Each result's `work` reports actual retained-plan applications and zero new
support/pairing factorizations in that pair evaluation. Unit controls instrument
the real `LinearFactorization::new` entry point: preparation makes positive
calls, retained evaluation makes zero calls, and the cold-route negative control
makes positive calls. Subsequent mass/sampling queries on the returned completed
distribution retain their existing API and are outside these preparation counters.

Cold source-entry, raw joint-path, pair, geometry and construction-work limits
remain in force before pair allocation. `PreparedRecordLimits` additionally
admits total retained storage before allocation and separately caps the path
kernel remaining after trace/event equations. This reduced-path cap is not the
cold raw-path cap or the native deferred engine's coordinate dimension.
`prepare_records_with_limits` can also bound the actual restricted source phase
quotient before constructing its resource expansion. The certificate and actual
inherited ordered-pair count remain those of the retained source, including the
two-entry/four-pair T and CCZ examples. Geometry scales with physical width times
path dimension; there is no square physical-wire equality mask.

The unchanged original support-cache method is compared with exact T|+> MX
masses, duplicate events (0,0)/(1,1)/(0,0), inconsistent events, typed invalid
shapes/noncommutation, genuine source-quotient and reduced-path failures, and the
complete-assignment comparator. All twelve original fixtures also compare
prepared/cold/dense/native values for both complex input bases and compilers,
all original reported events and I/X/Y/Z output moments. Additional controls
cover report offsets across 65 bits, complex fault phases, fixed wide support,
zero/cancelling sources, and reuse after quota failures.

This is explicit per-assignment preparation. Automatic eviction/caching,
cross-assignment decomposition reuse, runtime/Python integration, performance
campaigns and paper reproduction remain separate work. The ledger now contains
69 verified, zero partial and 283 unmapped core methods, with 82 required Rust
witnesses. Strict full parity remains incomplete and exits 2.

## Original static scalar network queries (#1009)

`OriginalStaticTrace::prepare_network_probability` and `prepare_network_moment`
close the physical trace and event geometry before selecting a final phase
resource. Evaluate an explicit retained family against immutable
`OriginalTraceView` assignments. Fault/report replacements use the original
insertion program; reported event outcomes remain separate ordered inputs.
The result is a scalar `NetworkValue` with its actual retained query-resource
quotient rank and term count. Preparation does not construct a coherent side
expansion or attach a side-entry certificate. Existing side and completed-record
APIs retain their own semantics.

The complete original twenty unused T/H/destructive-Z subcircuits plus the
unused deterministic record return exact probability one with native rank zero
and one term, including the original Y fault after t3 and flips m4/fixed. The
explicit side route still rejects that source at source quotient rank zero.
All twelve original static fixtures compare this scalar route with literal
matrices, complete branches and side/prepared-record traces under both initial
bases and compilers, every original event sector and output I/X/Y/Z moment.

Select the resource policy explicitly with `OriginalNetworkOptions::resource`.
`Catalogue` follows the existing certified-catalogue/fiber policy; `Native`
retains native selection and returns its failures directly. No catalogue is
implicit. For the original T/readout two-term contract, supply
`catalogue::builtin_phase_catalogue()` explicitly with native rank two and term
budget two. Selecting no catalogue requires a four-term Walsh certificate for
that same scalar; a two-term native budget is rejected rather than silently
switching to fibers. Empty events on the unused-T fixture need no catalogue:

```rust
let mut native = rmagna::phase::NativePhaseOptions::default();
native.selection.max_quotient_rank = 0;
let options = rmagna::instrument::OriginalNetworkOptions {
    resource: rmagna::instrument::OriginalNetworkResource::Native(native),
    max_terms: 1,
    ..Default::default()
};
let query = trace.prepare_network_probability(&[], &options, &arithmetic)?;
let view = trace.with_assignment(&assignment, &arithmetic)?;
let result = query.evaluate(&view, &rmagna::gf2::BitVector::zeros(0)?, &arithmetic)?;
assert_eq!((result.quotient_rank, result.terms), (0, 1));
```

Moment words use declared outputs first, then all named records in `records()`
order, with width `network_width()`. Other physical lifetimes carry identity.
Words must be Hermitian and commute with each event. Original record inversions
and assignment report flips change Z/Y signs, including joint complex
output/record correlations. Probability and signed moment families remain
distinct types.

`OriginalNetworkLimits` bounds event rows, actual joint reference paths and a
conservative packed-word estimate before the global-query constructors. Existing
metadata, path and event limits remain effective. The current scalar kernels
materialize packed physical-equality rows: their storage is quadratic in physical
width, explicitly admitted rather than described as path-linear. `geometry_words()`
reports the admitted upper estimate, not measured allocation or RSS. Source-bound
constructor instrumentation checks refusal before actual GF2 factorization;
65/129-bit output order, a 4097-wire storage refusal, vacuum, contradictory events,
strict native refusals and recovery are owning regressions.

These scalar primitives also support the explicit static boundary service below.
The coverage ledger contains69 verified /0 partial /283 unmapped cases, with82
required witnesses. Overall interface parity and paper throughput remain incomplete.

## Original direct static boundary tasks (#1010)

`OriginalStaticTrace::prepare_boundary_task` retains an `OriginalBoundaryTask`
with ordered reported-record postselection events and Hermitian physical-output
Pauli observables. Its service evaluates the actual global scalar queries against
compatible immutable `OriginalTraceView` assignments. `mass` is unconditional;
`acceptance` and the ordered signed `moments` include postselection. No implicit
normalization, coherent-side expansion, callback or assignment cache is used.

`OriginalRecordLayout` provides an admitted invertible change of the complete
reported-record space. Its independent postselection basis precedes a deterministic
trace complement. `transform()`, `inverse_transform()`, `to_virtual()` and
`to_records()` expose the actual maps; `postselection_values()` includes arbitrary
inverted-parity offsets. Dependent equations retain their RHS compatibility check.
Static feedback rank is zero. Classification does not inspect whether a record
is random: the original unused deterministic readout still contributes to trace
rank21 alongside the twenty unused T readouts. Four records with one independent
postselection row have rank tuple(1,0,3) and16 distinct coordinate images.

The direct `sample(view, rng, arithmetic)` adapter requires no sampled reports,
returns an empty reports map and consumes zero caller random words on success or
error. It computes exact joint masses rather than generating a trajectory.
Panicking random sources and unchanged SplitMix64 state exercise this contract;
the fresh original production reference also preserves Python Random state on
an actual T/readout task. Source controls must be rejected by `compile_trace`
before any callback is invoked.

`OriginalBoundaryOptions::network` preserves explicit catalogue/native selection
and the independent scalar query's physical path/event/storage caps. The original
T/readout requires an explicitly supplied builtin database for native rank2 and
two terms; native rank0 refuses that postselection. The unused-T task admits
rank0/one term after physical tracing. `final_resources` contains only actual
evaluated families. Incompatible redundant postselection returns exactzero
conditional values with only the real unconditional query receipt. An inconsistent
closed Gaussian returns its existing zero-work receipt(rank0,terms0), rather than
claiming a one-term expansion that was not evaluated.

`OriginalBoundaryLimits` separately admits records, original postselection rows,
named occurrences, observables, prospective query count, metadata, layout packed
words and aggregate task geometry before allocation. Prospective query admission
reserves mass, acceptance for nonempty postselection and each observable, including
families that incompatibility can later skip. Layout storage includes the full
coordinate transform/inverse and GF2 provenance. Task admission uses the same
real packed physical-equality geometry as the scalar kernels; that storage remains
quadratic in physical width. These are conservative upper estimates, not measured
RSS or substitutes for the explicit phase-resource limits. Real GF2-entry controls
prove refusal before either the layout or global-query constructor. Every new cap
has refusal/recovery controls, including exact word limits and65/129-bit boundaries.

```sh
cargo test --locked -p rmagna --test original_boundary
cargo test --locked -p rmagna --test original_network
cargo test --locked -p rmagna --test original_trace
```

All three original static BoundarySampling methods are mapped only after their
complete original assertions execute: virtual coordinates/redundancy, scalar
residual/zero postselection, and unused-T trace-before-resource. Both Rust compiler
strategies preserve them. All12 original static scenarios additionally compare
every sector and ordered I/X/Y/Z task moment with unchanged native tables, literal
exact matrices and complete branches under both equivalent complex input bases;
all1536 boundary amplitude checks remain. Fresh production native executes those
three original methods and four unchanged SingleTrace methods in normal/optimized
Python, with complete fixture equality and identity checks in finally on success
and deliberate failure. Only read-only public production scalar/layout adapters
replace build-capable testing helpers; no private testing extension is loaded.

The ledger now has69 verified, zero partial and283 unmapped core cases of352,
with82 required Rust witnesses and zero architecture-specific exclusions. Strict
complete parity still exits2. Structured/opaque feedback, retained-label
trace-before-resource tensors, cross-assignment Gaussian caching, Python bindings,
full original coverage and paper benchmarks remain separate work.


## Original packed GF2 byte oracles

`cargo test --locked -p rmagna --test original_packed_kernels` runs all 162
shape/density cases from `tests/native/gf2_kernel.cpp` at the pinned upstream
commit. The input fixture records the actual C++ `std::mt19937_64` stream with
seed 2026100409, LSB-first byte hex and explicit row widths. Rust regenerates
all input bits using the standard engine parameters and checks every case's
unconsumed next-word checkpoint. Duplicate prefix bounds consume fresh original
destinations and are deliberately retained. Expectations use independent
unpacked byte dot products, column XORs and transpose entries. Additional
checks cover width/padding errors, invalid selections, mutation atomicity,
65-bit rows in 72-bit destinations, ragged zero-extended parity, empty matrices,
and finite `usize::MAX` clipping/allocation rejection.

`packed_kernel_inputs.cpp` and the Rust case schedule are adaptations of that
upstream test under [MPL-2.0](https://www.mozilla.org/MPL/2.0/); the public Rust
implementation is independent. The fixture contains inputs only. To regenerate,
first verify the entire checkout with `reference.py verify` and use a new output
path. The pinned original C++ source SHA-256 is
`4e090ba87d4ac7d0b560096b6642d0eeeab8c8f43341b351021eeaba3dce408c`.
Compile the unchanged original baseline and the input adapter separately:

```sh
clang++ -std=c++17 -O1 -fsanitize=undefined -fno-sanitize-recover=all \
  -Wall -Wextra -I "$MAGNA/core/magna/native" \
  "$MAGNA/tests/native/gf2_kernel.cpp" -o "$OUT/gf2-original"
"$OUT/gf2-original"
clang++ -std=c++17 -O1 -fsanitize=undefined -fno-sanitize-recover=all \
  -Wall -Wextra -I "$MAGNA/core/magna/native" -I "$MAGNA/tests/native" \
  benchmarks/magna_reproduction/packed_kernel_inputs.cpp -o "$OUT/packed-inputs"
"$OUT/packed-inputs" > "$OUT/original_packed_inputs.json"
cmp "$OUT/original_packed_inputs.json" rmagna/tests/fixtures/original_packed_inputs.json
```

The adapter runs the unchanged original packed method and compares the complete
engine state after the input-only traversal. Its 576,873 packed checks and the
unchanged baseline's 646,357 combined checks are C++ UBSan observations; they do
not claim Rust sanitizer execution. The complete original combined method is
verified by these packed witnesses and the factor/quadratic witnesses below. The current ledger has
69 verified, zero partial and 283 unmapped core cases, with 82 required successful
Rust witnesses. Strict complete parity still exits 2. These correctness checks
do not establish paper-scale runtime, throughput or memory performance.


## Original factor certificates and quadratic restrictions

`cargo test --locked -p rmagna --test original_factor_kernels --test original_packed_kernels`
executes the complete 162 packed, 143 factor and 26 quadratic case schedule from
the same pinned combined original method. `factor_kernel_inputs.cpp` and both Rust
witnesses retain MPL-2.0 attribution. The new fixture stores only actual C++ inputs,
not expected factors, certificates, solutions or restricted coefficients. Its SHA-256
is `f3f1454a73578e50ac3085e20b130af30b133b4e09de9b5dfd9e5d54f3cb64ef`.
The prior packed fixture and all its inputs remain unchanged.

The remaining cases continue after exactly 708,504 random outputs. Only original
consistent-RHS branches consume seed coordinates. The complete sequence ends at
1,000,450 outputs with word-FNV64 fingerprint 9751379586251010270: start at
14695981039346656037, XOR each full engine word, then multiply by 1099511628211
with wrapping unsigned 64-bit arithmetic. The Rust stream checks every input bit,
coefficient and unconsumed per-case checkpoint. The C++ adapter executes the
unchanged combined method first and checks complete engine-state equality at
both the packed boundary and the final position.

Independent byte elimination, dot products and row combinations establish rank,
complete independent left/right kernels, every actual production reduction
certificate, consistent/inconsistent RHS values, seeded free coordinates and all
small affine solution sets. A reversible variable-coordinate adapter translates
native highest pivots to existing Rust lowest pivots; equation and certificate
coordinates retain their order. The literal equation x0 XOR x1=1 with zero seed
checks the distinct native (0,1) and default Rust (1,0) solutions explicitly.

The explicit full-certificate constructor admits exactly m*ceil(m/64) retained
packed words before reduction; N/N-1 quotas, malformed widths/padding, empty/tall
systems, contradictory equations and unchanged-input controls remain typed. The
default constructor still compresses tall provenance. Independent integer
polynomials check every original affine quadratic substitution, canonical upper
triangle, omission of only the resulting constant and all eight global phases.
Small exact Gauss sums add literal sum checks; phase-preserving defaults remain.

After verifying the pinned checkout with `reference.py verify`, regenerate into a
new output directory using the original-baseline command above and:

```sh
clang++ -std=c++17 -O1 -fsanitize=undefined -fno-sanitize-recover=all \
  -Wall -Wextra -I "$MAGNA/core/magna/native" -I "$MAGNA/tests/native" \
  benchmarks/magna_reproduction/factor_kernel_inputs.cpp -o "$OUT/factor-inputs"
"$OUT/factor-inputs" > "$OUT/original_factor_inputs.json"
cmp "$OUT/original_factor_inputs.json" rmagna/tests/fixtures/original_factor_inputs.json
```

The unchanged original C++ UBSan method checks 646,357 assertions. This remains
separate from safe Rust boundary and mathematical checks; Rust is not described
as C++-instrumented. The ledger has 69 verified, zero partial and 283 unmapped
methods, with 82 required Rust witnesses. Strict complete parity still exits 2.
Full public-surface reproduction and paper benchmarks remain incomplete.


## Complete original static circuit-file contracts

`static_circuit_contracts.rs` preserves every finite input and observable assertion
from the ten static methods in pinned `test_circuit_file.CircuitFileTests`.
Eight previously unmapped methods are promoted; the two existing measurement/CZ
mappings and their witnesses are retained, with the exact-source witnesses added.
The separate binding/config method keeps its existing mapping. The complete
atomic-control and native rational/replaced-view methods are mapped separately
below.

The test header attributes the original MPL-2.0 source. Python grouped
instructions lower to individual typed Rust operations. Resolved `BitExpr`
values replace versioned Python target lookups; the write versions are checked
before resolution. The existing `FileTask` inspection and
`rmagna-provenance-v1` fingerprints establish serializable descriptions and
stable independent Rust identity. They do not claim Python dataclass layout or
native fingerprint-byte identity. The nineteen source-located parser errors use
an explicit wording translation and the original mismatched correlated guard
also rejects. The exact conditional channel mass is 3/10.

The ten unchanged original methods were run against a fresh extension built
from the pinned source, with installed Stim 1.15.0 and zero skips. The portable
`rmagna/tests/fixtures/original_static_stim.json` records that actual Stim result:
the complete repeated circuit has six measurements and three qubits. Its SHA-256
is `c40f38af37d84193baf59cf79c14a45e9accfc704481dfd3c151b1ef60d65146`.
The Rust test reads the same source and checks both counts. To reproduce the
native comparison, use the pinned environment described above, put
`/path/to/pinned-magna/tests/core` on `PYTHONPATH`, and run
`python3.12 -B -m unittest -v test_circuit_file.CircuitFileTests.test_stim_subset_matches_record_count`;
Stim must be installed, and a skip is not a successful compatibility check.

```sh
cargo test --locked -p rmagna --test static_circuit_contracts
```

The full source-bound execution audit must pass all 82 mapped witnesses in
ordinary and optimized ledger modes. Strict complete parity continues to exit 2
because 283 methods remain unmapped. These finite contracts establish neither
complete frontend parity nor paper benchmark performance.

### Exact circuit parser resource stops

The complete original `test_expansion_budget_is_enforced` method is mapped to
`parser_resource_limits::original_expansion_budget_reports_exact_instruction_and_qubit_requirements`.
It preserves all original inputs and checks both repeat budgets, the exact sparse
width failure and source location, an explicitly raised width, and huge empty
repeats. The pinned production extension runs that unchanged method separately.

Eight Rust tests also cover all five owned structural resource payloads, zero
quotas, UTF-8 byte counts, operation-prefix and repeat locations, malformed input,
platform-width multiplication/addition overflow, and counts beyond `u128`.
Instruction admission uses arbitrary-precision complete counts before lowering;
`usize::MAX` is a real limit, never an overflow sentinel. These boundary tests
make no process-memory or paper-performance claim. The current ledger has
69 verified, zero partial and 283 unmapped core methods, requiring 82 successful
Rust witnesses; strict complete parity still exits 2.


### Original lossless circuit roundtrip and captured file identity

`circuit_roundtrip_contracts::lossless_roundtrip_and_resolved_repeat` preserves the
complete original commented source, including both MX(0.1) repeat iterations.
It checks exact text and file bytes, three records/two qubits, all three register
versions, the previous write captured by the later input, repeat locations and
line7, the final three-record affine parity, unique lowered operation IDs,
JSON-roundtrippable inspection and equal file-reload fingerprints. The unchanged
original native method is executed separately in a fresh pinned environment.

Rust resolves versioned register reads into owned `BitExpr` inputs and splits
some grouped source instructions into individual operations. Standard file I/O
writes `Circuit::to_text()` without reformatting; `FileTask` owns captured content
and serializable inspection with its independent `rmagna-provenance-v1` encoding.
These are functional substitutes, without Python dataclass or native hash-byte
identity claims. Releasing source owners and deleting the file leaves the loaded
snapshot's fingerprints and inspection intact. A new load of the deleted path
fails. A second test changes only the comment, then the readout probability,
then corrupts and deletes the path: fresh loads see those changes/refusals while
the original snapshot remains stable. Comment-only changes alter source identity
even when the circuit operations are unchanged.

Run `cargo test --locked -p rmagna --test circuit_roundtrip_contracts` for both
owning tests. Only the complete original roundtrip method is newly mapped. The
full source-bound audit requires82 unique Rust witnesses from84 declarations and
36 owning targets:69 verified, zero partial and283 unmapped original methods.
Strict complete parity still exits2; full public-surface and paper experiments
remain incomplete.

### Original atomic controller outputs and nonlinear observations

`atomic_controller_contracts::atomic_outputs_and_nonlinear_parity_information`
retains the complete original M0/1/2, XOR, detector, two-output external call,
XOR and CH source. It checks the causal nonlinear route, exactly two required
controller observations (rec0 XOR rec1 and rec2), the captured register0/version0
read before its version1 overwrite, distinct atomic outputs and both external
decisions in the final XOR. Parsing and causal preparation invoke no callback.

Rust retains required observations as the external operation's owned `BitExpr`
inputs; registers resolve at each read, and call/bit decision atoms identify
external outputs. `needs_history_sampling()` selects the causal route. These
replace Python analysis/target lookup objects. The Rust callback captures its observation log. The original unused
configuration dictionary has no separately claimed Rust config API; Python
object/config ABI is not claimed.
The unchanged original native method is executed independently in the pinned
environment. Its explicit callback input (0,1) is exercised through Rust's public
`CausalProgram::new_stabilizer`/`resolve` APIs using the original source and the
normalized computational input q2=1, q0=q1=0. All four combinations of compiler
and fixed/cold causal strategies make exactly one call with inputs/outputs0/1,
retain history mass1 and resolve the two decisions and final XOR to0,1,1.
Record parities use requested observations; decisions use `resolve_expression`.

Run `cargo test --locked -p rmagna --test atomic_controller_contracts`. Only this
complete original method is newly mapped. The complete source-bound audit
requires82 unique witnesses from84 declarations and36 targets:69 verified,
zero partial and283 unmapped. Strict complete parity continues to exit2; full
public-surface reproduction and paper benchmarks remain incomplete.

### Original nonuniform weighted Z importance law

`weighted_noise_contracts::deterministic_nonuniform_and_importance` preserves the
complete original probability1/3 event, X/Z conditional weights0/1, proposal
scale2, seed14 and40 draws. Both compiler strategies observe identity and Z,
with exact physical/proposal masses2/3,1/3 and1/3,2/3 respectively and likelihood
ratios2 and1/2. Zero X/Y alternatives are never drawn and their prescribed
physical/proposal masses are exactly zero. There are no report-flip actions.

Rust's canonical `PAULI_CHANNEL_1(0,0,1/3) 4` retains all XYZ alternatives: zero
X, zero Y, and Z mass1/3. The actual compiled Pauli word is Z on physical qubit4.
The native string anchor `original` is represented by an owned typed operation0
address with source label `original`, line1/column1 and no repeat coordinates;
every original channel and chosen Z action retains that address. Canonical Z
is alternative2 rather than the native two-channel index1. SplitMix64 supplies
the independent Rust seed14 stream; the forty native and Rust trajectories are
not claimed equal. The unchanged original weighted-noise method is run
separately against a fresh pinned production native environment.

Run `cargo test --locked -p rmagna --test weighted_noise_contracts`. Only this
complete original method is newly mapped; all remaining weighted-noise gaps
remain explicit. The full source-bound audit requires82 unique witnesses from
84 declarations and36 targets:69 verified, zero partial and283 unmapped.
Strict complete parity still exits2; full interface parity and paper benchmarks
remain incomplete.


### Original unit-scale and effective deterministic endpoint invariance

`weighted_noise_contracts::unit_scale_and_effective_deterministic_endpoints`
retains the base zero-X qubit0 site, forced-Z qubit1 site and record0 report
flip probability1/5. It also retains all three effective physical rates0,1/7,1.
The effective ensembles are explicit parsed X_ERROR/Z_ERROR/M probabilities,
including replacement of the originally zero/one rates. Original source roles
`zero`, `one`, `variable` map to typed operations0/1/2 and their captured
line1/2/3 addresses; native `m0` maps to record0. Metadata checks preserve each
X/Z/report action, rate and source identity. This is an explicit finite input
representation, without a native `physical_rate` keyword or string-ID ABI.

Both compiler strategies compare complete physical and configured scale1 draws,
including their exact probabilities, likelihood and entropy count, after each
of40 seed26 draws for all four ensembles. Their SplitMix64 states must agree
after every draw. Effective rates0/1 also preserve the original seed17 single
draw against scale100, with exact empty/all-selected choices, likelihood1,
zero entropy and unchanged stream state. Genuinely stochastic ensembles reject
scale100 rather than clip their proposals. Rust stream equality is internal;
no equality with Python Random trajectories is claimed. The unchanged pinned
original method is separately run against a fresh native environment.

Run `cargo test --locked -p rmagna --test weighted_noise_contracts`. Only this
complete original method is newly mapped. The ledger requires82 unique Rust
witnesses from84 declarations and36 targets:69 verified, zero partial and283
unmapped. Strict complete parity continues to exit2; full public-interface
parity and paper benchmarks remain incomplete.


### Owned control analysis and provenance-safe circuit views

`Circuit::control_analysis()` returns owned resolved expressions for every
`RegisterVersion { register, version }`, including overwritten writes. Unknown
versions return `None`; a supplied zero `BitExpr` remains present and does not
fall back to the parsed value. `ControlAnalysis::from_expressions` and
`with_expressions` own their maps and leave the parsed circuit unchanged.

`Circuit::view()` creates an owned `CircuitView`; `CircuitView::from(circuit)`
can consume the circuit without cloning its parsed source/operations. An
unchanged view provides `parsed_circuit()` for the existing compiler/export
APIs, plus guarded `format_version()` and `to_text()`. Replacing operations or
analysis unconditionally removes parsed provenance, even for identical values
or a subsequent return to original content. The edited data remain inspectable
and `source_snapshot()` retains the original source. It is explicitly an
original snapshot, not serialization of the edited view. This slice adds no
general programmatic instrument compiler.

`circuit_views::native_rationals_and_replaced_views` retains the complete pinned
method: all five exact rational literals, original M0/NOT source, truncated
operation rejection with the no-parsed-form diagnostic, and explicit zero
ctrl0/version0 analysis replacement. Additional owning regressions cover all
three register versions, unknown versions, caller/source ownership, identical
operation/analysis edits, malformed inspection-only data and source snapshots
after releasing original owners. The unchanged parsed view still compiles under
both strategies. Typed resolved expressions and explicit provenance replace the
native dataclass/string-target representation, without an object-ABI claim.

Run `cargo test --locked -p rmagna --test circuit_views`. Frontend validation
still compares all31 tasks/63 circuit files; `make test-magna-task-json` and
`make test-magna-controller-json` exercise the strict JSON feature matrices.
Only this complete original method is newly mapped; all15 original circuit-file
methods are now mapped. The full source-bound audit requires82 unique witnesses
from84 declarations and36 targets:69 verified, zero partial and283 unmapped.
Strict complete parity still exits2; full public-surface and paper benchmarks
remain incomplete.


### Exact conditional channel laws and shared physical rates

`ConditionalSiteLaw::new(channel_count, occurrence, weights)` owns the exact
occurrence probability and explicit conditional channel weights. Every declared
channel needs one weight in [0,1], and weights must sum exactly to one even when
occurrence is zero or one. Zero weights are valid; weights are never implicitly
renormalized. Typed `ConditionalLawError` values distinguish channel counts,
occurrence/weight/rate errors, nonunit sums and canonical-model resource errors.

`NoiseModel::from_conditional_laws(&laws, Some(rate), &options)` constructs owned
absolute categories with identity followed by the original channel indices,
including zero-weight slots. The shared rate replaces every occurrence, so a law
with original occurrence zero and weights(0,1) activates only channel one under
rate 1/3. `None` uses each
law's original occurrence. The laws remain available for reuse at other rates;
an absolute zero-mass category alone cannot recover their conditional weights.
Denominator limits apply to the resulting canonical categories through the
existing model constructor, and configured importance sampling uses that model.
Channel actions remain the caller's catalog, without a general instrument compiler.

`conditional_noise_laws::native_invalid_weights` retains the complete original
two-channel vectors(1),(1,1),(-1,2) at occurrence one, requiring specific typed and
actionable count/sum/negative-weight errors. The unchanged pinned native method
is separately executed in a fresh verified reference environment. Additional
owning regressions cover empty/zero/mismatched channel counts, raw zero
fraction denominators, below-unit sums, valid zero weights, source ownership,
and zero/one-occurrence conditional distributions under shared rates 0,1/7,1.
They check exact identity/channel masses, scale-two joint likelihood tables,
scale 100 deterministic endpoints with zero entropy and unchanged stream state,
nonendpoint scale rejection, and rejection/recovery at the exact five-bit
canonical denominator 21 boundary. Rust draws use explicit SplitMix64 states;
no Python Random trajectory or native action/object ABI identity is claimed.

Run `cargo test --locked -p rmagna --test conditional_noise_laws`. Only the
complete original invalid-weights method is newly mapped. The complete ledger
requires 82 unique Rust witnesses from 84 declarations and 36 targets: 69 verified,
zero partial and 283 unmapped. Strict complete parity still exits 2; broader M6,
full public-interface and paper benchmark reproduction remain incomplete.


### Immutable reported-condition instrument views

`CompiledInstrument::with_reported_conditions` returns an opt-in owned view
with additional `(BitExpr, bool)` reported-record parity predicates. It reuses
the validated causal condition lowering, appends to existing source
`POSTSELECT` constraints and shares the original query caches and preparation
limits. The original instrument and caller-owned conditions remain independent.
Acceptance, output densities and Pauli moments are unnormalized event masses;
there is no division by event probability or normalized state construction.
Ordinary reported probabilities, support and sampling continue to exclude
selection predicates. Prescribed faults and report flips retain their meaning.

`reported_condition_views::native_entangled_trace_and_postselection_are_distinct`
retains the complete original `SingleTraceTests` method alongside its existing
`original_trace` witness. The original fixture starts in `|+0>`, applies T0 and
CX0,1, destructively measures X1 as record `a`, and retains output0. Its total
mass is exactly one, and unconditional X/Y/Z moments are zero. Each record
sector has mass one-half, signed X and Y moments of `+sqrt(2)/4` and
`-sqrt(2)/4`, and zero Z moment. Native `x=z=1` denotes Hermitian Y, including
its phase. Both sector values are retained and cancel exactly.

Four owning integration tests cover both compiler strategies and Cold, Trace,
FixedFibers, FixedCatalogue and Native query policies. They additionally check
literal analytical densities, condition ownership, inherited acceptance,
constant/dependent/contradictory predicates, invalid records and decisions,
source-postselection equivalence, exact prescribed fault masses and report
flips, plus shared probability/density/moment cache reuse and cap recovery.
No callback or stochastic sampler is invoked to establish these contracts.

Run `cargo test --locked -p rmagna --test reported_condition_views`. The
unchanged original native method also runs against a freshly compiled pinned
production extension, with original and Rust fixture inputs retained before
execution; additional exact native sectors pin the Y convention. This extends
an already verified method and does not promote another unmapped case. The
ledger requires 82 unique witnesses from 84 declarations and 36 targets:
69 verified, zero partial and 283 unmapped methods. Strict complete parity
continues to exit 2; broader single-trace, programmatic IR and paper-result
reproduction remain separate.

### Complete original scientific-ratio rounding loops

`original_ratio_rounding` retains both complete original numerical methods:
350 `Random(20260927)` rational inputs (including both scalar powers) and
237 `Random(5641)`/midpoint input pairs with all three sign/power variants,
giving 711 large-rational comparisons. The 27 midpoint cases retain both tie
parities and one-integer-unit neighbors; coefficients extend to 5000 bits.
Each Rust assertion constructs the exact rational with its full binary exponent
before `approximate_real`, then converts the Rust [1,2) scientific mantissa to
native [0.5,1) by exact division by two and adds one to its exponent. Expected
mantissa bits and exponents must match exactly, including signed extreme inputs.

The portable `rmagna/tests/data/original-ratio-rounding.json` contains all inputs,
expected values, pinned commit and original test-source hashes. Host paths,
runtime/compiler identities and production/helper/generator hashes belong to
the separate generation receipt. The complete unchanged original native methods
are independently executed with their build-capable dependency loader replaced
by a forwarding proxy to the existing read-only helper. Its observed 712 calls
and 1061 input/result pairs match the generator inventory exactly.

Use the Python executable/version/ABI of an already-built matching test helper,
with a separately built production extension in the verified pinned source:

```sh
python -B benchmarks/magna_reproduction/original_ratio_rounding_vectors.py \
  --upstream /path/to/pinned-magna \
  --helper /path/to/native-testing/SOURCE_DIGEST/_native_testing.cpython-312-darwin.so \
  --helper-record /path/to/admitted-helper.json \
  --out /path/outside-input-trees/ratios.json \
  --receipt /path/outside-input-trees/ratios-receipt.json
cmp /path/outside-input-trees/ratios.json rmagna/tests/data/original-ratio-rounding.json
cargo test --locked -p rmagna --test original_ratio_rounding
```

The external helper record is a local admission of an existing binary, not a
portable fixture or a build command. Required fields are `helper.path` and
`helper.sha256`, `runtime.sha256` (the resolved Python executable), the exact
`recorded_python_version`, `loader_FLAGS`, `source_cpp_hpp` (relative source paths
mapped to objects with `sha256`), `shared_libraries` (objects with `resolved`
and `sha256`), and `source_root` (the helper's original source tree). These must
be obtained from the existing helper's build provenance. The generator checks
every listed native source against the pinned manifest, recomputes the original
loader's source/runtime digest without importing that loader, and checks the
read-only binary identity before loading it. A record asserts build provenance;
the generator cannot authenticate a fabricated record. It never builds a helper
or imports `tests.support.native_testing`. Outputs must be fresh and distinct,
outside the upstream, helper and Rust input trees, including resolved aliases.
It rechecks sources and binary identities even after capture fails.

When these two methods were added, the source-bound ledger reached 67 verified,
zero partial and 285 unmapped methods, requiring 80 unique Rust witnesses from
82 declarations and 35 targets. Strict complete parity still exits 2. Other
numerical failures, general programmatic IR and paper benchmarks remain separate.


### Original residual identity and invalid weighted-noise scales

`weighted_noise_validation::zero_and_identity` retains the complete original
seed3 exclusive vectors(0,1) and(0,0). Native label1 becomes Rust alternative1;
native label-1 becomes the explicit identity slot and no selected fault.
Canonical categories are identity followed by the original alternatives:
(0,0,1) and(1,0,0). Both draws have exact unit physical/proposal mass and
likelihood, zero entropy and unchanged shared Rust SplitMix64 state3.
Exclusive all-zero masses leave residual identity one; they are distinct from
conditional all-zero weights, which correctly fail the unit-sum requirement.
All four literal uniform quarter intervals additionally cover the exact
nontrivial law with exclusive masses1/4,1/2 and residual identity1/4. Assertions
retain every choice, mass and entropy count without statistical tolerance.

`weighted_noise_validation::invalid_scales_and_scaled_support` preserves all
original tokens0,-1,True,nan,inf,1/0. Direct rational/scale checks use typed
errors, while the public CLI `--noise-proposal-scale` reports structured JSON
argument failures for dynamic text. Unsupported `--proposal-rate` rejects as
the Rust configuration counterpart of native `proposal_rate`; no Python
keyword binding is added. Original integer scales3 and4 at occurrence1/3
reject with `NoiseError::ScaledProbability { site: 0 }`, including the exact
support-losing boundary. The original conditional law accepts scale2, then a
genuine `NoiseModel::from_conditional_laws(..., Some(1/2), ...)` rate replacement
rejects scale2. Original occurrence1/3, weights(1) and model remain unchanged.
A valid public CLI scale2 control confirms the ordinary configuration works.

Run `cargo test --locked -p rmagna --test weighted_noise_validation`. Both
unchanged original methods are separately executed with a fresh verified
production extension and the identified existing read-only test oracle, without
the original build-capable loader or reference writes. Rust uses explicit
identity/fault indices, exact typed models and structured CLI errors; no equality
with native Python Random trajectories or object/keyword ABI is claimed.

Only these two complete methods are newly mapped. All five finite original
`WeightedNoiseTests` methods are now mapped; the separate original
`NativeNoiseStreamTests` range protocol is covered separately by the sequential
noise-stream witness below.
The source-bound ledger requires82 unique Rust witnesses from84 declarations
and36 targets:69 verified, zero partial and283 unmapped original methods.
Strict complete parity still exits2. General programmatic IR, broader M6 and
paper-result reproduction remain separate.

## Witness output admission

Witness and receipt destinations must be fresh and distinct after resolving
parent-directory aliases. Existing files, directories and symlinks, including
broken symlinks, are refused before native capture. Destinations inside the
resolved upstream or Rust input tree are also refused. The ratio generator
additionally protects the admitted helper's source tree and binary directory.
Destination parents must already exist; a symlink to an ordinary output parent
is allowed when its resolved destination remains outside every input tree.

The shared contract covers `original_ratio_rounding_vectors.py`,
`original_noise_reference.py`, `native_core_contract_reference.py` and
`native_core_reference.py`. The historical noise and core-contract entrypoints
retain their original numerical loops. Noise writes one JSON file; core-contract
capture writes a fresh directory containing the scenario families, receipt and
upstream license. The latter reads only the literal `dense` and `exact` oracle
definitions, without importing the original test module or its build-capable
loader. Existing mathematical fixtures and coverage mappings are unchanged:
at the admission-only change the ledger retained 72 verified and 280 unmapped methods,
with 85 unique Rust witnesses from 87 declarations across 37 targets.

The native-core fixture retains its original producer hash and numerical values.
`rmagna/tests/fixtures/native_core_producer.py.source` is the authenticated,
data-only snapshot of that historical producer, rather than an executable
entrypoint. Rust verifies its original identity, and a Python regression compares
every numerical function's AST with the current generator. This keeps fixture
provenance intact when CLI destination admission changes.

Run the admission regressions without native extensions:

```sh
python3 -B -m unittest discover -s benchmarks/magna_reproduction -p test_witness_paths.py
python3 -O -B -m unittest discover -s benchmarks/magna_reproduction -p test_witness_paths.py
```

## Original sequential noise stream

`original_noise_stream_vectors.py` captures the complete original
`NativeNoiseStreamTests.test_original_randrange_stream_and_exact_weights`
method using the pinned production native extension. It extracts the
unmodified class AST rather than importing the upstream test module, whose
unrelated imports can access a build-capable test helper. All 960 original
finite assertions run: 480 fault/flip/exact-weight comparisons and 480 full
native/reference Python random-state comparisons. The capture independently
checks all 3,076 ordered range requests/results and each draw's tape position.

Build the pinned production extension first, then use fresh destinations
outside upstream and Rust input trees:

```sh
python3 -I -B benchmarks/magna_reproduction/original_noise_stream_vectors.py \
  --upstream /path/to/magna --out /tmp/original-noise-stream.json \
  --receipt /tmp/original-noise-stream-host.json
python3 -I -O -B benchmarks/magna_reproduction/original_noise_stream_vectors.py \
  --upstream /path/to/magna --out /tmp/original-noise-stream-O.json \
  --receipt /tmp/original-noise-stream-O-host.json
cmp /tmp/original-noise-stream.json /tmp/original-noise-stream-O.json
```

The portable fixture retains source identities and the original test source;
the separate host receipt binds the producer, native binary and fixture bytes.
Destination admission precedes reference loading. Source and native hashes are
checked even if capture or an original assertion fails. Offline corruption
controls exercise a wrong oracle with the correct range protocol, existing
files/links/aliases, and changed inputs on failed captures in ordinary and
optimized Python. Rust replays the provided range tape; it makes no Python RNG
implementation claim. Neither dynamic instruments nor paper experiments are
completed by this finite protocol.

The complete original finite stream method is mapped to
`sequential_noise::original_randrange_stream_and_exact_weights`. The current
ledger totals are 73 verified, 279 unmapped, 86 unique Rust witnesses,
88 declarations and 38 targets. Strict complete parity continues to exit 2.


## Original phase injection and raw-resource admission

The complete pinned PhaseInjectionTests.test_exact_native_injection method is
covered by original_phase_injection. The unchanged original C++ test runs with
UBSan; an independent C++ std::mt19937 producer fixes the seed1729 32-bit stream,
48306 draws and all 2720 tensor inputs. Rust reconstructs every selected core
pointwise and checks 37760 exact amplitudes across 800 base tensors and 1920
updates. Prepared boundary expansions also check actual shared-map pullbacks;
certificate, signature-axis and section storage remain frozen across updates.

Controls include n0/n1, the two-T tie, seven dependent axes contracting eight
terms to two, an explicit coefficient-zero raw tensor before resource selection,
scalar/selection failures and recovery. A library unit test calls the real
internal attempt on a valid nonminimal two-coordinate constant/unit certificate;
no fabricated certificate or mock selector is used. Twelve independent C++
MT19937 checkpoints extend through one million draws.

The optional reference scratch-byte cap applies the portable formula described
in rmagna/README.md before pairing and the term-count tie. The original 4096-byte
control has a necessary 11424-byte charge and retains the four-term resource.
The exact 11424 boundary reaches the tie; the previous 512 logical-word cap is
kept as its own accounting model. This finite formula excludes C++ live tables,
entries and ABI overhead and does not measure Rust allocation. The CLI reports
the charge of the actual selected query, whose quotient may be smaller than the
raw circuit. Absent settings retain previous JSON shapes and all three prior
query-family fingerprints; explicit zero and full-u128 caps remain distinct.

Only this complete original method is newly mapped: 77 verified,
275 unmapped, 93 unique Rust witnesses from 95 declarations across
42 targets. The strict complete-parity audit must still exit 2; general
upstream parity and paper-result reproduction remain incomplete.

### Raw Clifford-radical absorption

The production PhasePathTensor::absorb_clifford_radical API now contracts only
directions invisible to both the physical map and actual non-Clifford quotient,
then safely repeats after path reduction. No resource is constructed during
absorption. Arbitrary complex scalars, quadratic/parity phases, noninjective
labels and physical row order are retained. Width, stage, declared-work,
logical-geometry and scalar errors leave the borrowed input unchanged.

The attributed original_global_phase192.json fixture retains every actual input
from seed26091484, n0..7 and24 trials of the pinned original primary method.
Its module SHA256 is
b9d596e34dd777a83ac9aa8feb81e4a246d56bd4fae9db9be663f091927d6b50.
The fixture includes complete complex amplitudes and coherent norms. The Rust
witness checks literal input sums, absorbed amplitudes, actual catalogue and
no-catalogue native resources, all expanded amplitudes and every pairwise norm
cross term. Generic384 complex-coefficient inputs provide additional fresh
coverage; their seed2609148401 does not claim byte identity with an earlier
private scratch prototype. Both fixtures use the upstream MPL-2.0 attribution
and the full license in rmagna/tests/fixtures/original_many_record_input.LICENSE.

Run cargo test --locked -p rmagna --test original_radical_absorption.
Additional production tests cover joint visibility, repeated reductions, exact
zero/empty inputs, 192 packed logical coordinates with cancelling odd axes,
193-bit ordered physical labels, typed quota boundaries, scalar overflow and
immutable retries. The three-path rank-two example reaches one path and a
rank-zero one-term final resource; selecting first rejects the same rank cap.

Only test_actual_absorption_and_decomposition_against_independent_dense_sums is
newly mapped. The separate complete exception/certificate method stays unmapped:
native reports initial needed two, while the current Rust selector reports the
first rejected direction, needed one. Full native certificate dictionaries,
Python ABI, complete native heap accounting, original-IR integration and paper
performance remain separate gaps. This stage recorded78 verified,274 unmapped,
94 unique Rust witnesses from96 declarations across43 integration targets.


### Original raw phase admission

Run `cargo test --locked -p rmagna --test original_raw_phase_admission`.
The fixture `rmagna/tests/fixtures/original_phase_decompositions.json` preserves
all 12426 original bytes of `core/magna/data/phase_decompositions.json` at
commit `56847478c840395735146ef1e1ccdc3d8aedc10f`, SHA256
`81b0487232c624b202c1ecd53123980ec29ada377599395c0c18f92d98ccac76`.
Its adjacent NOTICE identifies the original MPL-2.0 source and bundled license.

The public JSON parser certifies all fifteen original entries; the witness
also reconstructs every certificate independently over all its assignments.
Changing the original first unit coefficient from one to two, or appending
the original first entry again, rejects without publishing staged entries.
Valid catalogues remain usable after refusal. T products on one through six
coordinates use genuine catalogue/product routes and retain every one of the
126 literal normalized, globally phased complex amplitudes
`omega^(3+popcount(y))*sqrt(2)^(-n)`. Every ordered pair of actual emitted
stabilizer terms contributes to the coherent norm, which is exactly one.

The second complete original method retains n2/mask4 padding refusal and the
one-coordinate quadratic upper diagonal refusal through real typed public
constructors. Valid counterparts, unchanged source values, raw zero-phase
absorption/selection/expansion and successful retries are checked.

Only `test_database_exact_reconstruction_and_product_identification` and
`test_malformed_dimensions_and_zero_phase_conventions` are newly mapped.
This stage recorded80 verified,272 unmapped,96 unique Rust witnesses from98
declarations across44 integration targets. The separate complete native
exception/certificate method still reports needed two versus Rust's first
rejected direction, needed one, and remains unmapped. Python ABI, complete
native heap accounting, original-IR integration and paper performance remain
separate gaps; the complete reproduction is still unfinished.

### Original branches after Clifford-radical absorption

Run `cargo test --locked -p rmagna --test original_absorbed_branches`.
The complete pinned original method
`test_original_ir_exceeds_fixed_budget_and_succeeds_after_native_absorption`
is now exercised through real original-IR collection and
`OriginalBranch::compile_after_absorption` under both compiler strategies.
The new certificate projects actual records and absorbs hidden Clifford paths
before selecting its explicit branch resource. Both outcomes retain exact
probability one half with rank zero, one certified/emitted term and one
ordered probability pair. The existing source-before-projection route remains
unchanged and still refuses the same restricted source expansion.

An actual X fault after T2 and before Tdg2 preserves trace probability one half,
but the new branch certificate rejects rank zero and reports rank two under
relaxed bounds. Independent physical gates check all branch amplitudes and full
coherent norms. Further regressions cover impossible records, zero-term/pair
zero certificates, output/environment chronology, reported versus true feedback,
stored decisions without callback replay, global phases and immutable recovery
after path, projection, geometry, stage, work, term, pair and scalar refusals.

Only this whole original method was newly mapped at this step. Its scope was81 verified,
271 unmapped,98 unique Rust witnesses from100 declarations across45 integration
targets. The strict complete-parity audit must still exit2. The separate native
exception/certificate needed-two versus needed-one policy remains unmapped.
General original-IR coverage, full native certificate serialization, Python ABI,
complete heap-byte accounting and paper performance remain separate gaps.

The additional six-wire balanced CCZ/Z circuit has zero all-X event amplitude
and probability but a nonzero absorbed tensor with quotient rank six. Both
compiler strategies and both explicit resource policies retain their actual
resource and nonempty coherent states; the full ordered-pair norm cancels to
zero. A rank-zero compile cap still refuses, and a valid retry succeeds.
Only an explicit zero coefficient after projection/absorption skips resource
selection. This additional frontend regression does not map another upstream
method or introduce an implicit zero-detection/normalization policy.


## Exact retained-record mass draws

Run `cargo test --locked -p rmagna --test original_record_sampling`.
The complete original `test_commuting_kernel_includes_joint_parities` now has
an actual original-IR Rust witness under both compilers. The odd XOR phase
followed by destructive X readouts retains exact masses `(2+sqrt2)/4` at00
and `(2-sqrt2)/4` at11, with zero mass at01/10. Native and Catalogue policies
produce four and two coherent mass terms respectively, with the same law.

`OriginalRecordProbabilities::prepare_affine_sampling` constructs an immutable
conservative affine support bound and relabels canonical mass terms without
changing their coefficients/quadratics. This witness has offset0, independent
direction3 and dimension1. Each draw makes one conditional coordinate query,
returns only00or11, reports exact label/total masses and counts actual Boolean
callback bits. Mass terms are summed, never squared or sampled as a positive
mixture. No record truth table or complete side resource is constructed.

Further tests cover report inversions,129 repeated rows, nonpoint terms,
complex overlaps and canceled labels, variable phases, uniform/deterministic
and zero/invalid laws, immutable preparation/draw quotas, scalar refusal and
valid recovery. A two-coordinate nonuniform law proves that entropy exhaustion
counts the actual prefix across coordinates and never overconsumes the source.
The unchanged original method passes with a fresh production native extension
and identified existing helper in normal and optimized Python; a genuine
returned-mass sign mutant is rejected. Independent rational physical gates
check all four complex amplitudes and coherent norms.

Only this complete original method is newly mapped. Current scope is82 verified,
270 unmapped,99 distinct Rust witnesses from101 declarations across46 targets.
The strict complete-parity audit must still exit2. General native commuting-axis
certificates, Python RNG/class ABI and throughput/paper parity remain incomplete.

### Original scientific scalar-ratio contracts

`original_scalar_ratios` maps exactly the four complete
`NativeFileRuntimeTests.test_scaled_scalar_ratios_*` methods from the pinned
`tests/core/test_file_native.py`. The original file SHA256 is
`b078965d22ae894eb7b1bb9d16000d49ae43f7ccd5727074d05802d7b572e4a1`;
the existing identified helper source SHA256 is
`87aeaf19cfcdfb7223b65a4acb43556bf8a2540f0ca6ca8acdaf5966c5b4a24e`.
The four unchanged methods also run independently through a freshly built
identified helper in normal and optimized Python; a returned-native-mantissa
sign mutant is rejected. The original build-capable Python loader is not used.

The Rust export rounds only the coefficient ratio, then combines original binary
powers in wide arithmetic. Literal native tuples cover both signs of the
underflowing `9*2^-1160`, exponent difference `-2,000,000`, zero and a positive
million-scale exponent. A 512-bit work budget admits these separate powers while
the same cap refuses their expanded rational field representation.

All three native half-even ties retain their exact expected mantissa bits.
The 120-step Pell inputs and independently checked expected bits are pinned in
`rmagna/tests/data/original-scalar-ratio-reference.json`. Its 600-digit Decimal
oracle uses the large unit and reciprocal norm-one identity, avoiding the
original subtractive-cancellation formula. Additional tests preserve negative
numerators, reject nonreal/nonpositive denominators even for zero numerators,
bound coefficients/intermediate work, permit immutable retries and check final
exponent overflow and cancellation across intermediate i64 limits.

Current coverage is 86 verified and 266 unmapped original methods, with zero
partial or architecture-specific exclusions. All 103 distinct witnesses from
105 declarations across 47 targets must actually execute in the source-bound
audit. Strict complete parity still exits 2. Other original file-native methods,
Python tuple/class ABI, binary64 after scaling, defaults, performance and paper
precision curves remain outside this finite mapping.

## Original global signed-mass draws and seed replay

The three complete private-native methods in pinned `test_file_native.py`
(SHA256 `b078965d22ae894eb7b1bb9d16000d49ae43f7ccd5727074d05802d7b572e4a1`)
map to the retained owner's private `original_contracts` library tests:
`test_affine_mixture_big_boundary_and_reproducibility`,
`test_exact_irrational_signed_global_marginal`, and
`test_complex_terms_cancel_before_sampling`.

Run `cargo test --locked -p rmagna --lib original_contracts` for three tests.
The fixtures preserve all 256 wide seeds plus exact replay, all 1024 signed
seeds with the original 0.035 frequency tolerance, and ten deterministic complex
cancellation draws. Every draw checks exact selected/total mass, independent
support dimension, conditional-query count, and actual callback-bit consumption.
The complex control distinguishes the true linear total one from the incorrect
sum of individually squared coefficients three. Raw terms remain private.

The unchanged original methods are separate native-reference checks, using
the pinned production core and identified test helper rather than the original
build-capable loader. Returned-word mutations must fail all three methods.
Rust uses caller-owned SplitMix64 Boolean bits; native MT stream identity,
signed-seed ABI refusal, general input validation and paper throughput remain
outside this finite sampling contract.

This increment has 89 verified and 263 unmapped original methods, zero partial
or architecture-specific exclusions, and 106 distinct witnesses from 108
declarations across 47 integration targets plus the library harness. The strict
source-bound audit must execute all mapped assertions and still exit 2 because
overall parity is incomplete. The library witness parser also has positive
registration and qualified-run controls and explicit refusal cases; synthetic
transcripts in its Python tests are parser fixtures, not execution evidence.

## Original identical-irrational scaled ratios

The complete pinned `NoiseNumericFastpathTests` method
`test_identical_irrational_coefficients_and_invalid_denominators` in
`tests/core/test_noise_numeric_fastpaths.py` (SHA256 `80169c9ceed6deecd8cd81a99d6ccbd9f0aabc0aff13bdfb8f5564ccdb152855`)
maps to `original_identical_irrational_coefficients_preserve_scaled_ratios_and_refusals`
in `original_scalar_ratios`. Run it with:

```sh
cargo test --locked -p rmagna --test original_scalar_ratios \
  original_identical_irrational_coefficients_preserve_scaled_ratios_and_refusals -- --exact
```

Both original pairs use `c = 3 - 2*sqrt(2)`, whose positivity and nonzero
value follow from `9 > 8` and the conjugate norm one. The exact Rust outputs
`(1.0, -2000000)` and `(-1.0, 100)` match the original frexp tuples
`(0.5, -1999999)` and `(-0.5, 101)`. The test retains both original
zero-numerator refusals for negative `c` and complex `1+i` denominators,
with distinct typed errors. Inputs remain unchanged and sufficient-budget
retry succeeds after an 8-bit work budget refuses. The identical 128-bit
limit admits compact export and refuses expanded million-scale scalars.

The whole unchanged original method also runs through a freshly built pinned
core and identified native helper in normal and optimized Python, with no
original build-capable loader import. A returned-mantissa sign mutant must
fail the original assertions. This promotes exactly one original method;
four existing mappings receive only the owning file hash refresh. Current
coverage is 90 verified and 262 unmapped, with zero partial or architecture-
specific exclusions, and 107 distinct witnesses from 109 declarations across
48 targets. Strict complete parity still exits 2. Python ABI, numerical
performance and paper precision curves remain outside this finite contract.

## Original categorical noise distribution laws

`original_noise_distributions` maps the complete pinned
`NoiseNumericFastpathTests.test_depolarizing_and_nonuniform_channels_match_declared_law`
method in `tests/core/test_noise_numeric_fastpaths.py` (SHA256
`80169c9ceed6deecd8cd81a99d6ccbd9f0aabc0aff13bdfb8f5564ccdb152855`). Run:

```sh
cargo test --locked -p rmagna --test original_noise_distributions -- --nocapture
```

The four original fault groups retain fifteen alternatives of probability
1/30, `[0,1/10,1/5,0,3/10]`, `[1,0]`, and no alternatives; their residual
identity probabilities are 1/2, 2/5, 0 and 1. A finite 30-by-10 oracle visits
all 300 accepted integer positions and checks all 96 joint count cells,
including forbidden alternatives, with 64 positive joint outcomes. Each actual
draw checks ordered nonduplicated faults, exact physical/proposal joint mass,
likelihood one, forced/empty endpoints and exactly two consumed entropy words.
A one-word entropy cap refuses with typed `EntropyLimit`; retrying the same
model with words `[29,9]` and a two-word cap recovers final alternatives and
exact mass 1/100. Original input category vectors remain unchanged.

All 32,768 original-size trials retain the original marginal tolerances
`6*sqrt(shots*p*(1-p))+2`. The joint fault count retains the stricter original
bound `6*sqrt(shots*0.3*0.7)` with no additive slack. Rejection sampling can consume more than
two words for these stochastic trials; actual provider calls must match the
reported count. The first 41 complete draws equal separate per-seed calls of
17 and 24, including weights and entropy. Rust uses independent SplitMix64
streams; the original native MT/Python Random trajectory is not an ABI claim.
The complete unchanged original method also passes through a fresh pinned
core and identified helper in normal and optimized Python; an actual returned-
weight mutant is rejected, with no original build-capable loader import.

Only this one complete original method is newly mapped. Current coverage is
91 verified and 261 unmapped, with zero partial or architecture-specific core
exclusions. All 108 distinct witnesses from 110 declarations across 49 targets
must execute in the strict source-bound audit, which still exits 2 because
overall parity is incomplete. Existing fixtures, generators and mappings,
production sampling defaults, Python/native RNG ABI and paper performance
claims remain unchanged.

## Lazy finite occurrence draws

`OccurrenceThreshold::draw_with` and `draw_bits_with` provide opt-in lazy
finite-resolution occurrence draws. Run:

```sh
cargo test --locked -p rmagna --test original_finite_occurrence
```

The two owning tests borrow every literal finite cutoff and endpoint from
pinned `tests/native/rational_random.cpp`: third, half, zero, certain, the
reachable 2^-64 bucket, positive but unreachable 2^-65, near-one, the wide
64-bit denominator, and rates 1/1000 and 1/10000. Scalar equality rejects;
zero/certain/public zero cutoffs and empty live masks never invoke a provider.
Preparing or drawing a rounded threshold preserves the exact stored rational.

All 560 original bit-plane trials retain seed 20260927 and the independently
checked MT19937-64 engine. They perform 35,840 ordinary scalar comparisons and
reach exactly 36,393 generated input words. Expected masks use direct scalar
`<`; expected provider calls use shrinking scalar prefix intervals, rather
than the implementation lane masks. The original native loop stops when
pending lanes or remaining cutoff bits become zero. In particular, half
needs one plane, while the wide cutoff rejects an equal prefix after 63.
Partial masks suppress inactive lanes, and explicit no-extra-plane controls
reject correct answers that consume unnecessary entropy.

Only the finite occurrence portion of
`NoiseNumericFastpathTests.test_finite_noise_thresholds_and_general_conversion_in_native_module`
is mapped. Its complete pinned Python source SHA256 is
`80169c9ceed6deecd8cd81a99d6ccbd9f0aabc0aff13bdfb8f5564ccdb152855`.
The complete unchanged original method separately compiles and runs its
standalone CPP probe at O2 with assertions enabled, without a native/helper
extension rebuild. Rust still lacks this method's separate `uniform_index`
rejection/count-one cases, 512 hardware/general exact ratio comparisons and
FE_UPWARD fallback/rounding restoration assertions. The ledger therefore
records this whole method as partial, with these gaps explicit.

Current coverage is 91 verified, 1 partial and 260 unmapped original methods,
with zero architecture-specific core exclusions. All 110 distinct witnesses
from 112 declarations across 50 targets must execute; strict complete parity
still exits 2. Every previous mapping, fixture and generator is preserved.
These APIs do not change categorical/default sampling, add a native RNG ABI
layer or establish benchmark/paper performance.

## Original importance proposal channel laws

Run the two complete original-method Rust witnesses:

```sh
cargo test --locked -p rmagna --test original_importance_channels
```

They retain the exact source circuits, rates and scales from pinned
`tests/core/test_importance_sampling.py` (SHA256
`fc24b087ed08c9dcd35a8f6befe373d6b5a23c5709749dae207f2b1a0fe75caf`).
Actual source metadata preserves Pauli XYZ order, unconditional correlated
probabilities 1/10 and 1/5, report-flip record zero, guard expressions and
zero/one endpoints. At scale two, the three tilted nonidentity channel lists
are [1/10,1/5,0], [1/5,2/5] and [1/50]; guarded and endpoint categories remain
unchanged. Every identity and alternative satisfies an independently supplied
exact likelihood identity. Literal identity factors are 17/14, 7/4 and 99/98,
with common fault factor 1/2 even for a zero alternative. No 0/0 is evaluated.

The support test rejects both the original boundary and boundary plus one:
X and Pauli total 1/5 at scales 5 and 6, correlated total 3/10 at 10/3 and 13/3,
and measurement 1/4 at 4 and 5. Errors identify model category zero. Scale-two
retries match literal probabilities and leave physical inputs unchanged. The
final noiseless-M/guarded-X/zero/one case stays unchanged at scale 100. Its
source internal sites [1,2,3] differ from dense model rows [0,1,2]; excluding
model row zero protects the guard, while reusing source site one is rejected.

Both complete unchanged original Python methods separately passed with fresh
production and identified-helper extensions in both Python modes. The needed
`weight_factors` hook is extracted unchanged, without importing its original
build-capable module. A mutation of the actual returned native identity
factor is rejected by the unchanged first-method assertion.

Only these two complete ledger rows are promoted. Current coverage is 93
verified, 1 partial and 258 unmapped, with zero architecture-specific core
exclusions. All 112 distinct witnesses from 114 declarations across 51 targets
must execute; strict complete parity still exits 2. The numerical method
partially mapped by `original_finite_occurrence` retains its explicit gaps.
Existing mappings, fixtures, generators and sampling defaults are preserved;
these finite laws do not establish native random-trajectory identity, Python
keyword compatibility or paper performance.

## Original weighted task outcome identities

Run the complete original-method Rust witness:

```sh
cargo test --locked -p rmagna --test original_importance_outcomes
```

The exact source circuit has X error 1/10 on wire zero, a noiseless measurement,
X error 1/5 on wire one, a detector on the measurement and postselection on
that detector. The task compares output wire one with the zero target.
It retains the complete original importance method from pinned
`tests/core/test_importance_sampling.py` (SHA256
`fc24b087ed08c9dcd35a8f6befe373d6b5a23c5709749dae207f2b1a0fe75caf`).

Both compiler strategies sample all four configurations at scales 1/2, 1
and 2: 24 actual draws through `TaskEvaluator::sample`. Independent literal
physical probabilities are [18/25,9/50,2/25,1/50], ordered by faults
[(false,false),(false,true),(true,false),(true,true)]. Each proposal table and
likelihood table is independently supplied. Exact admitted fault bucket words
are [19,9], [9,4] and [4,3] for the three scales; each identity uses word zero.
Every draw consumes exactly two actual source words.

Per-draw checks precede every aggregate: physical probability and likelihood,
raw postselection/error/target masses, unit target normalization and history
factors, and weighted acceptance/error/target contributions. Rejected
configurations retain their independently checked physical probabilities and
likelihoods while contributing zero accepted/error/target mass. Finite sums
weighted by proposal probabilities give normalization 1, acceptance 9/10,
error 9/50, target success 18/25 and conditional error 1/5.

The complete unchanged original Python method separately passed with the fresh
production extension in normal and optimized modes. Its twelve prescribed
draws per mode were observed without extra replay or importing the original
build-capable support modules. Mutating the actual first returned accepted
contribution to one is rejected by that unchanged method.

Two private Rust controls separately compiled against fresh own libraries,
then changed the actual first accepted producer output 16/19 to one (ignored
weight) or 256/361 (double weight). Both failed the same unmodified known-answer
assertion for the intended exact-value reason. Controls remain outside
production and repository source; the final public candidate is byte-identical.

Only this one complete ledger row is promoted. Current coverage is 94 verified,
1 partial and 257 unmapped, with zero architecture-specific core exclusions.
All 113 distinct witnesses from 115 declarations across 52 targets must execute;
strict complete parity still exits 2. Prior mappings, fixtures and generators
remain intact, including the explicit numerical-method partial gaps.
These exact finite identities do not establish native random-stream ABI,
Python keyword/serialization compatibility, weighted-summary standard errors,
Monte Carlo convergence or paper performance.

## Original nonlinear postselection truth tables

Run the three complete original-method witnesses:

```sh
cargo test --locked -p rmagna --test original_nonlinear_postselection
```

The pinned source is tests/core/test_nonlinear_postselection.py, SHA256
76becb6b2146a1c7bcee326b3a7daab1aac5de12390f81887175d417d07351e8.
The owning tests retain the complete noncommuting readout, mixed affine
selection and joint duplicate/conflicting-condition methods. These three
rows are covered by this preceding stage. The dense instrument below adds a
fourth complete method; thirteen methods in that original module remain unresolved.

Both compiler strategies and both ColdPrefix and FixedTemplate causal runtimes
run the exact source circuits. The native implicit idle-wire zero target is
represented by an explicit Rust I 0 target. Typed stateless AND returns one
bit; echo returns its input vector. Noncommuting readout has acceptance 3/4,
error 1/4, target success 1/2, accepted Z moment 1/4 and conditional error 1/3.
Mixed selection keeps the third record unobserved: every sample has captured
history mass 1/4 and acceptance 1/2, while physical enumeration gives error
1/8, target success 3/8 and conditional error 1/4. The native count of two
independent sampled parities is not the Rust count of probability queries.

All four prescribed AND-input histories and eight actual sampling trials
are checked for each compiler/runtime combination in the first two tests.
The third preserves the original duplicated-detector/echo prefix and all seven
suffixes in source order: acceptance 1/4, 1/4, 1/2, 0, 1/4, 0, 1/4.
Every physical enumeration has covered probability 1 and omitted probability
0, with identical lower and upper acceptance/error bounds. Conditional
intervals are inspected only when defined.

The complete unchanged three original methods separately passed in normal
and optimized Python against fresh production native builds, with nine actual
enumeration calls and eight sample trials per mode. Only complete unchanged
registry/exact helper AST was extracted; original build-capable support
modules were not imported. Changing the actual first native acceptance from
3/4 to one is rejected by the unchanged original assertion.

Three private Rust semantic controls compiled against fresh own libraries and
failed the unchanged literal witnesses after confirming their actual altered
results: replacing the second measurement-basis rotation correlates the two
measurements, an always-zero final selector accepts every branch, and asking
to observe the third record changes captured history mass to 1/8. All controls
stay outside repository source; the tested public candidate is unchanged.

This stage has 97 verified, 1 partial and 254 unmapped methods, with no
architecture-specific core exclusions. All 116 distinct witnesses from 118
declarations across 53 targets must run in the source-bound audit; strict
complete parity still exits 2. Prior mappings, fixtures and generators remain
intact, including the numerical-method partial gaps. This finite validation
does not establish Python keyword/serialization/private-handle compatibility,
native random trajectories, new sampling defaults, Monte Carlo convergence
or paper performance.

## Original dense nonlinear readout instrument

Run the complete original-method witness, then the complete four-test target:

```sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_dense_noncommuting_magic_instrument_with_report_noise -- --exact
cargo test --locked -p rmagna --test original_nonlinear_postselection
```

This extends the same pinned nonlinear suite and preserves the preceding
three tests and helpers byte for byte. Only the complete dense original
method is newly verified; the three existing witnesses receive the updated
SHA256 for their extended source file. Other contracts, original module
hashes, fixtures, generators and numerical partial gaps remain intact.

For H/T/MX/S/T/M(1/3)/H/T/MY, the opaque AND observes the first and last
readouts. XOR/NOT selection uses the middle reported bit. Wire 0 is compared
against the ideal H then S target. Both compiler strategies and both
ColdPrefix/FixedTemplate causal runtimes enumerate two physical noise
assignments and eight observed histories. Coverage is one, omitted mass
zero, physical sector probabilities are 2/3 and 1/3, and target norm is one.

The independent two-dimensional amplitude
P_y(c) T H P_z(b) T S P_x(a) T H |0> is summed over all sixteen
(a,b,c,report-flip) choices with selection (a AND c) XOR (b XOR flip).
Exact rational coefficients in Q(sqrt(2), i) give total norm one, accepted
mass (13-sqrt(2))/24, error 7/24 and target success (6-sqrt(2))/24.
Conditional error is (91+7sqrt(2))/167. The owning Rust assertions compare
exact cyclotomic values and all lower/upper interval endpoints. A separate
NumPy branch calculation agrees within 1e-12; that tolerance applies only
to the numerical cross-check.

The unchanged complete original method and registry helper AST also pass
in normal and optimized Python against a fresh native production build.
The original module top level and build-capable support loaders are not
imported. Actual input controls replace M(1/3) by X_ERROR(1/3) then ideal M,
with unchanged known answers: native and Rust acceptance changes to
(5-sqrt(2))/8. The private Rust control compiles and fails the same exact
acceptance assertion after confirming that altered result. These controls
stay outside repository source; the public candidate remains unchanged.

The ledger now has 98 verified, 1 partial and 253 unmapped methods.
All 117 distinct witnesses from 119 declarations across 53 targets must run
in the source-bound audit. Strict complete parity still exits 2. This finite
validation does not claim native RNG ABI or Python object compatibility,
Monte Carlo convergence, new defaults or paper performance.

## Original weighted nonlinear aggregation

Run the complete original-method witness, then the complete five-test target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_importance_weights_rejected_draws_and_aggregate_ratio -- --exact
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

This extends the same pinned nonlinear suite. The preceding four-test and
helper source prefix remains byte-identical. Only this weighted aggregation
method is newly verified; the four existing witnesses receive a mechanical
source SHA256 refresh. Every other contract, fixture, generator, original
module hash and partial numerical gap remains unchanged.

Physical independent X-error rates are 1/10 and 1/5. Proposal scale two gives
rates 1/5 and 2/5. Indexing bitmasks as a + 2*b gives multiplicities [12,3,8,2],
physical masses [18/25,2/25,9/50,1/50], proposal masses
[12/25,3/25,8/25,2/25] and likelihoods [3/2,2/3,9/16,1/4].
An opaque version-one AND rejects only a=b=1; wire zero is compared with a
zero-state target. Both compilers and both ColdPrefix/FixedTemplate causal
runtimes take all 25 actual typed samples using deterministic words admitted
to the exact categorical buckets. Every draw checks two consumed noise words,
its physical mass and likelihood, controller transcript, history mass and
weight one, target normalization one, raw acceptance/error/target success
and the corresponding once-weighted contributions.

The streaming accumulator retains both rejected draws in count 25. Exact
means are acceptance 49/50, error 2/25 and target success 9/10. The aggregate
conditional ratio is 4/49, different from the wrong per-draw ratio average
3/25. Mean diagnostic weight is one and weight-only ESS is 2400/119.
A separate Fraction truth-table oracle checks these finite sums.

Before the first Rust run, the complete unchanged original method, registry
helper and file_hooks.summary AST pass in normal and optimized Python.
Four actual supplied NoiseDraw samples form the original 25-entry mixture,
which the freshly compiled, identified native testing helper summarizes.
A recorded loader returns that already-built helper; original build-capable
Python loaders and support-module top levels are not executed. Actual native
input controls drop the two rejected entries before summarization, producing
23 entries and acceptance 49/46; the unchanged original assertion rejects it.
Two private Rust variants of the final owning source compile successfully,
then fail the unchanged count or exact mean assertion when rejected pushes
are omitted or already weighted contributions are multiplied again. The
controls also confirm the actual wrong count or mean before that failure.

The ledger now has 99 verified, 1 partial and 252 unmapped methods.
All 118 distinct witnesses from 120 declarations across 53 targets must run
in the source-bound audit. Strict complete parity still exits 2. These
deterministic finite-mixture checks do not claim native RNG trajectory or
Python private-representation compatibility, Monte Carlo uncertainty,
new sampling defaults or paper performance.

## Original full-history controller readout

Run the complete original-method witness, then the complete six-test target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_full_history_final_readout_and_explicit_state -- --exact
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

This appends the one pinned full-history method while preserving the preceding
five-test/helper source prefix byte for byte. Only this original-method row is
newly verified; the five earlier witnesses receive mechanical source SHA256
refreshes. Every other contract, status, module hash, fixture, generator and
partial numerical gap remains unchanged. All earlier per-change inventories
retain their historical values.

The physical sequence initializes ctrl[0] to one, then executes X/MR, X/MR
and X/M(1) on wire zero, declaring each reported outcome as a detector. The
opaque version-one decode callback reads detector 0, detector 1, the last
detector and the old ctrl[0], computes (a AND b) XOR final XOR prior, and writes
the same decision register. Postselection accepts zero; the task explicitly
requests an empty output list. The first two reports are true because MR
resets the state after each report. The last report is false because M(1)
flips the report of the final true measurement.

Both compiler strategies and both ColdPrefix/FixedTemplate causal runtimes
assert preparation performs no callback. Each then takes three actual draws,
with one opaque invocation per draw: inputs [true,true,false,true], output
false, exact acceptance one and error zero, unit raw acceptance/history mass,
zero raw error, unit history weight and physical-noise probability/likelihood.
There is no ideal target, target normalization, requested record or moment.
The captured side-effect list is exactly three copies of the input vector,
showing the prior decision was read before its overwrite.

The complete unchanged original method also passes normal and optimized
Python via an actual fresh-native production run with three shots. The
identified testing helper is freshly built but is not imported or used for
this method. Original test-module and build-capable support top levels do
not execute. An independent deterministic binary-state oracle checks both
reset models. Actual native input controls replace only the first MR by M,
observe acceptance zero and fail the unchanged original acceptance assertion.
The matching private final-source Rust variant compiles successfully and
fails the same exact acceptance assertion (exit 101) after confirming zero.
That known-answer assertion precedes transcript assertions, so the control
demonstrates the intended acceptance failure.

The ledger now has 100 verified, 1 partial and 251 unmapped methods.
All 119 distinct witnesses from 121 declarations across 53 targets must run
in the source-bound audit. Strict complete parity still exits 2. The separate
report-flip method stays unmapped: this deliverable does not normalize or
promote its explicit-argument noise-category metadata. These finite checks
make no native RNG trajectory, private Python representation, new-default,
Monte Carlo uncertainty or paper-performance claim.

## Original report flips and true output

Run the complete original-method witness, then the complete seven-test target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_report_flips_select_reported_bits_and_preserve_true_output -- --exact
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

Only this complete original method is newly verified. The preceding 703-line
six-test/helper prefix stays byte-identical; the six earlier witnesses receive
mechanical source SHA256 refreshes. Every other status, contract, fixture,
generator and partial numerical gap remains unchanged. Earlier per-change
inventories retain their historical values.

The original circuit prepares wires zero and one in one, reports the first
measurement with probability-one classical inversion, and measures the second
ideally. Two detectors feed the opaque AND controller and zero postselection.
Both compiler strategies and both ColdPrefix/FixedTemplate causal runtimes
sample that program and its original mixed AND/XOR selector. Requested records
are [false,true]. Acceptance and joint error are one, target success is zero
against a unit zero-state target on output zero, and history mass/weight and
physical-noise probability/likelihood are one. Every draw has one opaque AND
transcript with those inputs and output false; unused moments are empty.

The public original_noise_categories API reports exactly one original category:
ReportFlip on record zero, probability one and identity probability zero.
Separate actual causal resolution exposes two internal compiler sites, including
the implicit zero-rate site for the argumentless measurement. The original
expected category count of one is preserved. No filtering, renumbering or
normalization changes production behavior.

The complete unchanged original method and its used registry helper pass normal
and optimized Python through fresh production-native compile/sample and mixed
run calls. Production and identified helper modules are freshly built; this
method never imports or uses the testing helper. Original module/support top
levels do not execute. An independent two-qubit binary-state oracle distinguishes
classical report inversion from physical X while preserving both reported bits.
The actual native input counterexample replaces only M(1)0 with X_ERROR(1)0
followed by ideal M0. Reports and acceptance remain unchanged, but joint error
becomes zero and the unchanged original tuple assertion fails. A matching
private final-source Rust variant compiles successfully and fails the unchanged
exact joint-error assertion (exit101) after confirming reports, acceptance and
zero error. The public candidate remains unchanged.

Coverage is now 101 verified, 1 partial and 250 unmapped methods, with zero
architecture-specific exclusions. All 120 distinct witnesses from 122 declarations
across 53 targets must be covered by source-bound execution audits. Strict
complete parity intentionally exits2. These finite contracts make no private
Python representation, native RNG trajectory, new-default or paper-performance
claim.

## Original decision versions across repeats and overwrites

Run the complete original-method witness and then the complete eight-test target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_versions_overwrites_repeat_and_explicit_prior_decisions -- --exact
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

Only this complete original method is newly verified. The preceding 809-line
seven-test/helper prefix stays byte-identical; seven prior witnesses receive
mechanical owning-file SHA256 refreshes. Other statuses, contracts, fixtures,
generators and partial numerical gaps remain unchanged. Earlier per-change
sections retain their historical counts.

The repeated circuit initializes ctrl[0] to false, then writes separate echo
decisions in two reset/H/measurement iterations. Its two selected expressions
equal public control_analysis values for `RegisterVersion::new(0, 1)` and `RegisterVersion::new(0, 2)`, and
are distinct. Version zero is false and the final version three is true.
The original explicit-prior circuit reads the earlier echo decision before an
AND overwrites ctrl[0]; its inverted selection also survives the final write.

Both compiler strategies and both ColdPrefix/FixedTemplate runtimes enumerate
both original circuits. Accepted mass is exactly 1/4 and error mass zero.
An explicit empty-output task has no target-success or target-normalization
value; the within-sector conditional error is undefined. One physical pattern
and four joint histories cover probability one, with no omitted physical mass.

Before Rust, the complete unchanged original method and both used registry
and exact helpers pass normal and optimized Python through fresh production
native parsing and two complete enumerate_errors calls per mode. The original
parsed targets retain versions [1,2], and both native accepted masses are 1/4.
The original untargeted native error field is recorded as null; Rust follows
its existing empty-output zero-error-mass convention. This is not a private
Python representation identity claim. The identified helper is freshly built
but never imported or used, and original test/support top levels do not run.

A native negative input removes only the per-iteration postselection at the
repeated evaluation parse boundary, after the untouched original version
assertions. Actual acceptance one fails the original quarter assertion.
An independent fair-bit/version-snapshot oracle enumerates all four assignments
for both correct circuits and the missing-selection model. The final-source
private Rust control similarly changes only repeated evaluation input, leaving
the complete original parsed checks intact; it compiles successfully, confirms
accepted mass one and fails the unchanged exact quarter assertion (exit101).
The public candidate is unchanged by the control.

Coverage is now 102 verified, 1 partial and 249 unmapped original methods, with
zero architecture-specific exclusions. Source-bound execution audits require
121 distinct witnesses from 123 declarations across 53 targets. Strict complete
parity intentionally exits2. These finite contracts make no private Python ABI,
native RNG trajectory, new-default, Monte Carlo precision or paper-performance
claim.

## Original selection independent of error definitions

Run the complete original-method witness and the complete nine-test target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_selection_distinct_from_each_error_definition -- --exact
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

Only this complete original method is newly verified. The preceding 875-line,
35,499-byte eight-test/helper prefix remains byte-identical; eight earlier
witness rows receive mechanical owning-file SHA256 refreshes. Other statuses,
contracts, fixtures, generators and historical per-change counts are retained.

Two separately measured H-prepared bits feed an opaque AND controller and
zero-postselection. A conditional X copies the first bit to output qubit two.
The classical task echoes the first detector into a separate decision for
observable zero; the quantum task uses output two and a unit-norm zero.magna
target. Both compiler strategies and ColdPrefix/FixedTemplate runtimes give
accepted mass 3/4, joint error 1/4 and conditional error 1/3. Only the quantum
target has target-success mass 1/2 and normalization one. The classical task
has neither target field. One physical pattern and four joint histories cover
probability one without omitted mass.

Before Rust, the complete unchanged original method and both registry/exact
helpers pass normal and optimized Python through fresh production native code.
Each mode makes three public parses, including the unchanged I 0 ideal-state
parse, and two complete enumerate_errors calls with accepted mass 3/4 and
joint error 1/4. The identified helper is built fresh but never imported or
used. Original test/support top levels and build-capable loaders are not run.
An independent fair-bit/basis-state oracle enumerates four assignments for
three models, including the wrong-error counterexample.

The native counterexample changes only the classical evaluation input's
OBSERVABLE_INCLUDE decision from ctrl[1] to the selected ctrl[0]. Acceptance
stays 3/4, but the accepted zero-selection decision has error mass zero and
fails the unchanged original joint-quarter assertion. The private final-source
Rust counterexample preserves the original circuit constants and known
assertions, changes only that evaluation input, compiles successfully, confirms
actual accepted mass 3/4 and error zero, and fails the same exact error assertion
(exit101). Public Source is unchanged by either control.

Coverage is now 103 verified, 1 partial and 248 unmapped original methods,
with zero architecture-specific exclusions. Source-bound audits require actual
execution of 122 distinct witnesses from 124 declarations across 53 targets.
Strict complete parity intentionally exits2. These finite contracts make no
private Python representation/ABI, native RNG trajectory, new-default,
Monte Carlo precision or paper-performance claim.

## Original rejected draws and callback failures

Run the four focused batch witnesses and complete thirteen-test target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_batch_ -- --nocapture
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

Only the complete original zero-acceptance/callback-failure method is newly
verified. All four witnesses cover both compiler strategies and both causal
runtimes. The prior 903-line, 36,896-byte nine-test/helper prefix is retained;
nine earlier owning-file hashes receive mechanical refreshes.

Five rejected zero-target draws complete with acceptance and joint error zero,
no conditional error, empty moments, mean diagnostic weight one and ESS five.
A callback following an already rejected selector executes exactly once and
fails the first of two requested draws: completed zero, failed one, not attempted
one. Its message is retained without complete or partial statistics. Typed
callbacks returning zero or two outputs fail one attempted draw. The original
Python tuple (2,) crosses the existing decoder worker and fails; a valid (0,)
through the same bridge completes with acceptance one. The worker manifest
reports native_backend unavailable; circuit simulation and statistics use Rust.

Before Rust, the complete unchanged pinned original method and registry helper
pass normal and optimized Python with five actual public parses and five runs
per mode. The literal ZERO_TARGET path assignment and its pinned zero fixture
are retained without executing support/test top levels or build-capable loaders.
Production native code and the identified helper are built fresh; the helper is
unused. Three independent deterministic accounting/boundary models and all 86
Python tests pass in both modes.

Two external final-source controls compile successfully and fail their unchanged
known-answer assertions (exit 101). Omitting only the evaluated zero selection
first confirms acceptance one, then fails the zero-acceptance assertion. Changing
only the malformed tuple from 2 to 0 first confirms a complete acceptance-one
batch, then fails the callback-failure verdict. The standalone controls bind
CARGO_MANIFEST_DIR to the owning crate's existing decoder worker. Public Source
is unchanged by both controls.

Coverage is now 104 verified, 1 partial and 247 unmapped original methods,
with zero architecture-specific exclusions. The source-bound audit requires
126 distinct Rust witnesses from 128 declarations across 53 targets. Strict
complete parity intentionally exits 2. These finite contracts make no new
production API/default, callback retry policy, quantum backend dependency,
private Python ABI, native RNG trajectory or paper-performance claim.

## Original postselection syntax and module boundaries

Run the complete focused witness and fourteen-test owning target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_validation_format_version_and_module_boundaries -- --exact --nocapture
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

Only the complete original validation/format/module-boundary method is newly
verified. All four invalid syntax forms are rejected. Text roundtrip retains all
public circuit metadata, located operations, resolved control analysis and readout
declaration flags. Rust compares these public values instead of adopting Python's
private fingerprint representation. Target and recovery errors identify their
module roles and the noiseless-unitary and trace-preservation restrictions.

The same selected circuit is valid as a physical circuit without an error
definition. Exact enumeration and a completed batch give acceptance one for both
compiler strategies and both causal-runtime settings. The builtin XOR selector
correctly uses the linear affine route; it needs no sampled controller history.
The batch leaves error and conditional error undefined and moments empty.

Before Rust, the complete unchanged original method passes normal and optimized
Python against freshly built production native code: nine public parse attempts
include four expected syntax errors, and two public compile attempts reject the
invalid module roles. Its original fingerprint assertion is unchanged. No class
helper, original test/support top level or build-capable loader is executed. The
identified helper is built fresh and unused. Two independent exact zero-bit and
selection-instrument models and all 86 Python tests pass in both modes.

Two external final-source controls compile successfully and fail unchanged
rejection assertions (exit 101). One substitutes valid argument-free syntax for
only the invalid POSTSELECT(0) fixture. The other substitutes the valid unitary
I 0 for only the invalid selected-module fixture. Both retain the public source
and the prior 1,133-line, 46,207-byte thirteen-test/helper prefix. Thirteen earlier
owning-file witness hashes across ten original cases receive mechanical refreshes.

Coverage is now 105 verified, 1 partial and 246 unmapped original methods,
with zero architecture-specific exclusions. The source-bound audit requires
127 distinct Rust witnesses from 129 declarations across 53 targets. Strict
complete parity intentionally exits 2. The issue's legacy --run-rust,
--require-complete and --rust-timeout flags are absent from the current audit CLI.
The equivalent supported audit consumes captured full Rust execution using
--upstream, --ledger, --rust-run and --complete-parity, with --out for evidence.
Every mapped witness actually executes; this is still incomplete compatibility.
No production API/default, private fingerprint ABI, native RNG or paper-scale
performance claim is introduced.

## Original affine NOT selection and terminal recovery

Run the focused complete-method witness and fifteen-test owning target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_affine_not_selection_and_terminal_feedback -- --exact --nocapture
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

The physical true zero is reported as one by M(1). NOT yields zero, so the
zero-value selection accepts. Recovery measures true zero, complements it and
conditionally applies X, matching the X0 target. Exact acceptance, error and
target success are one, zero and one, with unit normalization and history/noise
weights. Both compiler strategies and both causal-runtime option configurations
use the linear affine route with no composed callback trace. A random source
that panics on every requested word verifies deterministic sampling. Enumeration
includes the forced weight-one report flip, covering probability one without
omitted mass. Public canonical expressions establish affine NOT in both stages.

Before Rust, the complete unchanged pinned original method, the complete
file_hooks.feedback_template function and entire FeedbackTemplate class pass
normal and optimized Python against fresh production and identified-helper
extensions, each built from six translation units. The original constructor
actually calls the fresh helper once per mode and inspects its real empty
nonlinear-selection mapping. Each mode observes three public parses, one compile,
one sample and zero physical/recovery callback counts. No original test/support
top level or build-capable loader executes. Two independent exact bit-table and
Born-instrument models and all 86 Python tooling tests pass in both modes.

Two external final-source controls compile successfully and fail unchanged
known-answer assertions (exit 101). Inverting only the evaluated physical
selection first confirms acceptance zero, then fails the expected-one assertion.
Replacing only recovery controlled X with identity first confirms acceptance and
error one, then fails the expected-zero error assertion. Public Source and the
prior 1,246-line, 51,494-byte fourteen-test prefix stay unchanged by controls.
Fourteen prior owning-file hashes across eleven original cases are refreshed.
Standalone controls bind CARGO_MANIFEST_DIR to the existing owning-crate worker.

Coverage is now 106 verified, 1 partial and 245 unmapped original methods,
with zero architecture-specific exclusions. All 128 distinct mapped witnesses
from 130 declarations across 53 targets must actually execute. The supported
source-bound audit consumes the full captured Rust run; strict complete parity
intentionally exits 2. The obsolete issue audit flags are not claimed to work.
These finite checks establish no private Python template ABI, native RNG
trajectory identity, new simulator API/default, full compatibility or paper-scale
performance result.

## Original postselection history preservation and recovery replay

Run the complete-method witness and sixteen-test owning target:

~~~sh
cargo test --locked -p rmagna --test original_nonlinear_postselection original_no_future_selection_bias_and_replay_with_recovery -- --exact --nocapture
cargo test --locked -p rmagna --test original_nonlinear_postselection
~~~

Each compiler/runtime pair prepares independent unselected, selected and same-seed
selected replay evaluators and 32-draw SplitMix64 streams. Preparation invokes no
callback. Across four configurations,384 actual draws retain all 1,152 source-level
callback invocations, including terminal recovery on rejected draws. Inserting
postselection preserves complete physical records, exact history masses, callback
observations and final public RNG state. Selected and replayed TaskEvaluation
vectors are wholly equal. Acceptance is one minus the first reported bit and both
accepted and rejected draws occur.

A finite bit model and an independent 8 x 8 rational density-matrix instrument check
the entire history. Recovery local wire zero maps to physical output one; its
local wire one is a fresh auxiliary. The quantum history mass is 1/8 or 1/4 and
target infidelity may be 1/2. The witness checks normalized and raw masses, unit
target normalization/history weights/noise likelihood and the actual physical
noise probability. No moment is requested.

Before first Rust, the complete unchanged original method (including its nested
draws closure) passes normal and optimized Python against fresh six-unit native
production code. Each mode records seven public parses, three compiles and 96
samples in three 32-draw streams. Actual native counters and Python observations
record 192 callbacks (64 per stream), one physical plus one recovery invocation
per draw. Rust explicitly checks two physical plus one recovery source-level
invocation; equality of these cross-language counts is not claimed. The separately
identified six-unit helper is freshly built and unused. No original test/support
top level or build-capable loader executes. Both exact models and all 86 Python
tooling tests pass in both modes before Rust. No native RNG identity is claimed.

Both external final-source controls compile successfully and exit 101 at unchanged
known-answer assertions. Omitting the condition from both selected fixtures
confirms acceptance one before failing the accepted-bit oracle. Inverting only
selected quantum feedback confirms history/callback divergence before failing
the preservation comparison. Public Source and the prior 1,352-line 56,615-byte
fifteen-test prefix are unchanged. Fifteen prior owning-file hashes across twelve
original cases receive mechanical refreshes only.

Coverage is 107 verified, 1 partial and 244 unmapped complete original methods,
with zero architecture-specific exclusions. All 129 distinct witnesses from 131
declarations across 53 targets must actually execute in the captured Source-bound
full run. Strict complete-parity auditing intentionally exits 2 while unrelated
methods remain unmapped. The issue legacy audit flags remain unsupported; the
supported actual full-capture interface is used. These finite checks establish
no new API/default/sampling law, private template ABI, full compatibility or
paper-scale performance result.

## Original inverted acceptance and magic-state feedback

The complete original method compares complemented AND selection and later
XOR/NOT selection against an explicit detector reference. Both compilers and
causal strategies accept only measured bits 11 with mass 1/4. Controlled H is
inactive on the accepted branch, which retains T|+> on the output. Joint X is
exactly sqrt(2)/8 and joint Z is zero. No target or error definition is supplied:
Rust's internal error contribution is zero and native's error result is null.

Eight seeded draws per configuration call AND exactly once with matching
observed inputs and output. Preparation invokes no callback. Two public
canonical selections contain exactly one nonaffine condition. The existing
execution meter records one initial reference compilation and no further
network compilations per fixed-template draw. Four prescribed histories also
check raw/normalized masses, history/noise weights and output moments.

The inverted-feedback counterexample retains acceptance 1/4 but exchanges the
joint X/Z answers; omitting the final NOT instead gives zero acceptance. Both
external controls compile successfully and fail unchanged semantic assertions.


The focused original_not_on_accept_bit_matches_truth_table_and_preserves_feedback
test passes one with sixteen filtered; its complete owning target passes
seventeen. Before Rust, the complete unchanged original method and its complete
registry/exact helpers, feedback_template function and FeedbackTemplate class
execute against fresh production and identified-helper extensions in normal
and optimized Python. Each mode observes four parses, three enumerations, one
public compile, eight samples and one actual helper factory. Two independent
exact models and all 86 Python tooling tests pass per mode. Native and Rust
random trajectories and private template layouts are outside this contract.

Only this original method is promoted. Sixteen prior owning-file hashes across
thirteen cases are refreshed mechanically; the earlier 1,604-line, 65,275-byte
test/helper prefix remains byte-identical.

## Original symbol cancellation and distinct opaque calls

The complete original method covers three circuits under both compilers and
both causal strategies, with exact acceptance 1/2, 1/2 and 1. Reusing the same
AND decision twice through XOR reduces the final selection to reported record
one. Its callback remains live on the causal route and each draw accepts one
minus its second input. A constant-one XOR selects the complemented record on
the public linear-affine route, integrating acceptance 1/2 in every draw with
no external call.

Two echo calls with the same deterministic zero input retain separate call IDs
zero and one. Their XOR remains a symbolic opaque condition, both ordered
callbacks run and acceptance is one. Algebraic linearity over opaque decision
symbols does not establish a reported-record affine expression.

Each complete Rust witness checks 96 seeded draws: 32 AND invocations and 64
echo invocations, with actual inputs/outputs matched to the public transcript.
Four prescribed two-bit histories and the deterministic two-call history check
raw/normalized masses, absent target, zero internal error and unit noise/history
weights. Native's absent error is null. No error definition or moment is added.

Retaining one canceled opaque term changes acceptance to 3/4; aliasing the two
echo symbols preserves deterministic acceptance one but collapses their symbolic
identity. Both private whole-file controls compile and fail their respective
unchanged half-mass and distinct-symbol assertions after actual preconditions.


The focused original_exact_symbol_cancellation_keeps_affine_path test passes
one with seventeen filtered and the complete owning target passes eighteen.
Before first Rust, the complete unchanged original method, registry/exact helpers,
feedback_template function and entire FeedbackTemplate class pass in normal and
optimized Python against fresh production and helper extensions. Each mode
observes four parses, one enumeration, three public compilations, one affine
sample and three actual helper factories. Both independent exact models and all
86 Python tooling tests pass per mode. Native random trajectories and private
template identity are outside this public Rust contract.

Only this original method is promoted. Seventeen earlier owning-file hashes
across fourteen cases are mechanically refreshed; the complete 1,810-line,
73,893-byte earlier prefix remains byte-identical.

## Original fixed selection assignments and reuse

The complete original fixed-template method covers both compiler strategies,
default and explicit zero/one assignments, and all 24 joint record/selection
cells. The final selection is the decision XOR the second physical record.
Every matching cell has mass 1/4; the unconditional mass is one. Accepted X/Z
moments are (1/2, 0) for decision zero and (0, 1/2) for decision one.

Assignment views share the immutable compiled program and prepared probability
and density caches. Physical noise metadata reports zero original categories;
the two implicit deterministic internal readout slots are checked separately.
The public task compiles one fixed template and one plus-state target, then
performs eight seeded draws per compiler without another compilation.

External whole-crate source copies that invert quantum feedback or ignore an
explicit assignment compile successfully and fail the unchanged owning oracle.
The native method and all complete used hooks/classes, two independent exact
quantum models, and all 86 Python tooling tests pass in normal and optimized
Python before the first Rust compilation. Native private object/wire layouts
and random trajectories are outside this Rust contract.

## Original complemented zero-projection selection

The complete original NOT and XOR(1) method is checked under both compiler
strategies. Both suffixes resolve to the same complemented decision expression.
Rust encodes the final selection as the decision parity with right-hand side
one. Zero original physical noise categories and the single implicit internal
readout slot are checked separately.

The unassigned raw decision is zero with unit mass. Explicit false and true
assignments share the immutable program and prepared probability cache, retain
unit unconditional mass, and give exact acceptance zero and one. The actual
fixed causal route invokes echo once with false input and output, has unit
physical history mass and zero acceptance, and needs no further compilation.

The unchanged original native method and all used complete hooks/classes, two
independent exact reference models, and all 86 Python tooling tests pass in
normal and optimized modes before the first Rust compilation. External whole
crate source copies with inverted final postselection or ignored assignment
compile and fail the unchanged owning test. Native private wire layouts, heap
identities, random trajectories and performance are outside this contract.

## Original guarded two-qubit categorical channel

The complete original guarded H/measurement and two-qubit channel method is
checked across both compiler, causal execution and history proposal strategies.
Its 15 ordered alternatives retain XY at index 5 with probability 1/3 and YZ at
index 10 with probability 1/6. Identity has probability 1/2. These alternatives
are mutually exclusive, and an inactive guard applies no channel action.

Exact output probabilities are P(00)=3/4, P(11)=1/6, P(10)=1/12 and P(01)=0.
Acceptance is one, target success is 3/4, error is 1/4, and the joint Z moments
are 1/2, 2/3 and 5/6. Weight-one enumeration covers three supported patterns and
six histories with unit mass. Weight-zero has one pattern and two histories,
half covered and half omitted mass, and zero error. All 48 prescribed branch
queries check conditional moments, half history mass and unit likelihoods.
Original physical channel site one is distinct from implicit readout site zero.

The unchanged original native method and its complete rational helper, two
independent exact reference models, and all 86 Python tooling tests pass in
normal and optimized modes before the first Rust compilation. The production
native module is actually used; the separately built testing helper is unused.
Three fresh external integration stimuli with distinct sources, binaries and
logs pass the original case and reject XY moved to IZ or an omitted guard at
the unchanged original error assertion (exits 0/101/101). Native private layouts,
random trajectories and performance are outside this contract.

## Original supplied-noise causal chain

The complete original supplied candidate selects both guarded X faults in an
H/measurement, X1, measurement, echo and X2 chain. Across both compiler, causal
execution and history proposal strategies, 32 seeds per configuration retain
a=b, one actual echo callback with input/output b, acceptance one, error a,
target success 1-a, Z moment 1-2a and history mass 1/2. Both outcomes occur.
Noise/history likelihoods are one; active physical path probability is 1/6
and inactive probability is one. There are 256 primary draws and 256 same-seed
replays, for 512 sample calls. Native random trajectories are not compared.

Separate enumeration tasks omit diagnostic sample records. Weight two covers
four patterns and eight histories with error 1/12, target success 11/12 and
Z moment 5/6. Weight one covers three patterns and six histories with covered
mass 5/6, omitted mass 1/6, zero error and accepted/target/Z masses 5/6.

The unchanged original native method and complete rational helper, independent
exact vector and density models, and all 86 Python tooling tests pass in both
normal and optimized modes before first Rust compilation. The production
native module is used; the separately built testing helper is unused. Fresh
external v2 stimuli retain all oracle assertions: baseline passes, while
inverting the first guard or omitting the late selected fault fails the
original per-draw assertions (exits 0/101/101). Inverting the first guard can
retain aggregate error 1/12, so the causal assertions are essential.

## Original noncommuting conditional-noise target chain

The complete original H/T/H, three-measurement chain contains two conditional
X faults with rates 1/3 and 1/2. Its task selects output 2 and an ideal zero
target, with no diagnostic sample records or extra observable. Both compiler,
causal execution and history proposal strategies enumerate four patterns and
eight positive histories with unit coverage and acceptance. The exact error is
(2-sqrt(2))/24, checked as literal cyclotomic coefficients; target success is
one minus error.

For fixed-template sampling, both compilers and both history proposals each
consume sixteen draws from seed 13, for 64 calls. Explicit preparation retains
the public history/support, acceptance and target families with zero execution
meter work. Compilation and probability/density/support cache diagnostics stay
unchanged, with no further network compilations. Every draw checks exact target
and error accounting; affine proposal history weights need not equal one.
The original native purposes and preparation counter of three remain native
facts, without claiming identical Rust private parents, counters or random
trajectories. No rare-event sampling or performance result is claimed.

The unchanged original method, its complete actually used parents and sample
helpers, the original zero-target fixture, two independent exact Q(sqrt(2), i)
eight-vector and eight-by-eight density models, and all 86 Python tooling tests
pass in normal and optimized modes before first Rust compilation. Production
native code is used; the separately built testing helper is unused, and this
original method does not call the rational helper. Fresh external inputs keep
every oracle assertion: baseline passes, while replacing T with S or omitting
only the second physical guard fails the first exact-error assertion, with
exits 0/101/101. The owning test carries MPL-2.0 attribution.

## Original parity-only conditional-noise histories

The complete original circuit measures qubits 0 and 1 individually, computes
one XOR control and applies deterministic X and Z faults to output 2 under that
same control. Its task uses an ideal zero target and requests no diagnostic raw
records. Both compilers, both causal strategies and both history proposals each
run sixteen paired runtime/task draws: 128 pairs and 256 calls in total.

Each draw observes the same complete canonical `rec0 XOR rec1` expression and
value at both channels. Public runtime counters and actual caller counters show
one history entropy word and zero noise entropy; the task caller also consumes
one word. Both parity outcomes occur, each with physical mass one half. Exact
acceptance is one, error is the parity, target success is its complement, and
history/noise likelihoods and target normalization are one. Paired Rust streams
check runtime/task compatibility without equating native and Rust trajectories.
Fixed-template task draws construct no further network; cold-prefix draws carry
no corresponding zero-construction claim. Native's private parent-list length
of three remains a native fact, without equating it to a Rust private counter.

Before first Rust compilation, the unchanged original method and its complete
used parent/sample helpers pass in normal and optimized Python: two parses,
one compile, sixteen raw/formatted draws, one parent inspection and all 33
original equality assertions, with no enumeration or explicit state call. The
native ideal target remains a separately parsed Circuit object. Production
native code is used; the separately built testing helper, rational helper and
ZERO_TARGET fixture are unused by this method. Two independent exact vector and
density instruments preserve all four individual measurement histories before
aggregating the two parity histories; all 86 Python tooling tests also pass in
both modes. The models compare parity/target marginals without replacing the
individual measurements by a coherent parity projection.

Fresh external input controls retain every oracle assertion: baseline passes,
replacing XOR by one raw record fails canonical-expression semantics despite
the same mean error, and omitting only the X physical guard fails the shared-condition
history assertion. The independent models separately show physical error one
for that omitted-guard input. All three compile, with test exits 0/101/101. The owning Rust
test carries MPL-2.0 attribution. No full parity or performance claim is made.


## Original supplied categorical noise likelihood

The pinned method supplies a guarded X fault with declared likelihood `9/5`
to a circuit with one guarded and one tilted category. The Rust owning test
checks sixteen histories for each of eight compiler, causal strategy and
history sampler combinations. It checks the factor, weighted contributions,
joint masses and active-path physical probability exactly.

The unchanged native method passes in normal and optimized Python with all
eighteen original equalities. Supplemental native observations preserve
the input pair `18/10`; the Rust API reduces it to `9/5`. Two independent
exact vector and density references cover the weighted branches, including
nonuniform histories and interference zeros. Separate Rust checks cover
prescribed-stream equality and validation before entropy or controller calls.

## Supplied actions outside physical alternatives

The pinned native boundary accepts a supplied Z on a wire owned by a guarded
X error instruction. The Rust counterpart checks the exact weight and raw
masses for the zero target, then uses a plus-state target and signed X
moment to distinguish guard activation from omission. Correlated anchors,
report flips and repeated actions have separate exact checks. The prepared
task API exposes the original physical probability of the active choices,
with zero mass for active action sequences outside the categorical law.
The original-test coverage ledger retains its existing mappings.

## Original native statistics and sampling declarations

Run the complete original methods with:

```sh
cargo test --locked -p rmagna --test original_native_and_importance --test sampling_declarations
make test-magna-task-json
```

The first target preserves four methods from `test_file_native.py` and five
from `test_importance_sampling.py` at the pinned upstream commit. The second
preserves the remaining importance configuration and real CLI method, plus
bounded parser and option-ordering tests. The Makefile also checks the declaration
parser with `serde_json/arbitrary_precision` and `serde_json/float_roundtrip`.

Exact literal Fraction witnesses anchor both finite summary methods, including
signed moments, paired uncertainty and ESS. Extreme weights retain scientific
values and explicit overflow or underflow paths. Actual recovery callbacks,
original seed sets, complete Rust noise streams and normalized sampling metadata
are checked. Statistical rows constructed directly in the tests are synthetic;
they are not measured circuit work. Typed probability laws and explicit output
boundaries preserve the finite contracts without claiming native RNG or ABI
identity.

`--sampling FILE` uses the production bounded parser shared with library callers.
It accepts strict physical or importance objects, preserves integer and rational
string precision, and gives floating JSON tokens the pinned decimal-string
binary64 semantics. File and scalar policies join the same semantic fingerprint
path. The CLI checks conflicts and declaration failures before circuit loading
or decoder imports. See the crate README for limits and examples.

These ten complete mappings leave 149 verified, 2 partial and 201 unmapped
original methods. All 173 distinct witnesses from 175 declarations across 71
targets must execute. Strict complete parity still exits 2, with no architecture
exclusions. Boundary/nonfinite methods, Python SIGALRM delivery, sparse-width
performance, M6 compatibility and M7 paper experiments retain their existing
incomplete status.

## Full-record matrices and terminal module contracts

The related owning targets cover fifteen complete original methods in one batch:

```sh
cargo test --locked -p rmagna --test original_kernel_matrices --test original_reuse_u64 --test original_quantum_terminal
cargo test --locked -p rmagna --test original_quantum_entry --test original_terminal_oracles --test task_sample_diagnostics
cargo test --locked -p rmagna --test original_terminal_recovery --test original_terminal_validation --test file_module_paths
```

The full-record fixture preserves all 24 circuits from the original seed 26092393,
all 96 record branches, initial/global phase, ordered faults, signed readout,
repeated report flips, reset environment and output order. Both compiler routes
check complete amplitudes and moments, exact total probability, coherent queries
and absorbed certificates. Its portable generator runs the unchanged original AST
schedule and NumPy physical-matrix helpers; the native frontend supplies only IR
metadata and branch materialization. All 475 source identities are verified before
optional imports. Normal CI uses the pinned finite fixture and standard-library
provenance, coordinate and output-guard tests. Regenerate into a fresh external
path with the retained reference environment:

```sh
python3 benchmarks/magna_reproduction/original_kernel_matrix_reference.py \
  --upstream /absolute/path/to/pinned/magna --out /absolute/path/to/new-kernel-vectors.json
```

Exact uint64 denominator tests preserve all original seeds and supplement them
with literal CDF boundaries, rejection words and denominator caps. Quantum terminal
tests compare integrated error with Born-weighted raw branches and exact conditional
errors. The terminal module retains all eleven original methods: magic/entangled
and wide targets, ordered outputs, traced environments, repetition and joint
syndrome recovery, affine/nonlinear feedback, invalid modules, query accounting,
real three-file CLI calls and changed target fingerprints.

Optional task diagnostics count independent reported-record rows and actual
protocol/recovery callbacks on the same draw. Literal deterministic, duplicate,
constant and 66-record cases distinguish rank from entropy and query groups.
Explicit module paths join the existing bounded task parser and immutable snapshot
loader; task declarations retain their task-directory origin and explicit relative
paths use caller CWD. Existing loading signatures and file report schemas remain
available. See the crate README for both public APIs and resource/failure scope.

At the full-record/terminal-module batch, coverage was 164 verified, 2 partial
and 186 unmapped original methods, with 188 distinct witnesses from 190 declarations
across 80 mapped targets and
zero architecture exclusions. Strict complete parity intentionally remains exit 2.
Other original contracts, existing SIGALRM/numerical partial gaps, M6 compatibility
and M7 paper-scale measurements retain their existing incomplete status. These
finite correctness contracts do not establish cross-language RNG/ABI or throughput
identity.

## Controlled feedback, terminal boundaries and owned runtimes

Fourteen complete original methods have owning regressions in one ordered batch:

```sh
cargo test --locked -p rmagna --test original_clifford_feedback_enumeration --test original_inactive_guard
cargo test --locked -p rmagna --lib original_virtual_clifford_contracts
cargo test --locked -p rmagna --lib original_virtual_trace_contracts
cargo test --locked -p rmagna --lib original_terminal_virtual_contracts
cargo test --locked -p rmagna --lib original_pauli_reuse_contracts
cargo test --locked -p rmagna --test original_pauli_terminal --test original_reentrant_callbacks
cargo test --locked -p rmagna --test original_owner_lifetimes --test original_scalar_thread_safety
```

Exact literal matrix and independently expanded circuit oracles retain original
controlled-Clifford decisions, register overwrites, all Pauli axes, reported-record
conditions, reset, fault order and earlier marginal completion. Real immutable
program and moment-cache ownership is checked inside test-only child modules.
Public coherent routing, exact physical-history enumeration, false guarded noise,
warm preparation, callback reentry/error recovery, detached owner lifetimes and
concurrent probability queries retain complete exact results and RNG state where
the contract calls for them. These are finite correctness and ownership checks.

Two intentionally vendored offline fixtures retain 24 original terminal callback
cases and 128 protocol/recovery/target stage vectors, with pinned original source,
AST where applicable, Native and protected-helper binary hashes. Capture reused
the retained source and binaries after complete 475-source validation and checked
original/literal equality. Rust execution requires no Native or Python process.
Target-stage unconditional moments uncompute and trace deferred target readouts;
the separate target-overlap metric conditions on the target boundary. Prescribed
impossible report flips remain conditional diagnostics. Native and Rust query,
construction, proposal, private-object and random-stream scopes stay explicit.

At this preceding batch snapshot, coverage was 178 verified, 2 partial and
172 unmapped, with zero architecture exclusions; 202 distinct witnesses from
204 declarations span 86 mapped targets. Existing partial gaps, remaining
original contracts, full compatibility and paper-scale experiments
remain incomplete. Strict complete-parity exit 2 remains intentional; successful
report creation and current source/ledger/manifest bindings are checked separately.

## Original reference layers and target networks

Seventeen complete original methods now have independent owning regressions:

```sh
cargo test --locked -p rmagna --test original_reference_layer --test original_reference_target
cargo test --locked -p rmagna --test original_target_preparation --test original_target_networks
```

The reference-layer tests preserve exact complex amplitudes, the initial global
omega cubed, all original fault locations and six ordered suffix assignments.
Independent dense matrices retain opposite signs for equal-location X/Y order.
A bounded offline fixture preserves all 24 original Random(260930) schedules,
with pinned source and original-method AST hashes. No Native process runs in
owning Rust tests, and no cross-language random-stream identity is assumed.

Target tests preserve quadratic auxiliary projections with norms 5/8 and 3/8,
every supported basis mass, Bell partial traces and encoded output order. Full
and truncated physical-noise sectors retain separate acceptance, target response,
error and rigorous omitted-sector bounds. Cancelled T/CS/CCZ and identical T
outputs at widths 1, 4, 16 and 64 use actual rank-zero, one-term contractions;
no exponential large-output enumeration is performed. Terminal AND callbacks
select the composed causal route without being executed during preparation.
Selected outputs and all original invalid modules remain explicit boundaries.

Rust prepares pure targets and reusable doubled-density overlaps. Native target
suffix layers, readout ancillas, private construction counters and internal
layouts describe different scopes. Actual Rust construction/query accounting,
stable warm families and bounded resources establish the behavioral counterpart.
These finite correctness witnesses do not establish Monte Carlo precision or
paper performance. At this batch snapshot, coverage was 195 verified, 2 partial
and 155 unmapped,
with zero architecture exclusions, 219 distinct witnesses, 221 declarations and
90 mapped targets. Complete parity and paper experiments remain incomplete.


## Original affine histories, owned branches and repeated noise laws

Nineteen complete original methods have owning tests in one ordered batch:

```sh
cargo test --locked -p rmagna --test original_capped_affine --test original_unified_core
cargo test --locked -p rmagna --test original_unified_admission --test original_unified_networks
cargo test --locked -p rmagna --test original_packed_guards --test original_noise_laws
cargo test --locked -p rmagna --test original_packed_distribution --test original_literal_ids
cargo test --locked -p rmagna --test original_resource_revalidation
```

The affine-history tests preserve the original finite draw counts, biased exact
weights, all Walsh interference zeros and adaptive conditional proposals. Eight
82-record draws retain a support of size 2^81 without enumerating it. All eight
supplied-noise assignments retain likelihood 3/2 and independently recover physical
acceptance 19/28 and target success 3/14. Rust's doubled probability support and
Native's mother-term counters have different scopes; fixed resources and actual
warm compilations provide explicit Rust observations.

Literal Gaussian path sums cover 140 cases, while 60 small noncommuting networks
retain every complex amplitude, initial phase, measurement projection and
chronological reset environment. Fixed input, positive/negative Y faults, CCZ
certificates, invalid path/arity/lifetime boundaries and literal slash IDs have
independent exact checks. Typed gate arity and immutable collected branches
replace the corresponding dynamically typed and private cache interfaces.

Repeated noise laws retain exact source categories, guards, rational survival,
importance products and 19+18 resumed entropy continuity. All 131 quarter-noise
locations and 4096 draws pass strict marginal and joint integer bounds across
64-bit boundaries. Canonical commuting Pauli-factor order, immutable Rust plans
and Rust entropy are documented substitutions for Native tuple/cache/packed
interfaces. These are finite law and correctness witnesses, without throughput
or cross-language RNG claims.

The new source-resource certificate admits the complete coherent source before
record projection, with explicit Native selection and resource limits. Rank-zero
recompilation and Native-policy errors cannot reuse a stale result or select a
fiber fallback. Earlier certificates remain usable; observed projected side work
is distinguished from source term counts. The API and a compiling example are
in the rmagna README.

At this batch snapshot, coverage was 214 verified, 2 partial and 136 unmapped,
with zero architecture exclusions: 238 distinct witnesses from 240 declarations
across 99 mapped targets.
Remaining original methods, full public compatibility, Monte Carlo precision and
paper-scale performance remain incomplete. Complete-parity exit 2 is intentional;
actual fresh report creation and current source/ledger/execution bindings must
still validate independently.


## Owned callback probabilities and direct affine boundary tasks

The final ordered batch adds five owning targets:

```sh
cargo test --locked -p rmagna --test original_callback_queries --test original_control_rules
cargo test --locked -p rmagna --test original_affine_feedback --test original_boundary_events
cargo test --locked -p rmagna --test original_direct_affine_boundary
```

All four true histories of the original general H/T callback and Y fault retain
literal complex vectors, exact single-sided probabilities and callback counts.
Owned scalar queries survive source deletion and work with side-only path,
entry and pair caps zero. Arbitrary-size declared constants, lazy exponents,
ordered rules and actual reported parents retain their explicit Rust types and
immutable declarations, without probing opaque callbacks.

The four complete affine-feedback methods match literal matrices and signed
projectors under both compilers, with all original joint flip/fault/event/word
combinations. Supplemental cases exercise every supported affine Clifford
family, even variable phases, 65/129 physical widths, high record indices,
empty controls and declared target/geometry/mask admission. True record legs
are restored after controllers; reported outcomes and words relabel once.
Opaque, nonlinear and controlled odd phases reject explicitly.

Mixed output/record scalar events complete the 129-qubit T-product witness,
including probability 1/2, X128/Y128 moments 1/(2 sqrt(2)), the original exact
linear identity, HTH probability and explicit commutation/path failures.
Analytical two-output/one-record cases cover all sixteen flip/fault combinations,
output order, record coherence, contradictory rows and typed admission errors.
The public examples are compiled as rmagna doctests.

The final direct task runs all 126 original-scenario draws and eight deterministic
flip supplements. Independent physical vectors retain total one, raw acceptance
and every X/Y/Z moment for X/Y/S/H/CX/CZ/PHASE2, including the Y fault after an
inactive control, measurement/reset lifetimes and output order [1,2,0]. Returned
reports are empty; three sentinel entropy states and entropy-call counts remain
unchanged. Actual final-query resource receipts and limits stay visible.

Eight complete original methods gain nine source-bound witnesses; the second
direct witness distinguishes duplicate report-flip cancellation. Current coverage
is 222 verified, 2 partial and 128 unmapped, with zero architecture exclusions:
247 distinct witnesses from 249 declarations across 104 targets. Completing this
issue batch does not establish complete original API coverage, complex feedback
sampling, Native cache/RNG identity, Monte Carlo precision or paper performance.
Fresh complete-parity audit exit 2 remains intentional and must still produce a
valid new report bound to the actual ledger, execution manifest and sources.

### Explicit Rust ownership and snapshot contracts (R04)

`rust-snapshot-contracts.json` records a separate decision for each of the 27
original methods assigned to R04, bound to their full source/method identities.
It specifies contracts consumed by R09 reference networks and R11 suffix/fault
packing. Validate it, optionally against the retained pinned source, with:

```sh
python3 benchmarks/magna_reproduction/snapshot_contracts.py --upstream "$MAGNA_REFERENCE"
cargo test --locked -p rmagna --test rust_snapshot_contracts
```

`OriginalAssignmentPlan::new` copies a borrowed typed source;
`from_owned` moves it. Each construction creates a session token. Replace a source
or control declaration by constructing a fresh plan. Existing lazy batches keep
the old snapshot, re-execute callbacks for every assignment, and release consumed
inputs. Ordinary inputs are copied again at each yield. Compact inputs retain
an immutable fault group and true record word; foreign tokens are rejected before
empty-group reuse. `OriginalCompactNoiseLayout` owns IXZY codebooks, supports
arbitrary-width typed codes, and captures each selected row before its first
yield. Report flips compose by XOR. Its JSON adapter refuses bool/negative/float
codes; fault-group snapshot counts describe retained groups, not avoided Native
compiler work.

The default execution policy is `LiteralPerAssignment`. Unexpected kernel
errors and quota refusals propagate once. `compile_with_kernel` is the same
captured/collected pipeline with a caller-supplied exact kernel, enabling backend
comparisons without replay. `compile` returns an owned certificate with independent
JSON exports and an input-only diagnostic SHA256; source identity is separate.
Probability queries perform no input hashing and have no probability-value cache. Downstream type probes locate existing artifacts in both Cargo deps and
per-target build output layouts, including a real relocated library/test binary.
They reuse dependency artifacts without nested Cargo builds.
This default path has no implicit Native preparation, automatic backend fallback,
or mutable Python option dictionary. The explicit F2 executor below adds a
separate, bounded preparation-fallback policy.

`OriginalTraceCache` is an optional bounded LRU keyed by source session and path
budget. It stores immutable traces without retaining source callbacks. Evicted
externally held `Arc` traces remain usable; their `Weak` references expire when
the last external owner drops. A budget change prepares separately and cannot
silently reuse a more generous result. Opaque callbacks are refused by the trace
compiler. The assignment service continues to run them freshly.

`circuit::FeedbackTemplate` exposes the fixed ordered incidence of external
decisions, partial assignments, guard expressions, virtual controls and final
selection offsets. Register versions are resolved to `(call,bit)` atoms. It is an
intermediate offset service, without executing a quantum circuit. Rust expanded
operation IDs replace private Native string anchors. `NamedPhasePathTensor`
preserves owned UTF8/NUL/non-BMP environment labels; invalid surrogate bytes are
rejected at JSON import. `SparseNoiseSampler` owns action buffers over the existing
exact categorical sampler. Guarded categories require the causal runtime rather
than silent guard removal.

The original R04 target ran 30 tests, including all 162 original partial-incidence queries,
all 64 borrowed/owned fault/event queries under both coherent compilers, and all 100
captured Native sparse/dense categorical choices/actions/weights. Sparse seeded
comparisons additionally check Rust RNG final state; default Python RNG identity
is a separate R06 concern. The three fixture generators use the identified
prebuilt helper and retained environment, and execute complete unchanged original
methods without a Native rebuild.

The original R04 snapshot promoted20 complete typed equivalents, kept6 methods
partial and left1 reference-tool method unmapped. F2 below qualifies two more
methods through an explicit Rust fallback policy. The remaining gaps cover
arbitrary cyclic/aliased Python metadata, metadata-keyed certificate caching
and source-tool compatibility; Native private dictionaries remain a typed-API
representation boundary.
Exact manifest-relative reference paths avoid basename-search ambiguity; this is
not a new Rust C++ header resolver. None of these gaps is an architecture exclusion
or removed from the original 352-method denominator. These decisions do not claim
paper benchmark completion or throughput parity.

### Installed Rust consumers (R05)

`cargo test --locked -p rmagna --test installed_cli_contracts` copies the current
executable and 31 small, hash-verified original task/decoder inputs into a temporary
working directory outside the checkout. It clears inherited environment/source
search settings,embeds a source-package import trap,and explicitly selects local
decoder modules. The binary includes its Python worker and generates its 15-entry certified phase
catalogue internally, without reading external catalogue files. No Python wheel, source tree, dependency
environment or Native build is copied.

The owning suite executes 35 installed CLI commands: validate/inspect/enumerate/run,
record success,nonlinear selection and its inverse,three-file terminal recovery,
projected/mixed targets,the complete small DK task,the three sampling-guide
examples,progress and pilot comparisons. Assertions cover resolved sampling-file
configuration, default affine history sampling, completed pilot counts, causal
execution routing, circuit format, the complete moment list, actionable selector
diagnostics, enumeration status and the DK output artifact. Same-Rust-seed outputs are reproduced;
Python Random trajectories and wheel namespace/signature identity are not claimed.
It also compiles and executes one downstream Rust consumer for both original
getting-started examples, with exact T-interference values,checks three rejected
API misuses,and checks a removed executable as OS NotFound. Existing compiled
libraries are reused across Cargo artifact layouts; no nested Cargo build occurs.
Every temporary installation is removed on success or unwinding failure.

Regenerate the 22 KiB input fixture without building anything:

```sh
python3 benchmarks/magna_reproduction/original_installed_inputs.py --upstream "$MAGNA_REFERENCE" --out "$NEW_INPUT_JSON"
```

The fixture contains original input texts and tutorial blocks, not wheel-run
results. Both full source hashes and the complete fixture hash are checked.
The universal Rust CLI takes explicit circuit/task/controller paths; it does not
execute the original Python runner or silently translate Native-only run.json
options. The library exposes file-task APIs under `rmagna::file_api` and operation
APIs under `rmagna::instrument`;downstream examples check these typed boundaries.

Fourteen R05 methods are verified as explicit Rust equivalents. The installed
conditional-noise method remains partial for Native-private preparation/reuse
counters,owned by R09 #1299. Python missing-extension/build-guidance remains
unmapped despite the separate Rust missing-executable check. Neither is an
architecture exclusion. These cases do not establish paper benchmark results.


### Numeric and record-proposal boundaries (R06)

`cargo test --locked -p rmagna --test remaining_numeric_contracts` adapts all five
R06 original methods. It exercises 30 independent and 30 externally certified
affine proposals, 120 exact protocol requests, 100 physical and 40 effective-rate
noise draws, all 35 scalar inputs and their weights, six estimator families and
all 512 finite scalar-ratio pairs. The unchanged occurrence suite retains its
560 packed trials; it is reused rather than reimplemented.

The public boundaries are explicit:

| Boundary | Rust contract |
| --- | --- |
| Real-record proposals | `OriginalIndependentRecordProposal` owns strict full-support probabilities (default one half). `OriginalAffineRecordProposal` checks real-record affine algebra and owns caller-supplied physical coverage evidence; it does not infer that physical coverage claim. Both use owner-bound R04 compact assignments and exact rational proposal masses. |
| RNG protocol | Caller-owned `RandRangeSource` requests and exhaustion match the captured schedules. A power-of-two affine request maps the original two-bit request to range four. Default SplitMix64 does not implement Python Random trajectories. |
| Finite uniform index | Opt-in `ModuloWordRangeSource` rejects the incomplete low modulo bucket and consumes zero words at bound one. The default masked `WordRangeSource` retains its separately documented convention. |
| Decimal contexts | The original 80-or-more-digit results remain reference observations. Rust retains exact field coefficients and rational weights, then correctly rounds scientific/binary64 output. All 70 scalar conversions match rounded reference bits; Python Decimal strings/context rounding are not an API promise. |
| Statistics | `ExactStatistics` is reused. Pairwise-difference covariance and independent closed forms validate all six families, including 78-digit differences and weights `1E-2000`/`1E2000`. Native underflow and tagged infinity exports are checked separately from finite scientific values. |
| Process rounding | The integer export kernel has no hardware-division fast/general route split. On supported Unix hosts, an isolated child gets `FE_UPWARD` from the platform C header, checks all 512 pairs and one third, and restores the saved rounding mode on normal return and injected panic. The parent test runner is unaffected. A platform C compiler is required for this header probe. |

The checked fixtures include all original source, producer and retained
Native/helper identities. Regenerate to new output paths:

```sh
python3 benchmarks/magna_reproduction/original_numeric_contracts.py --upstream "$MAGNA_REFERENCE" --native-helper "$MAGNA_NATIVE_HELPER" --out "$NEW_NUMERIC_JSON"
python3 benchmarks/magna_reproduction/original_numeric_512.py --upstream "$MAGNA_REFERENCE" --out "$NEW_512_JSON"
```

The first producer runs all five unchanged original methods with the existing
Native/helper environment. The second only compiles the small original standalone
C++ test with observation logging; all assertions remain enabled. Both check the
full pinned source before/after execution, refuse unsafe/existing destinations
before capture, and emit strict JSON. Native extensions and environments are
neither rebuilt nor copied. These contracts establish no paper throughput claim.


### Paper-specific proposal layer (B02)

`paper_proposals.py` reconstructs the v1 experiment-side probability laws. The
historical sampling drivers are identified by hashes in the deposit; their
source and exact random streams are not available. The reconstruction therefore
specifies a complete normalized distribution, rather than claiming identical
historical draws. Its parameters are checked against the pinned deposited data.

For cultivation, sample independent occupied locations at `q = p + 3/N`.
Draw ordinary channels for all but the last occupied location (last two for
RP2 d5). For that tail, mix its ordinary channel distribution with probability
`1/20` and its detector-passing conditional distribution with probability
`19/20`. Both branch masses contribute to the final proposal density. The
conditional normalizer includes all passing channel tuples with their original
weights. If none passes, use the ordinary tail law. With no occupied locations,
the empty pattern is unchanged. The ordinary mixture branch preserves support
when a proxy constraint is imperfect. Proxy signatures are input to this layer;
constructing and validating signatures for each complete physical task belongs
to the cultivation campaign, not these small distribution tests.

For logical distillation, enumerate all `4^9` physical Pauli patterns through the
pinned d3 matching recovery rule, with only syndromes given to that rule. The
resulting IXZY weight counts match the historical deposit exactly. Assign total
nonidentity residual probability `1/5`, split the three nonidentity classes in
their physical proportions at `p0=1/100`. Within each class, draw from the exact
conditional physical law at that rate. Weight selection and uniform selection
within each weight bucket reproduce every conditional pattern probability.
One set of fifteen physical patches can then be reweighted to `1/1000`, `3/1000`
and `1/100` by the product of physical-over-proposal factors. Residual classes
are offline proposal data; they are never runtime decoder inputs.

Build the small probe in the existing shared Cargo target, then run the required
entry point. Set `MAGNA_PAPER_PROPOSAL_PROBE` to that existing executable (or pass
`--rust-probe`); the Python entry point never starts a nested Cargo build.

```sh
cargo build --locked -p rmagna --example paper_proposal_probe
export MAGNA_PAPER_PROPOSAL_PROBE="${CARGO_TARGET_DIR:-target}/debug/examples/paper_proposal_probe"
python3 benchmarks/magna_reproduction/paper_benchmark.py proposal-check --manifest benchmarks/magna_reproduction/paper/proposals.json
cargo test --locked -p rmagna --test paper_proposal_integration
```

Successful validation requires both the finite distribution checks and the actual
Rust probe. Six finite cultivation cases cover 304 patterns, nonuniform channel
weights, impossible closure, one/two closing sites and all three reweighting
rates. Independent exact random transcripts replay every positive cultivation
branch at the CDF interval endpoints, including occurrence, prefix, mixture
and tail choices. Every residual class/weight endpoint and first/interior/last
bucket index execute; small residual models exhaust all physical indices.
Skipped/extra entropy, constant identity output and biased mixture/weight/bucket
draws fail even when the reported density remains correct.
The logical check classifies all 262144 physical patterns, verifies exact
support and normalization, and agrees with all three deposited exact logical
oracles and their leading coefficients. The Rust probe applies 128 patterns
under three rates and two causal strategies (768 evaluations), checks exact
weighted acceptance/error and physical noise masses, and observes all 768
decoder calls; 384 have distinct true/reported outcomes. The same probe runs
as an owning integration test in CI. Cargo embeds a SHA256 identity of all
`rmagna/src` files, workspace/package manifests, lockfile, `.cargo` files, the
build script, probe source/fixture, and Python model/draw oracle/generator. The
Python entry point independently compares the current files to that build-time
identity and checks the executable hash before/after execution. A retained
probe therefore rejects changed backend, model or build inputs until rebuilt.
This checks source freshness; it does not claim historical toolchain or RNG
identity. No nested Cargo build or copied environment is needed.

Regenerate the small data to fresh paths without copying the environment:

```sh
python3 benchmarks/magna_reproduction/original_logical_residuals.py --upstream "$MAGNA_REFERENCE" --paper-archive "$MAGNA_PAPER_ARCHIVE" --out "$NEW_RESIDUAL_JSON"
python3 benchmarks/magna_reproduction/paper_proposal_runtime_vectors.py --out "$NEW_RUNTIME_JSON"
```

The classifier capture needs the existing Stim/NumPy/PyMatching environment.
It verifies the entire pinned source and archive identity, reads only the six
needed deposited JSON files, and removes its import cache afterward. Ordinary
PR checks use committed small data and do not import these optional packages.
This deliverable adds no original-method promotions and executes no paper-scale
precision or timing campaign; those remain B03/B04/B05/B06.


### Original-operation complex feedback boundaries (R07)

`OriginalFeedbackBoundaryProgram` owns an R04 assignment-plan snapshot and
classifies authoritative control rules before sampling. Structurally affine
rules keep the existing direct static boundary route; controlled odd phase
arithmetic and general callbacks use an explicit bounded literal-prefix route.
This classification does not catch resource errors and retry another backend.
The existing `OriginalStaticTrace` API remains available for advanced direct
resource/catalogue policies; the general wrapper uses its default direct policy.

Opaque callbacks require `OriginalPhaseFeedback` metadata. Its live-wire set and
implicit single-wire axes, plus explicit extra even/odd parity axes, define a
fixed odd phase signature. Actual emissions are validated after normalized
phase aggregation: Pauli-frame conjugation changes phase signs but not parity.
Missing declarations fail at construction; non-Pauli/phase gates, undeclared
wires/axes or changed parity produce an explicit `FeedbackMismatch`. Typed
`OriginalDeclaredControl` rules are authoritative unitary declarations and need
no separate opaque-family metadata, including when their odd phase depends on
reports.

Prepare a program from the source, a map from opaque control IDs to families,
`OriginalFeedbackBoundaryOptions`, and `ScalarArithmetic`. Then call
`program.prepare_task(&task)` and `sampler.sample(&assignment, &mut rng)`.
The result owns the joint history mass, accepted joint mass, joint signed
moments, required reported/true bits, and actual compilation/query/callback/
entropy counters. The boundary task declares Pauli effects rather than a target
error metric. Do not divide the joint results implicitly; the caller knows the
sampling/likelihood contract. Source callbacks execute once per actual control,
with declared parent order. Earlier sampled reports are reused, and unrequested
final records (including junk in postselection) are integrated out.

Complex prefix queries stop before the next actual callback. Prior emissions
are frozen into pure literal extractors; exhaustive kernels never replay the
source callbacks or execute a future callback early. Prefix distributions are
physical and unconditioned on future postselection. Final acceptance and moments
apply postselection only after all callbacks. The service uses full exact
literal-prefix tables rather than a common-axis affine proposal shortcut; it
exports no Native common-axis certificate or private plan-cache counter and
retains no prefix-plan cache. This is a correctness route, with no matched
Native throughput or automatic fallback claim. Original scalar/kernel limits
still apply, together with prospective literal-record, branch/query, metadata,
source/gate-visit and cumulative entropy budgets. Metadata admission excludes
arbitrary-precision limbs, which have their existing arithmetic limit.

`cargo test --locked -p rmagna --test original_complex_boundary` exercises all
five assigned original methods through complete pinned Native branch tables and
explicit Rust word-stream replay. Python Random implementation/seed identity is
not promised. The owning suite covers even/odd routing, two callbacks with
future postselection/faults/report flips, omitted junk, the noncommuting T/H/T
reference, constructor/runtime declaration errors, normalized phase signatures,
limits before callbacks/entropy, and owned results after program drop. One
fixed-word counterexample distinguishes the unconditioned first decoder input
from the incorrectly future-conditioned law. Actual source mutations of family
validation, future-conditioning and callback freezing are all detected.

The portable producer runs all five unchanged original methods (50 sampler
draws), captures six full literal tables from their original exhaustive helper,
and adds a full literal table of the fifth method's exact source fixture. That
method's independent-reference/controller-order/RNG assertions still execute.
Source/frontend/helper/producer identities and attribution are retained. No
Native rebuild or environment copy is needed:

```sh
python3 benchmarks/magna_reproduction/original_complex_boundary.py --upstream "$MAGNA_REFERENCE" --native-helper "$MAGNA_NATIVE_HELPER" --out "$NEW_COMPLEX_JSON"
```


### Cooperative cancellation of long work (R08)

`CancellationToken` remains available from `rmagna::task` and now from
`rmagna::cancellation`. A token by itself retains the existing between-draw
contract. Opt into same-thread synchronous kernel safe points explicitly:

```rust,ignore
let observed = token.with_cooperative_scope(None, || {
    compiled.run_cancellable(&run_options, &token)
});
let report = observed.value?;
```

The scope covers phase terms, cold/prepared quadratic elimination steps,
Clifford fibers, and bounded chunks of signature work. Requests become observed
cancellation only at an actual safe point. Existing kernel errors propagate
through typed `ScalarError::Cancelled`; no panic drives cancellation. The
scope restores its previous context on return, error or unwind. Nested scopes
replace the parent temporarily; spawned threads need their own scope. Optional
`CheckpointObserver` instrumentation supports deterministic rendezvous and must
return. Arbitrary blocked in-process callbacks and individual OS or big-integer
calls are outside cooperative preemption. There is no hard wall-time guarantee
or automatic preparation cancellation unless preparation is inside the scope.

A cancelled in-flight row is `interrupted=1`, distinct from `completed`, `failed`
and `not_attempted`. Their sum equals `requested`. Only fully committed rows,
records, statistics and completed-resource counts survive. Actual attempted
work and consumed entropy are retained; nothing rewinds the caller's RNG or
invents a completed row. An ordinary decoder error remains a failure when no
safe point refused work, even if that decoder requested token cancellation.
Finalization errors retain their failure status rather than being hidden by
cancellation.

Managed process decoders poll active scopes while waiting for their session lock
or response. Poll waits are at most 10 ms; the positive exchange timeout remains
an absolute deadline including lock acquisition, serialization, I/O and
validation. This is a safe-point policy, not a real-time latency claim. A
termination handle independent of the session lock kills and reaps the direct
managed child before recording successful cancellation. Cleanup errors remain
errors. Termination poisons the whole shared worker and all bindings, including
another caller's uncommitted in-flight exchange; no request is retried.
Validated response commits and termination share the child lifecycle mutex.
When termination wins that ordering, even an already queued valid reply fails;
when the response commits first, its owned result remains valid. Descendant process
management is outside this direct-child contract. `ControllerProcess::try_wait`
inspects the actual managed child without taking the exchange lock.

`cargo test --locked -p rmagna --test long_operation_cancellation -- --show-output`
checks a single4096-term contraction at term4, cold/warm elimination at step3,
context restoration, committed prefixes and JSON counters, actual caller-owned
entropy after a callback, decoder-error precedence, blocked process response,
contended lock and registered-process batch cancellation. The process tests
check the actual child exit status (and PID absence on Unix), not a stopped flag.
No uncontrolled ten-million-row Rust workload or timing threshold is needed.

The pinned original SIGALRM method separately executes unchanged, including its
own ten-million-draw request, 0.2-second alarm, `Stop` exception assertion and
original time bound. Its actual timer/handler setter protocol and restoration
are captured; Rust does not claim that Python signal/exception ABI. Regenerate
the small original receipt in a fresh POSIX Python process:

```sh
python3 benchmarks/magna_reproduction/original_long_operation_cancellation.py --upstream "$MAGNA_REFERENCE" --out "$NEW_CANCELLATION_JSON"
```

The R09 diagnostic additionally exports `query_work` snapshots after compilation,
the first draw, same-assignment replays and the optional physical-noise pilot.
These are actual factory/evaluation observations on retained source/target
owners. The schema explicitly excludes direct unprepared expansion, bare phase
operations and transient cold-prefix owners; those routes keep their separate
execution-meter and logical-query metrics. An unavailable owner or retention
observation is null. Factory counts are monotonic, live geometry retention is
separate, and saturated counts cannot certify actual work. No warm-zero or
speedup threshold is imposed on a pilot result.

Fresh captures require these observations and a source identity embedded by the
Rust build. `evaluate_task`, its validator and the backend/build inputs are bound
by the same source manifest used by the proposal probe. The receipt also hashes
the diagnostic checker and identity verifier. To validate the current-source
contract explicitly:

```sh
python3 benchmarks/magna_reproduction/paper_benchmark.py check \
  --manifest benchmarks/magna_reproduction/paper/pilot.json \
  --results "$MAGNA_NEW_OUT" --require-query-work
```

Historical captures remain historical evidence under their retained runner
version. The default payload validator distinguishes absent historical metrics
from new required metrics; it never supplies zero observations for missing data.
The original 67,108,864-work pilot bound remains unchanged, including any logical
distillation or TQD admission refusals. Eight noisy draws do not establish paper
throughput or cross-language equality of sample means.

The R09 core-delivery pilot was captured at Rust commit
`5dd34a3dfd0d525f685511c4c4f86aac18dae097`, with compiled-input digest
`58995264dba6e73e9223bb7279bf3c214677310aa0527b7170ffdffdb7a89daf`.
All eight selected tasks were retained: BH2-T, BH2-S, BH10-T, color3, rp2-d3
and DK completed; logical-distillation and TQD3 retained configured admission
refusals. Both replays and eight noisy draws added zero observed scalar or
labelled-support factories for each successful task. BH/color/rp2 tasks retained
two scalar resources, and DK retained three scalar resources plus one labelled
support parent. These are actual Rust representation costs, separate from
Native private parent counts. Prescribed logical-distillation still succeeded;
affine setup required 92,856,620 signature work. TQD prescribed and affine setup
required 319,792,620 and 5,647,905,090 respectively, against the unchanged
67,108,864 cap. These results are a bounded pilot, not paper performance curves.

That historical R09 core delivery left the issue open and its ledger unchanged.
The later fixed-reference qualification adds the complete source task domains,
compiler continuation, numeric assignment reuse and retained-structure inventory.

### Fixed references, continuation and retained structure (R09)

`cargo test --locked -p rmagna --test fixed_reference_contracts -- --show-output`
executes the source-bound task, cache, quantum-query and continuation witnesses.
The full pinned `reference_reuse.cpp` fixture has eight source variants and 504
Pauli generators. Rust checks all 504 for each compiler (1,008 complete purified
states), including measurement/reset timing and both output permutations. The
parity-copy compiler also compares every raw frame coordinate and scalar phase;
shared-layer coordinates use exact physical-state equality across the different
coordinate conventions. Another 192 cases cross source/suffix compilers, T/CS/CCZ,
cancelled axes, new physical wires and nontrivial global phases; their 384
prepared event masses reuse the same scalar geometry, phase maps and resources.

`CompiledUnitary::prepare_continuation` captures the immutable source and compiles
only the supplied suffix from its raw Gaussian reference. Source assignments
retain an owned compact raw frame and the pre-reduction phase. Frozen endpoint
X/Z transports and phase-axis embeddings carry those assignments into a typed
`ContinuedUnitary`; source gates and fault locations are not replayed. The query
wrapper shares the suffix Gaussian and retains zero original gate positions.
The actual three program owners (source, suffix and query wrapper) are reported;
these are independent of Native's private three-parent implementation. The API
admits coherent width, suffix gates, raw paths, endpoint tables and a conservative
geometry-word model. That model excludes scalar limbs, allocator overhead,
existing source storage and separately prepared queries; it is not an RSS cap.
The current source token and every supplied query's dimensions/budgets remain
validated. Preparing from an already assigned view still captures its immutable
original source, rather than silently baking in its fault assignment.

Task execution shares one final numeric source assignment across acceptance,
target overlap and all Pauli moments. A completion mass query hands its view to
terminal evaluation; a history with an already confirmed exact mass constructs
one terminal view. Neither view enters a persistent value or callback cache.
The target path evaluates the existing prepared paired-density closure against
that source view and its independently compiled target: it does not rebuild a
concatenated source/target circuit or retain another source transport table.
The separate continuation API proves actual Clifford-suffix transport; the task
path uses its paired closure representation. Caller-retained `ResolvedHistory`
objects can each own one numeric view, outside the bounded evaluator caches.

`ReferenceStorageStatistics` inventories actual original positions, lowered
gates, raw/query Gaussian widths and distinct Gaussian owners, plus all weak
geometry slots, live entries and allocated slot capacity. The 1/3/7-layer
fixtures keep that complete inventory fixed during sampling. With native exact
marginals, the actual P/D/M layout counts are 3/1/0, 7/1/0 and 15/1/0; their
live shared scalar geometries are 4, 8 and 16. Thus Rust does not claim three
scalar resources independent of circuit layout. One source and one target
compiled program hold bounded family caches: at most the configured P+D+M
entries (defaults 64+16+64), one fixed phase resource per entry and at most one
labelled-support parent. Dimensions are bounded by admitted circuit/history
sizes; phase resources retain their own explicit rank, term and geometry
policies. Weak interning holds no strong resources, prunes expired slots on
preparation and never owns query caches. A 2,048-query one-entry LRU probe with
255 distinct event parities retains one resource, at most two weak slots and
four allocated weak-slot capacity. In-flight plans, separately retained Arcs,
external user plans and numeric draw workspaces are separate scopes; no total
process-memory or Native object-count equivalence is claimed.

Complete additional fixtures include 128 eager/lazy fault/report/event/Pauli
cells with an independent Bloch oracle, the original protocol/recovery/target
preparation, both irrational event masses and retained record entries, and 128
completed-history draws sharing one final assignment across six scalar queries.
Rust recovery modules number selected outputs from zero, so the source fixture
explicitly maps Native's selected wire1 to module wire0; the now-traced source
wire0 is an auxiliary slot. This preserves the reported inputs and output
masses. A target-normalization failure is counted as one failed Rust preparation
query and zero attempted draws, rather than Native's private query counter zero.
The existing 12 dense-feedback/compiler cells additionally report fixed complete
storage inventories through 12,288 draws, with no hot scalar/support factories.

The `evaluate_task` receipt now includes `reference_inventory` at all four work
stages: source assignment counts and actual source/target structure/weak-slot
inventories. Current-source `--require-query-work` checks require this inventory,
validate dimensions, capacities, stable program structure, monotonic assignment
counts and agreement with live geometry observations. Historical receipts remain
bound to their historical runner. The inventory reports growth and evictions;
it does not itself certify warm-zero behavior or throughput.

The current eight-task pilot is bound to compiled-input digest
`d7ba312d84db463e212f3abf3097245bd2022a3b96b4d196317d67ee14f98108`
and `evaluate_task` binary SHA-256
`924003dbb99b0804ed5054293b143eca64c687e2c09569187059da1a82e5c421`.
It was captured from the uncommitted working tree based on `829abcae7bd4f1acdd4b731fa79753db900c14ae`;
the source digest, rather than a claim of a clean commit, identifies its inputs.
The same six tasks complete and the two original signature-work refusals remain.
For BH2-T/BH2-S/BH10-T/color3/rp2-d3, source assignment counts are 0 after
compilation, 1 after the first query, 3 after two replays and 11 after eight pilot
draws. DK reports 0/2/6/22, including its history assignment. All six retain the
same full source/target structure, weak-slot counts and allocated capacity from
the first draw through the pilot, and add zero observed scalar/support factories.
The current B02 proposal check also passes the unchanged finite proposal/runtime
contract, including 768 real decoder invocations. These remain bounded pilot and
finite proposal results; B03-B06 own the paper campaign and publication evidence.

### Prepared exact noise and raw grouped weights (R10)

`cargo test --locked -p rmagna --test prepared_noise_batches -- --show-output`
executes the five complete source-bound R10 scenarios. The original Native
methods were also run unchanged using the existing pinned helper. Rust retains
all 139 interleaved action sites, 23/41 seed partition, 513-site fallback, group
sizes 1/2/17/308/512/513, 128-seed arbitrary 100-digit category fixture and its
47/81 partition, and 316-site/15-seed weighted/plain choices. Original ordered
multi-Pauli action descriptors and unreduced raw integer products are public
payloads; unit ratios including 3/3 are skipped before products, while cross-site
cancellation and zero-product denominators remain visible.

The new explicit seeded schedule groups occurrence totals and interns complete
ordered conditional distributions. It uses the existing finite bit-plane kernel
with an exact residual at `U == floor(p*2^64)`, so physical rational laws are not
silently approximated. Forced near-zero/near-one/equality cases, lane63 and an
independent joint-law check exercise the actual driver. `draw_scalar_seeded` is a
single-factor law/entropy ablation. Seed partitions and weighted/plain replay
agree within Rust; Native/Python and packed/scalar seed streams are distinct.
This is a library noise service, not automatic guarded FileTask batching or a
paper throughput campaign. Numerical models, count tables and output payloads
have separately declared bounds; their metadata is not process RSS.

The five mappings use unconditional tests in `prepared_noise_batches.rs` and a
source-bound compiler/list/run receipt. Exact sparse/action/raw-product assertions
reject reordered Pauli factors and perturbed weights. Removing the exact residual
must reject the forced cutoff case. Finite proposal and estimator contracts from
R06/B02 remain separate; a declared raw factor is not automatically an unbiased
importance likelihood.

### R11 compact transport and batch-local immutable packing

`cargo test --locked -p rmagna --test compact_fault_storage -- --show-output`
executes the complete pinned `compact_suffix.cpp` storage/range/manual-frame
scenarios against public adaptive Rust masks and phased frames, with the original
MT inputs and an independent set-valued Pauli oracle. Actual prepared suffixes,
retained entries and shared sign effects use the same compact representation.
An explicit high-width compiler diagnostic reports allocated mask/table scopes;
these are neither RSS nor an entire preparation peak. Admission remains a
conservative worst-case bound and can reject sparse instances.

The complete immutable-fault method uses its original +X/T/MX source, Z faults,
both record values, fresh batch boundaries and literal scalar comparisons.
`prepare_packed_probabilities` performs real static fault transport/law preparation
once for consecutive immutable group references in each batch. Mutable inputs
repack, foreign source tokens reject before shared-empty reuse, and controls
reject before callbacks. Existing literal/default task execution is unchanged.
Ordinary and compact inputs are true words; the noise-layout reported-word adapter
still applies report flips. Distinct inversions and strict JSON values are checked.

Actual production mutations truncate a high sparse word index, reuse the first
packed law across batches, and truncate the restored R10 15-way conditional.
The first two violate structural witnesses even when simple scalar values agree;
the last is caught by forced alternative14 selection. Together R10/R11 qualify
seven original methods (315 verified / 7 partial / 30 unmapped); full parity and
the R09 continuation/resource work remain open. Retained compiler/list/run
receipts bind every new witness to the final source and executed binary.

### R12 standalone decomposition and public module boundaries

```sh
python3 benchmarks/magna_reproduction/remaining_contracts.py standalone \
  --upstream "$MAGNA_UPSTREAM"
python3 benchmarks/magna_reproduction/remaining_contracts.py standalone \
  --upstream "$MAGNA_UPSTREAM" --catalogue-only \
  --rust-run drafts/magna-standalone-execution.json
cargo test --locked -p rmagna --test standalone_causal_knowledge \
  --test standalone_certificate_snapshots
cargo test --locked -p rmagna --test standalone_headers
```

The first command verifies the pinned source inventory, discovers every function,
`require` assertion and loop header in `causal.cpp` and `foundation.cpp`, checks
their complete semantic partition, and qualifies bound groups with compiler and
test-process receipts. Fresh execution records `drafts/magna-standalone-execution.json`;
`--record-rust-run PATH` selects another receipt, and `--rust-run PATH` reuses
one after checking its source, binary, compiler-artifact and test-result identities.
The command then creates only three temporary consumer files and runs
`cargo check --locked --offline`. It reuses the caller's Cargo cache/target and
removes the temporary consumer. Python orchestrates this check;
the four separate consumer modules import only public Rust types and have no
Python dependency. They cover reference-network probability, affine proposals,
file execution and file enumeration. The checked-in consumer is also the flat
Rust compilation witness. This qualifies the original header-availability method,
not either aggregate's numerical behavior.

The source-bound decomposition has 22 helpers, 66 groups, 217 assertions and
226 loop headers. With matching compiler/process receipts, all66 groups cover
all25 causal and192/192 foundation assertions, including all14 foundation helper
contexts and197 loop headers. Without execution receipts, those groups remain
unexecuted; declarations alone cannot pass the strict completion gate.

`UnitaryCircuit::compile_trace` explicitly compiles sealed fixed scalar families.
The shared compiler omits its separate open query projection. Preparation can use
the common exact full Clifford dilation, then sums every physical bra/ket output.
`TraceRuntime` retains event/magic-coordinate kernels, frozen Gaussian/phase maps
and independent original-location fault/rotation metadata. It owns neither the
original program nor its raw/query output-open kets. Actual `Weak` probes observe
their release; an external ordinary prepared plan can keep its own owners alive,
and its final drop is visible through the same probe. Structural kernel dimensions
and real factory observations supplement this evidence; they are not RSS.

`CompiledInstrument::into_trace_runtime` consumes an already parsed/lowered
coherent instrument, releases its warmed amplitude caches/catalog/program owners,
and preserves report-flip moments, exact record marginals, selection/parity
constants and physical fault validation. `TraceRuntime::sample_event_chain` draws
a declared identity-observable prefix chain from those closed kernels, retaining
exact absolute prefix and conditioning masses. Tests cover all66 original-location
Pauli frames, both compilers, complex dense moments, dependent event rows,
noncommuting updates, cross-word frames and owner/shape/resource refusals.

This mode is opt-in: callers declare all scalar layouts before release. Ordinary
amplitude-capable file/task evaluators stay available. Late arbitrary layouts,
callback/target-density migration, Native private arrays/counters, RNG-word ABI,
RSS and performance equivalence are outside this storage contract.

```sh
cargo test --locked -p rmagna --test standalone_foundation_contracts
python3 benchmarks/magna_reproduction/remaining_contracts.py standalone \
  --upstream "$MAGNA_UPSTREAM" --require-complete \
  --record-rust-run drafts/magna-standalone-execution.json
```

The strict result requires192/192 executed foundation assertions,58 groups,
14 helpers,197 loops and zero unresolved groups. Use `--rust-run PATH` to reuse
that receipt without recompiling unchanged sources. Missing trace groups,
unsupported aggregate promotions and stale source/compiler/binary identities
fail. `--catalogue-only` skips the external consumer and makes no header-compilation
claim; it still validates Rust execution. Ordinary `remaining_contracts.py check`
validates the discovery snapshot offline; the standalone command re-discovers the
actual pinned C++ source and reports causal/header qualification separately.

The foundation fixture retains the original random schedules and complete helper
contexts, including the1025-variable quadratic cases, all4374 composed-feedback
frame comparisons,240 general phase updates,16320 prepared Clifford assignments,
wide affine hulls and exact finite-set/sum oracles. New public primitives implement
fixed-width shifts/strict-above XOR, affine hulls, compact owned noise actions,
literal record-name normalization, signed affine-mixture certification, bounded
commuting-axis analysis and explicit dimension-changing rank-zero transport.
Arbitrary-precision empty REPEAT counts require an explicit parser opt-in, leaving
the default u64 syntax contract intact.

Each binding retains its representation decision: declared widths replace Native
trimmed words; owner-bound continuations replace private prefix matching; immutable
condition views replace mutable boundary sessions; separately compiled ideal-state
overlap replaces inverse-target measurement records. Rust accepts equivalent
parity spellings after Clifford-difference validation rather than exposing Native's
private strict flag. Numeric conditional laws are interned separately from action
metadata, and RNG words/private wire allocation are not a Native ABI. The sealed trace
storage boundary is qualified separately. Root and transitive fixture
sources, including the original MT generator and literal dense-gate helper, are
identity-bound.

The full41-site cached-noise fixture executes the actual shared
`PreparedNoiseSchedule` path for four scales and32 MT seeds, plus eight forced
non-dyadic threshold-equality cases. A literal per-lane rational comparison and
independent integer1:2:3 channel selection predict choices, original actions,
word counts/fingerprints, tail work and exact physical/proposal weights. This
oracle calls neither the packed threshold kernel nor the conditional sampler.
The constant-true source guard retains its proposal-scale exclusion. Packed and
ordinary scalar streams intentionally differ; each has a separate exact oracle.
The prepared owner holds the proposal law in this adapter, so its
`physical_probability` field is q; supplied p/q factors must recover p exactly.

[#1319](https://github.com/nzy1997/rust-qec/issues/1319) and
[#1320](https://github.com/nzy1997/rust-qec/issues/1320) are merged: they provide
value-aware incremental classical knowledge and complete certificate snapshots.
[#1321](https://github.com/nzy1997/rust-qec/issues/1321) and its trace-storage
follow-up [#1335](https://github.com/nzy1997/rust-qec/issues/1335) have complete
source-specific foundation bindings, subject to the execution gate above.
Missing entire groups/helpers/loops, adjacent fixture substitutions, stale
source/binary identities, incomplete compiler/run observations and unsupported
promotions fail validation. The current ledger records346 verified /4 partial /
2 unmapped, with6 outstanding methods. This does not establish full352-method
parity, Python/private-container identity or paper performance.

### B03 Bravyi-Haah paper campaign

```sh
cargo build --locked --release -p rmagna --example paper_bh_run
python3 benchmarks/magna_reproduction/paper_benchmark.py run \
  --manifest benchmarks/magna_reproduction/paper/bh.json \
  --upstream "$MAGNA_UPSTREAM" \
  --rust-example "${CARGO_TARGET_DIR:-target}/release/examples/paper_bh_run" \
  --out "$MAGNA_BH_RESULTS"
python3 benchmarks/magna_reproduction/paper_benchmark.py check \
  --manifest benchmarks/magna_reproduction/paper/bh.json \
  --results "$MAGNA_BH_RESULTS"
```

The immutable v1 design contains 82 timing batches and nine independent precision
points: 757,760 production draws, with one separate seed-zero warmup per cell.
Timing uses k=2,4,6,10,20,40,60,80,100, both T and matched S, p=0.001, 2,048 draws
and three repetitions, except ten at k=40,60. Precision uses the complete joint
T target at k=2,6,10 and p=0.0001,0.0003,0.001, with 65,536 draws per point and
the declared seeds. Both campaigns use per-input proposal q=2/(3k+8), preserving
the exact physical/proposal likelihood. Timing and precision samples are never
pooled. Every process runs serially; no original billion-draw campaign is rerun.
T/S timing repetitions share a seed as paired controls; their 167,936 runner
draw evaluations are not independent precision samples. The nine precision
points contain 589,824 separately seeded draw evaluations.

`paper_bh_run` uses the actual Rust `TaskEvaluator` and continuous `TaskStream`.
It separates compilation, eager query preparation, excluded warmup and production
sampling. Exact sufficient-statistic checkpoints retain joint sums, products,
weights and RNG state. Physical circuit width is separate from compiled/reference
width. The acceptance and complete-target families are constrained to quotient
rank zero and one retained term. The explicitly declared 17,179,869,184 logical
signature-work cap is a campaign policy; it is not a memory figure and does not
rewrite the earlier default-cap pilot refusals. No particular speedup is required.

The checker validates complete source/task/target bytes against the original pins,
allowing only the declared input-noise-rate replacement. It rebuilds every mean,
paired covariance and standard error from exact totals without simulation, and
compares precision points with independent code-weight equations. Those equations
use the literal encoding matrix and prove permutation symmetry before replacing
the exponential logical sum by binomial weights. The small 14-input case is also
checked over all 16,384 physical fault patterns; single-output fidelity differs
from the joint target and is rejected. Published exact values and source-derived
code fixtures retain attribution in `paper/bh.NOTICE.md`.

Failed cells and partial prefixes remain failures. A missing cell, changed target,
S proxy substituted for T, changed covariance, pooled warmup, debug executable or
mixed source/seed/budget contract cannot certify the campaign. A same-source,
same-executable `--resume` validates and reuses an ordered prefix. Every raw cell
has a checksum, compiled-input digest and exact checkpoint; `regenerated.json`
contains separate timing medians/ranges and analytical precision comparisons.
These are BH-specific results only; cultivation, distillation, code-switching and
TQD campaigns remain separate roadmap work.

### B04 cultivation precision and timing

See the [RP2 d5-T rare-event investigation](rp2-d5-rare-events.md) for the
3,692 versus 4 comparison, the reproducible exact three-fault result, and
the proposed protocol for future rare-event benchmarks.
The [higher-rate follow-up](rp2-d5-higher-rates.md) quantifies how often
the archived Rust proposal misses the exact three-fault contribution.

```sh
cargo build --locked --release -p rmagna --example paper_cultivation_run
python3 benchmarks/magna_reproduction/paper_benchmark.py run \
  --manifest benchmarks/magna_reproduction/paper/cultivation-pilot.json \
  --upstream "$MAGNA_UPSTREAM" --rust-example "$MAGNA_CULTIVATION_RUNNER" \
  --out "$MAGNA_CULTIVATION_PILOT"
python3 benchmarks/magna_reproduction/paper_benchmark.py run \
  --manifest benchmarks/magna_reproduction/paper/cultivation.json \
  --upstream "$MAGNA_UPSTREAM" --rust-example "$MAGNA_CULTIVATION_RUNNER" \
  --archive "$MAGNA_PAPER_ARCHIVE" --out "$MAGNA_CULTIVATION_RESULTS" \
  --jobs "$MAGNA_PRECISION_WORKERS"
python3 benchmarks/magna_reproduction/paper_benchmark.py check \
  --manifest benchmarks/magna_reproduction/paper/cultivation.json \
  --results "$MAGNA_CULTIVATION_RESULTS"
```

The full plan uses four pinned public T circuits and their complete task and
target files. Its 20 physical acceptance batches have 2^24 draws each and its
20 independent accepted-failure batches have 2^22 draws at d3, 2^27 at Color5
and 2^26 at RP2 d5. The 1,384,120,320 precision draws exclude the 12 single-thread
timing batches and the warmups. `--resume` validates every completed range before
issuing missing ranges. A failed or timed-out range remains in its raw receipt.
Freeze a copy of the optimized producer before replacing a shared Cargo target.

At each physical rate the sampler sets the total probability at every original
noise category, including explicit readout errors. It preserves the equal
conditional channel probabilities in these four inputs. Failure batches use
`q=p+3/N` and the exact 19/20 closing mixture on the last occupied site, or the
last two occupied sites at RP2 d5. The full-support branch remains available.
Reverse Pauli propagation retains the selected signs that commute through the
T rotations. These constraints also certify zero contributions for rejected
fault assignments. Assignments with equivalent score signatures reuse exact
contributions, and cache misses use the original full T circuit. A zero
acceptance mass certifies zero target-error mass. An exact histogram stores the
unit-weight joint acceptance and error masses with a description of P/Q.

The report recomputes conditional error by dividing the closing batch's weighted
mean joint error by the physical batch's mean acceptance. Its delta variance
includes both independent means. No positive error observation gives an
unresolved conditional estimate. Timing reports sampling per attempted draw
and reports preparation separately. Preparation includes input loading, detector
and sampler setup, compilation, and exact query preparation. Time to the observed
precision reports worker elapsed seconds and the attained relative standard error.
Parallel worker seconds sum elapsed intervals and can exceed campaign wall time.

#### Matched rmagna and Magna timing

[PR #1346](https://github.com/nzy1997/rust-qec/pull/1346) measured both
backends on an Apple M4 (macOS ARM64), using one thread and physical noise
rate `p = 0.001`. Both integrated acceptance and target-error masses on the
same four full-T circuits. The comparison used original Magna
`56847478c840395735146ef1e1ccdc3d8aedc10f`, with six 1,024-attempt batches per
circuit and backend across two runs. Both runs used seeds `2026100101`,
`2026100102`, and `2026100103`.

Rust preparation includes loading inputs, detector and sampler setup,
compilation, and exact query preparation. Magna preparation times
`compile_circuit` with physical sampling. Sampling measures production work
per attempted draw. Process startup and each runner's one warmup draw are
outside both timers. Each timing column takes the median across batches.
Total time adds preparation and sampling within each batch before taking
the median. Speedup divides the Magna total median by the Rust total median.
The full-scoring percentage pools all six Rust batches and counts
attempts entering the exact full-T scoring path, which can skip the target
query at exact zero acceptance.

| Circuit | Rust prep (ms) | Magna prep (ms) | Rust sampling (µs/attempt) | Magna sampling (µs/attempt) | Rust full scoring | Rust total (ms) | Magna total (ms) | Total speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Color d3 | 6.40 | 45.86 | 0.86 | 4.51 | 1.17% | 7.22 | 50.49 | 6.99× |
| Color d5 | 19.14 | 25.30 | 4.27 | 8.27 | 1.50% | 23.45 | 33.76 | 1.44× |
| RP2 d3-T | 4.22 | 8.16 | 1.84 | 4.75 | 2.83% | 6.13 | 12.97 | 2.12× |
| RP2 d5-T | 18.37 | 23.92 | 5.24 | 6.77 | 2.73% | 23.52 | 30.86 | 1.31× |

Rust had the lower total time in all 24 paired batches. The PR also reports
16,384 exact draw-by-draw comparisons and 36 matching exact histograms in the
Rust A/B check. To replay the comparison, run the Rust/Magna command in
[PR #1346](https://github.com/nzy1997/rust-qec/pull/1346) twice with distinct
output directories.

#### Historical comparison — sealed v1

The [sealed v1 evidence](https://github.com/nzy1997/rust-qec/releases/tag/magna-paper-2610.22315-v1)
records the earlier builds. Its matched-peer table reports the median
**sampling time in µs per attempt**, with preparation and process startup
outside the timer. The runs used one thread on macOS ARM64, `p = 0.001`, and
three 1,024-attempt batches per circuit and backend. PPVM used 128 attempts per
batch for RP2 d5-T and a coefficient threshold of `1e-10`.

| Circuit | rmagna | Magna | Clifft 0.11 | SymFT | PPVM |
| --- | ---: | ---: | ---: | ---: | ---: |
| Color d3 | 107.23 | 4.74 | 0.332 | 0.261 | 17.00 |
| Color d5 | 231.31 | 9.21 | 21.51 | 5.53 | 496.40 |
| RP2 d3-T | 148.26 | 7.06 | 3.89 | 2.52 | 84.82 |
| RP2 d5-T | 333.13 | 7.48 | 7,770.61 | 2,111.63 | 149,936.68 |

The older Rust and Magna timings integrate masses. Clifft, SymFT, and PPVM
sample Born outcomes. Comparing time to the same statistical precision across
these estimators would also require their variances.

#### Reproducing the sealed v1 matched-peer protocol

Place the verified matched replay in the full results directory as `matched-peers`
before running the full `check` command. The deposited 20-point curves and 20 Table II records are checked against their
archive member hashes. The historical kernel, inputs, host, throughput scopes
and Tsim failures retain their original identities. The matched public-input
replay is separate. It uses Rust, pinned upstream Magna, Clifft 0.11.0, SymFT
`c89b9851` and PPVM `7b2e1bcb` on one host, with three batches of 1,024 attempts
per backend and family. The PPVM RP2 d5 batches use 128 attempts and the published
`1e-10` coefficient threshold. The sampled backends implement the same signed
postselection and terminal target measurement. The report keeps integrated and
Born-sampled output scopes visible and checks agreement on acceptance at the
timing sample size. These short batches have limited rare-error resolution.

```sh
python3 benchmarks/magna_reproduction/cultivation_peers.py run \
  --upstream "$MAGNA_UPSTREAM" --rust-example "$MAGNA_CULTIVATION_RUNNER" \
  --python "$MAGNA_PEER_PYTHON" --backends magna clifft symft ppvm \
  --symft-archive "$SYMFT_PINNED_ARCHIVE" --symft-extension-sha256 "$SYMFT_BUILD_SHA256" \
  --ppvm-executable "$PPVM_CULTIVATION_RUNNER" \
  --out "$MAGNA_CULTIVATION_RESULTS/matched-peers"
python3 benchmarks/magna_reproduction/cultivation_peers.py check \
  --results "$MAGNA_CULTIVATION_RESULTS/matched-peers"
```

Use the pinned peer packages on the peer Python search path. Obtain
`SYMFT_BUILD_SHA256` from the extension produced by the pinned SymFT source
build. The worker verifies this digest on the loaded extension. The original
matched capture uses a pinned receipt that binds its host, score contract,
build and all six previously failed attempts. New measurements record the host
fingerprint and score contract in each timing stage. Reuse checks the complete
source batch inventory and the current machine fingerprint. The derived receipt
retains all source batches and stores its source receipts by SHA-256.
`--backends` controls which backends may execute. Retrying a failed cell
requires selecting its backend and passing `--retry-failed` together.
To verify a separately recorded run, pass its receipt digest with
`check --expected-receipt-sha256`. The paper bundle binds the raw receipts
through its sealed index.
The PPVM standalone
driver is `peers/ppvm_cultivation.rs`. Its Cargo adapter uses the pinned source's
`ppvm-stim`, `ppvm-pauli-sum` and `ppvm-tableau` crates, plus `serde` and
`serde_json`, with versions projected from that source's lockfile. Build with
`PPVM_CULTIVATION_SOURCE_COMMIT` set to the full pinned commit. The PPVM adapter
conjugates unsupported inverted measurements by a noiseless anticommuting Pauli
on each side. This preserves the projected qubit and the sign of the report
seen by feedback and detector scoring. A retry can retain the failed raw attempt
and reuse completed counterpart timings with `--reuse` and `--retry-failed`.

### B05 decoder precision and timing

Build the three release examples in one invocation and reuse the protected
decoder Python environment. Set `MAGNA_DECODER_RESULTS` to a new result root.
Use the virtual environment's launcher path in `MAGNA_PYTHON`.

```sh
cargo build --locked --release -p rmagna \
  --example paper_logical_distillation_run --example paper_decoder_run --example paper_tqd_run
run_decoder_campaign() {
  python3 benchmarks/magna_reproduction/paper_benchmark.py run \
    --manifest "benchmarks/magna_reproduction/paper/$1.json" \
    --upstream "$MAGNA_UPSTREAM" --python "$MAGNA_PYTHON" \
    --rust-example "${CARGO_TARGET_DIR:-target}/release/examples/$2" \
    --archive "$MAGNA_PAPER_DEPOSIT" --out "$MAGNA_DECODER_RESULTS/$1" --jobs 8
}
run_decoder_campaign logical-distillation paper_logical_distillation_run
run_decoder_campaign code-switching paper_decoder_run
run_decoder_campaign tqd paper_tqd_run
python3 benchmarks/magna_reproduction/paper_benchmark.py check \
  --manifest benchmarks/magna_reproduction/paper/decoder_workloads.json \
  --results "$MAGNA_DECODER_RESULTS"
```

Logical distillation uses all 102 physical qubits and 15 input recovery stages.
It reweights 16,384 independent draws jointly at the three Figure 5 rates and
recomputes the exact proposal probabilities and cross-rate covariance. Its
separate 16,384-attempt timing batch runs the full decoder serially. The timing
and precision cohorts use separate draw addresses.

Code switching uses 21,757,952 precision draws across DK, WG-S and WG-T. DK
executes the pinned Steane CSS recovery. The verifier checks recorded six-bit
syndromes and responses against the stabilizer check supports. The two WG
inputs retain their eight ideal terminal readouts with zero fault probability.
The precision batches store exact joint acceptance and error by fault count
for likelihood reweighting and paired conditional variance.

TQD covers all 18,432 physical draws at the 15 deposited size/rate points. The
Rust decoder receives reported records through the pinned author bindings. An
explicit readout flip at each size verifies the feedback boundary. The full
four-logical-qubit branch has norm `5/8`. The author approximation consumes the
same physical fault lists and runs 32 nested trials in each unflagged flux
sector. Version 2 scores logical Z failures on the retained blue/red outputs.
Green is measured in the Z basis at exit, so a green-only residual Z changes
only the phase of the selected measurement branch. Green X residuals still
participate in flux screening and in generating twisted Z errors on all colors.
Author payloads declare `logical_z_colors: ["b", "r"]`; new reports use
`rmagna.paper-tqd-report.v2`. Archived version 1 reports retain their original
three-color scoring, and the checker rejects mixed scoring versions in a capture.
The offline report computes the full curve, flux-matched curves and
their paired difference. It keeps the deposited term counts `4/2/1` and the
observed Rust resources in their respective query families.

Each workload has a `-pilot.json` plan for exercising its capture and checker.
Use separate result paths for pilots. The combined checker requires every
full campaign. The timing trials run serially with one excluded warmup each.
Rust sampling time includes fault generation and probability evaluation. The
report subtracts observed decoder time within each trial before taking the
median, and retains the historical clocks, input hashes and seeds. A precision
estimate with zero observed errors retains unresolved precision.

The result directory retains each completed range and any failed worker output.
The same command with `--resume` reuses verified ranges on the same producer,
source and worker policy. Retain the release binary while the shared build
directory is reused for another workload.

The TQD author subprocess ignores Python environment variables and the user
site. The offline checker admits the three original complete OMEN receipts
by their exact SHA-256 values and rechecks their inputs, raw batches, and
reports. Resuming a run requires the current producer and runner identities.

### B06 offline paper evidence

The [paper evidence release](https://github.com/nzy1997/rust-qec/releases/tag/magna-paper-2610.22315-v1)
provides the compressed bundle and its SHA-256 checksum. Extract the bundle
and set `MAGNA_EVIDENCE_BUNDLE` to its root directory.

The paper bundle uses the v1 archive, reviewed source revisions and retained
independent raw captures. Its `raw/` directory holds the BH, cultivation,
decoder-workload and provenance trees. Each raw file is bound by size and
SHA-256 in a sealed index. The repository pins the index and the Git tree used
to verify each capture. Use a checkout that contains those Git objects.

```sh
MAGNA_PAPER_EVIDENCE_ROOT="$MAGNA_EVIDENCE_BUNDLE" make magna-paper-evidence-check
python3 -B benchmarks/magna_reproduction/paper_evidence.py \
  --results "$MAGNA_EVIDENCE_BUNDLE" --out "$MAGNA_REGENERATED_DATA"
python3 -B benchmarks/magna_reproduction/paper_evidence_plot.py \
  --data "$MAGNA_REGENERATED_DATA/regenerated.json" --out "$MAGNA_REGENERATED_FIGURES"
```

The checker extracts a temporary source snapshot from local Git and recomputes
each campaign with its original offline verifier. It needs the standard
library, Python 3.12 or later with tar extraction filters, and Git with all
three pinned source snapshots available locally. A shallow or partial clone
must already have those commits, trees, and blobs. Verification disables Git
transports and Python site packages. Plotting is
a separate step using Matplotlib. The regenerated CSV files carry the measured
curves, uncertainties, timing rows and cultivation representation counts.
The code-switching plot labels the deposited Daguerre–Kim tomography fit
and Table I point separately from the simulator's target-overlap estimates.
The logical-distillation plot retains the published leading-order guide.
Open triangles mark unresolved points at the plot boundary.
The cultivation comparison labels each backend's count and keeps deposited
sampling and same-host matched sampling in separate panels. The JSON keeps
the exact covariance, workload and build identities, failed attempts,
measured ablations, and remaining parity gaps.

To assemble the bundle, arrange the existing full result directories at
`raw/bh`, `raw/cultivation`, and `raw/decoder-workloads`. Retain provenance
receipts under `raw/provenance` and the corrected matched cultivation run
under `raw/cultivation/matched-peers`. Capture the work comparison once with
the release example and put its source digest in `ablation_source_sha256` in
the source plan.

```sh
cargo build --locked --release -p rmagna --example paper_ablation_run
python3 -B benchmarks/magna_reproduction/paper_evidence_ablations.py \
  --runner "${CARGO_TARGET_DIR:-target}/release/examples/paper_ablation_run" \
  --results "$MAGNA_EVIDENCE_BUNDLE/raw/provenance/ablations.json"
```

The probe changes one of the template, compiler or history sampler policies
at a time and checks exact mass for both equally probable reported histories
of the same small circuit. Its scalar and packed comparison supplies identical
finite thresholds and conceptual words. It counts calls to the word or plane
provider with the bit planes already built. These measurements report work
within the probe's fixtures.

Pass an unsealed source plan with the reviewed commit, tree and campaign plan
hashes to `paper_evidence.py --seal --manifest PLAN --results BUNDLE --archive DEPOSIT`.
Sealing adds the hash-verified historical BH data and overview and writes the
derived artifacts, index and finalized plan together in `sealed/`. The
bundled curves preserve the paper's deposited values and independent Rust
estimates with their own sample counts. Decoder clocks are subtracted per trial
before taking the median. The paper evidence and same-host matched timings
retain separate repeats and host identities. Cultivation retains positive-error
counts, relative standard errors and worker time for each precision point,
separate from the sampling time table. The broader #794 and #601
publication protocols have their own readiness checks.


### F1 installed fixed-reference reuse

[#1339](https://github.com/nzy1997/rust-qec/issues/1339) completes the installed
conditional-noise method through a statically linked public Rust consumer run
outside the checkout with an empty inherited environment and a rejecting local
source-package stub. It uses the pinned five-operation circuit, output2, ideal
zero target,64 shots and seed3. The existing installed CLI numerical checks stay
in place. Both compiler strategies and both history samplers now qualify reuse
within one process and one `CompiledFileTask`, using three narrow read-only
getters for actual retained source/target work, structure and numeric assignments.

The Rust representation has one source insertion program and one captured ideal
target, with query families attached to the source. Unlike Native's private count
of three parents, it explicitly configures `QueryPreparation::Native` and calls
`prepare_sampling` before the qualified draw interval. The default cold-query
policy is preserved and separately observed: a successful preparation receipt
with cold families does not certify full retention. No warmup is hidden.

For this fixture, the source/target physical widths are5/1, with one distinct
reference boundary apiece. Exact-marginal preparation constructs4 closures,
4 geometries,4 phase maps and4 resources; affine-support preparation constructs
2 closures/geometries/maps/resources plus one support parent (2 contractions).
The target needs no query factories. The64 draws add zero factories or source
compilations, retain the same full structural inventory (including weak slots
and capacity), observe128 history groups, and increase source numeric assignments
by320 or192 respectively. These are measured roles and dimensions, not process
RSS, allocator bytes, private object identity or universal fixture constants.
Exact enumeration runs after the captured draw snapshots and establishes
acceptance1/error1/12 for every combination.

```sh
cargo test --locked -p rmagna --test installed_cli_contracts -- --show-output
python3 -B benchmarks/magna_reproduction/remaining_contracts.py check
python3 -I -m unittest discover -s benchmarks/magna_reproduction -p 'test_*.py'
```

The consumer requires present, unsaturated diagnostics and observes real factory
and assignment/evaluation growth across stages, so missing or constant-zero
snapshots cannot qualify. An actual compiled probability-service mutation that
reconstructs an equivalent Native resource for each query still passes the exact
acceptance1/error1/12 checks, then fails the captured hot-factory assertion
(4 to324 closures/maps/resources). The production source is restored byte for
byte before positive verification. This promotion covers the original method
under the explicit Rust representation above; the denominator remains352.

Follow-ups [F2 #1340](https://github.com/nzy1997/rust-qec/issues/1340) (opt-in
fallback with captured-input ownership) and
[F3 #1341](https://github.com/nzy1997/rust-qec/issues/1341) (metadata/tooling
compatibility decisions) have no hard dependency on F1. Their implementation
and decision scopes are documented below.


### F2 captured-input preparation fallback

[#1340](https://github.com/nzy1997/rust-qec/issues/1340) adds the explicit
`OriginalAssignmentPlan::executor(PrepareOrLiteral, options)` policy. The ordinary
plan APIs and default `LiteralPerAssignment` path keep their existing contract.
One call captures admitted input values and chronologically collects and lowers rule decisions
before attempting the existing global affine trace. A successful global query
returns an exact probability without a literal branch. A supported refusal
consumes the frozen lowering in one literal compilation and returns its complete
owned certificate. Preparation is per call; no structure/result cache or Native
performance equivalence is claimed.

The whitelist is deliberately closed: coherent-source geometry exceeding the
separate preparation cap while still fitting the immutable source hard cap;
and the exact authoritative `controlled odd phase requires complex feedback`
non-applicability. Other declaration, input, owner, lifetime, source hard-budget,
query-policy, arithmetic, observer and literal errors propagate once. The source
preparation cap applies only to source compiler geometry; scalar query limits
remain independently explicit. No source quota is increased on fallback.

`compile_with_boundary` exposes an optional post-attempt comparison observer
with a detached mutable scratch assignment and the actual refusal reason. The
retained true bits, faults, report flips and collected decisions are inaccessible
to that mutation. Even an observer error with the same shape as a whitelisted
preparation refusal propagates without retry. The core callback and literal
compiler sites count actual work, including alternate dispatches. Per-call
observations include failures, mark saturated counts as uncertifiable, and require quiescent
source clones for attribution; results retain their own snapshot.

Both pinned methods are qualified under this explicit Rust representation. The
empty-operation positive-state fixture with zero preparation geometry reports
one attempted preparation, one literal compilation and probability1, with both
output amplitudes exactly1/sqrt(2). The MZ/CONTROL/MX rule `1 + record_bit` fixture
reports one rule collection before the boundary and one literal compilation
with zero replay, retaining exact probability and phase-sensitive amplitudes
when the caller Arc and scratch records/faults/report flips are mutated. Both
compiler strategies and additional metadata cases are covered. Rust rejects this
controlled-odd-phase declaration structurally; it does not reproduce Native's
private prepared-plan, normal/resource dictionaries or rule-evaluation ABI.

The six additional tests also cover actual prepared success, all four record
words and Pauli faults/report flips for affine `1 + 6*record_bit`, non-dyadic
masses with signed readouts and Pauli faults,128 correlated two-wire feedback/
report-flip/readout-sign cases against an independent analytic oracle, fresh
per-call observations, foreign ownership, invalid inputs, source
hard caps, chronological callback failures, and refusal to retry query/boundary
or literal failures. Actual compiled mutations replay a rule, repack modified
scratch, compile a second literal branch or retry an unexpected boundary error;
each is rejected, including cases with unchanged exact mass. Production bytes
are restored before the final positive checks. The binding validator rejects
joint ledger rewrites that substitute the old literal-only witnesses for the
complete F2 transition/ownership/error-order closure.

```sh
cargo test --locked -p rmagna --test rust_snapshot_contracts -- --show-output
python3 -B benchmarks/magna_reproduction/remaining_contracts.py check
python3 -I -m unittest discover -s benchmarks/magna_reproduction -p 'test_*.py'
```

The ledger now records346 verified /4 partial /2 unmapped original methods,
with the original352-method denominator unchanged. The six remaining methods
belong to [F3 #1341](https://github.com/nzy1997/rust-qec/issues/1341); no unrelated
method is promoted and no full Python/private-object or paper-performance parity
is asserted by F2.

### F3 explicit compatibility boundaries

[#1341](https://github.com/nzy1997/rust-qec/issues/1341) records the six remaining
whole original-method contracts in `compatibility-boundaries.json`. The checked
product choice remains an independent Rust simulator plus paper experiments.
The report separates source-bound supported subsets from twelve unimplemented
original obligations. The ledger remains346 verified /4 partial /2 unmapped,
with all352 original IDs retained. Completing this decision issue does not
establish full original-method, Python/private-object or paper-performance parity.

```sh
python3 -B benchmarks/magna_reproduction/remaining_contracts.py compatibility \
  --upstream "$MAGNA_UPSTREAM"
python3 -B benchmarks/magna_reproduction/remaining_contracts.py check
python3 -I -m unittest discover -s benchmarks/magna_reproduction -p 'test_*.py'
```

The compatibility command verifies the complete pinned source inventory,
method/helper contexts and required helper files, approved typed subset witnesses,
current source owners, all352 IDs and the closed decision/obligation schemas.
The ordinary `check` command includes this gate too. Reports calculate current
ledger counts rather than assuming F1/F2 were promoted. Rust witnesses are
source-bound declarations in this command; it explicitly reports no Rust
execution. Compiler/process receipts and actual supported-subset replay are
separate evidence and never turn a policy decision into original parity.

| Original area | Supported boundary | Unimplemented original capability |
| --- | --- | --- |
| Public/deferred IR ownership (two methods) | Typed operation ownership; borrowed snapshots and owned transfer; explicit source replacement | Arbitrary annotation aliases/cycles, graph-preserving public deepcopy, mutable-leaf identity and nested prepared matching |
| Guarded-noise lowering | Owned physical categorical actions and fault identities, distinct from the pinned inspection hook | Python NoiseDraw/hook projection/validation and anchor-only lowered-output interface; the hook discards extra rather than retaining it |
| Prepared mutation/certificate caching | Owned returned JSON, explicit immutable source sessions and exact probability-value LRU | Scoped acyclic nested metadata mutation detection, metadata-keyed branch-certificate LRU and metadata-preserving cached branch copies; pinned prepared fingerprints reject cycles |
| Source navigation | Explicit manifest-relative paths, existence/hash/symlink admission | Unique recursive basename lookup with zero/one/multiple-match semantics |
| Installation | Independent Rust executable/API; missing-program OS error belongs to caller/launcher | CPython extension-import/build-script diagnostic and circular-import behavior |

Typed labels/operations remain part of explicit source/input identity. There is
no arbitrary annotation metadata API whose edits could participate in identity.
`OriginalProbabilityCache` stores exact scalar values for source-session and
compiled physical-state keys; it still constructs fresh branches and executes
callbacks. That is distinct from caching metadata-bearing branch certificates.
An owned certificate JSON export is not an annotation graph snapshot API.

Rust can represent aliases and cycles. If graph compatibility is selected,
G1 first defines a budgeted node arena with reference edges and an explicit
scalar/key/custom-object domain. G2 defines memoized public copies preserving
internal aliases/cycles and caller isolation, consumed-owner transfer requiring
caller relinquishment, and nested mutation/prepared-match behavior. G3 then
adds metadata-sensitive identity/invalidation, bounded certificate LRU and
returned graph isolation. These are prospective requirements, not implemented
Rust or JSON-tree APIs. Exact arbitrary Python custom-object/copy-hook behavior
may require a declared compatibility layer rather than only a container arena.

N1 (literal Python NoiseDraw/test-hook projection, validation and anchor-only
lowering), S1 (recursive source lookup) and I1 (explicit CPython distribution/loader
compatibility) have no graph dependency and are additional, unselected scope.
No wrapper is added merely to relabel coverage. A missing executable cannot
execute its own diagnostic: its OS-level failure is observed by the caller,
which may choose a launcher/build hint as a separate product feature.

The pinned guarded-noise hook passes only kind/first-qubit pairs to Native;
`extra` never crosses that boundary. Its C++ lowering ignores those supplied
actions and retains an assignment anchor. The original mutation-equality test
therefore establishes stable output, not retention of extra or compilation of
the supplied action. N1 records that literal interface separately from the
stronger Rust physical-action ownership witness. No metadata graph is required
to implement this projection.

Public IR/defer copies preserve aliases/cycles, but prepared initialization
computes a JSON fingerprint that rejects cyclic containers. The scoped cache
test uses acyclic `metadata={"marks": [1]}` and asserts returned-copy isolation
and metadata-only invalidation, not alias identity or cyclic certificates. The
prospective graph model above is additional scope; it must not be attributed to
that original prepared/cache path.

The compatibility probe executes selected pinned pure-source functions without
importing Native: it captures the hook projection before a recording Native
boundary, confirms dropped nested/cyclic extras and captured-payload isolation,
and runs the original fingerprint on acyclic metadata, metadata-only edits,
shared/unshared equal values and cyclic dict/list rejection. It does not execute
Native lowering, Simulator preparation or cached certificates. It also actually
exercises missing, unique and duplicate
basenames through exact-path admission; with pinned source it also runs the
original pure-Python `native_source` helper's zero/unique/ambiguous cases.
Duplicate basenames remain distinct through explicit paths, so that observation
does not certify recursive-lookup parity. The missing-executable probe observes
caller-side `FileNotFoundError`; no CPython import is exercised or qualified.

Corruption tests reject removed records, original/helper obligations, source
identity drift, coordinated method-context deletion, adjacent witness/owner
substitution, unimplemented graph/cache/loader promotions, dependency reordering,
architecture exclusions and unsupported IDs dropped from the denominator. Full
method-context digests prevent paired editable catalogues from hiding an
assertion/helper. Existing numerical/physical ownership evidence remains valid;
Native rebuilds and paper campaigns are not needed for this decision report.
