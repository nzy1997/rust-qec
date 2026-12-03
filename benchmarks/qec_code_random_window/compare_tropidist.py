"""Compare fixed-budget CSS search and exact solvers on matched code matrices."""

import argparse
import csv
import json
import os
import statistics
import subprocess
import sys
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
UPSTREAM_REV = "1b33fa5607d816eb11a340793e6b493adbdc0ffd"
SEEDS = (7, 11, 17)
TIME_LIMIT = 30
BB_TERMS = "a=3:0|0:1|0:2,b=0:3|1:0|2:0"
# Case name, qec-code construction, and the matching paper instance key, if any.
CASES = (
    ("steane", "steane", None),
    ("surface_d5", "surface_rotated:d=5", None),
    ("surface_d9", "surface_rotated:d=9", None),
    ("toric_d5", "toric:d=5", None),
    ("toric_d9", "toric:d=9", None),
    ("color_d5", "color_666:d=5", None),
    ("color_d9", "color_666:d=9", None),
    ("bb72", "bb72", "bb72"),
    ("bb90", "bb:lx=15,ly=3,a=9:0|0:1|0:2,b=0:0|2:0|7:0", "bb90"),
    ("bb108", f"bb:lx=9,ly=6,{BB_TERMS}", "bb108"),
    ("bb144", f"bb:lx=12,ly=6,{BB_TERMS}", "gross"),
    ("bb288", "bb:lx=12,ly=12,a=3:0|0:2|0:7,b=0:3|1:0|2:0", "bb288"),
)


def random_window_runs(out, binary):
    manifest = out / "cases.toml"
    blocks = ['manifest_version = 1\nsuite = "qec_code_random_window"']
    for case, code_id, _ in CASES:
        blocks.append(f'''[[cases]]
case_id = "{case}"
code_id = "{code_id}"
distance_side = "any"
iterations = 500
restarts = 1
seed = {SEEDS[0]}
baseline_key = "unmapped:{case}"
baseline_required = false''')
    manifest.write_text("\n\n".join(blocks) + "\n")
    raw = out / "random-window.jsonl"
    subprocess.run([
        sys.executable, "-m", "benchmarks.qec_code_random_window.run_local",
        "--cases", manifest, "--out", raw, "--qec-code-bin", binary,
        "--build-profile", "release", "--seeds", *map(str, SEEDS),
    ], cwd=ROOT, check=True)
    runs = [json.loads(line) for line in raw.read_text().splitlines()]
    return {case: [r for r in runs if r["case_id"] == case] for case, _, _ in CASES}


def read_checks(binary, code_id, case_dir, check):
    raw = subprocess.check_output([binary, "code", "css", "export", code_id, check])
    (case_dir / f"{check}.json").write_bytes(raw)
    matrix = json.loads(raw)
    return matrix["num_cols"], [sum(1 << col for col in row) for row in matrix["rows"]]


def check_pauli(witness, checks, logicals, n, weight):
    x, z = (witness[side] for side in ("x", "z"))
    assert len(x) == len(z) == n
    assert set(x + z) <= {0, 1}
    x, z = (sum(bit << i for i, bit in enumerate(bits)) for bits in (x, z))
    hx, hz = checks
    lx, lz = logicals
    assert (x | z).bit_count() == witness["weight"] == weight
    assert all((hx_row & z).bit_count() % 2 == 0 for hx_row in hx)
    assert all((hz_row & x).bit_count() % 2 == 0 for hz_row in hz)
    assert any((row & z).bit_count() % 2 for row in lx) or any(
        (row & x).bit_count() % 2 for row in lz
    )


def verify_tropidist_witnesses(results, qubit_maps, checks, logicals, n):
    # An X-basis memory detects Z errors, and vice versa.
    for basis, side in (("X", "z"), ("Z", "x")):
        for record, _ in results[basis]:
            columns = record["witness"]
            if columns is None:
                continue
            witness = {"x": [0] * n, "z": [0] * n, "weight": len(columns)}
            for col in columns:
                witness[side][qubit_maps[basis][col]] = 1
            check_pauli(witness, checks, logicals, n, record["upper_bound"])


def measure(command, cwd, log, env):
    start = time.perf_counter()
    proc = subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True,
                          timeout=TIME_LIMIT + 15)
    elapsed = time.perf_counter() - start
    log.write(json.dumps({
        "command": list(map(str, command)), "wall_seconds": elapsed,
        "returncode": proc.returncode, "stdout": proc.stdout, "stderr": proc.stderr,
    }) + "\n")
    log.flush()
    return proc, elapsed


def require_solver_success(proc, log_path):
    if proc.returncode:
        detail = proc.stderr.strip() or proc.stdout.strip() or "No solver output."
        raise SystemExit(
            f"Solver failed (exit {proc.returncode}): {detail}\n"
            f"See {log_path} for the full command and output."
        )


def measure_tropidist(bench, upstream, case_dir, log, env):
    results = {"X": [], "Z": []}
    for trial in range(4):  # First pass warms the native kernel cache and filesystem.
        for basis, runs in results.items():
            instance = case_dir / basis
            dest = instance / f"trial-{trial}.json"
            proc, elapsed = measure([
                sys.executable, "bench/adapters/ours_pipeline.py", "--instance", instance,
                "--variant", "full", "--threads", "1", "--time-limit", str(TIME_LIMIT),
                "--config", "dp=2", "--out", dest,
            ], upstream, log, env)
            require_solver_success(proc, log.name)
            record = json.loads(dest.read_text())
            if record["status"] not in ("exact", "bounds", "timeout"):
                raise RuntimeError(f"{dest}: unexpected tropidist status {record['status']}")
            if record["status"] == "exact":
                assert record["lower_bound"] == record["upper_bound"]
            witness = record["witness"]
            if witness is not None:
                problem = bench.load(str(instance))
                assert all(0 <= col < problem.ncols for col in witness)
                verified = bench.check_witness(problem, witness)
                assert verified["ok"] and verified["weight"] == record["upper_bound"]
            runs.append((record, elapsed))

    return results


def summarize_tropidist(results):
    summary = {}
    # Upstream names the measured logical basis, opposite to the error sector.
    for basis, distance in (("X", "dz"), ("Z", "dx")):
        warm = results[basis][1:]
        certified = {r["lower_bound"] for r, _ in warm if r["status"] == "exact"}
        assert len(certified) <= 1
        summary[f"tropidist_{distance}"] = certified.pop() if certified else None
        summary[f"tropidist_{distance}_certified_runs"] = sum(
            r["status"] == "exact" for r, _ in warm
        )
    summary["tropidist_wall_median_s"] = statistics.median(
        x[1] + z[1] for x, z in zip(results["X"][1:], results["Z"][1:], strict=True)
    )
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tropidist", type=Path, required=True, help="Pinned upstream checkout")
    parser.add_argument("--out", type=Path, required=True, help="New output directory")
    parser.add_argument("--qec-code-bin", type=Path, default=ROOT / "target/release/qec-code",
                        help="Release qec-code binary built with cli and distance-ilp-highs")
    args = parser.parse_args()
    if not __debug__:
        parser.error("run without Python optimization so benchmark validation stays enabled")
    upstream, out, binary = (p.resolve() for p in (args.tropidist, args.out, args.qec_code_bin))
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=upstream, text=True).strip()
    if rev != UPSTREAM_REV:
        parser.error(f"check out tropidist {UPSTREAM_REV} (found {rev})")
    out.mkdir(parents=True)
    sys.path[:0] = [str(upstream / subdir) for subdir in ("bench", "papers")]
    import bb6_depth7
    import common as bench
    import stabcode

    env = dict(os.environ, OMP_NUM_THREADS="1", OPENBLAS_NUM_THREADS="1",
               VECLIB_MAXIMUM_THREADS="1", MKL_NUM_THREADS="1")
    random_runs = random_window_runs(out, binary)
    with (out / "runs.jsonl").open("w") as log, (out / "comparison.csv").open("w") as csv_file:
        writer = None
        for case, code_id, paper in CASES:
            case_dir = out / case
            case_dir.mkdir()
            n, hx = read_checks(binary, code_id, case_dir, "hx")
            nz, hz = read_checks(binary, code_id, case_dir, "hz")
            assert n == nz
            _, k = stabcode.css_parameters(hx, hz, n)
            logicals = stabcode.css_logicals(hx, hz, n)
            perms = []
            if paper:
                assert (hx, hz, n) == tuple(bb6_depth7.matrices(paper))
                perms = bb6_depth7.translations(paper)
                if paper == "bb288":
                    perms = [perms[0], perms[11]]  # The paper uses generators (0,1) and (1,0).
            qubit_maps = {}
            for basis in ("X", "Z"):
                bench.export_code_instance(basis, hx, hz, n, basis, perms, {"k": k}, root=case_dir)
                problem = stabcode.css_distance_problem(hx, hz, n, basis)
                qubit_map = [columns[0][1] for columns in problem.col_meta]
                qubit_maps[basis] = qubit_map
                (case_dir / basis / "qubit-map.json").write_text(json.dumps(qubit_map) + "\n")
            tropidist_runs = measure_tropidist(bench, upstream, case_dir, log, env)
            verify_tropidist_witnesses(tropidist_runs, qubit_maps, (hx, hz), logicals, n)
            summary = {"case": case, "n": n, "k": k, "paper_instance": paper}
            summary.update(summarize_tropidist(tropidist_runs))
            dx, dz = summary["tropidist_dx"], summary["tropidist_dz"]
            exact = min(dx, dz) if dx is not None and dz is not None else None

            runs = random_runs[case]
            assert sorted(r["seed"] for r in runs) == list(SEEDS)
            for run in runs:
                assert run["status"] == "ok" and run["target_weight"] is None
                check_pauli(run["raw_cli_json"]["witness"], (hx, hz), logicals, n, run["upper_bound"])
            bounds = [run["upper_bound"] for run in runs]
            assert exact is None or min(bounds) >= exact
            summary.update(random_bounds=";".join(map(str, bounds)),
                           random_exact_hits=bounds.count(exact) if exact is not None else None,
                           random_wall_median_s=statistics.median(r["elapsed_s"] for r in runs))

            proc, elapsed = measure([
                binary, "code", "css-distance", "exact", "--hx", case_dir / "hx.json",
                "--hz", case_dir / "hz.json", "--backend", "highs", "--threads", "1",
                "--mip-gap", "0", "--time-limit-seconds", str(TIME_LIMIT), "--json",
            ], ROOT, log, env)
            if proc.returncode and "reached its time limit without a feasible incumbent" in proc.stderr:
                summary.update(highs_status="timeout_no_incumbent", highs_bound_type="", highs_weight=None)
            else:
                require_solver_success(proc, log.name)
                high = json.loads(proc.stdout)
                check_pauli(high["witness"], (hx, hz), logicals, n, high["distance"])
                if exact is not None:
                    assert high["distance"] >= exact
                    assert high["bound_type"] != "exact" or high["distance"] == exact
                summary.update(highs_status=high["status"], highs_bound_type=high["bound_type"],
                               highs_weight=high["distance"])
            summary["highs_wall_s"] = elapsed
            if writer is None:
                writer = csv.DictWriter(csv_file, fieldnames=summary)
                writer.writeheader()
            writer.writerow(summary)
            csv_file.flush()
            print(case, summary, flush=True)


if __name__ == "__main__":
    main()
