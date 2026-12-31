"""Canonical provenance benchmark track for CSS code distance.

Compares release ``qec-code`` random-window search and exact HiGHS ILP against
live ``stim.DetectorErrorModel.shortest_graphlike_error`` (where graphlike) and
pinned ``tropidist`` reference timings from ``qec-code/doc/distance_benchmark.md``
(commit ``1b33fa5607d816eb11a340793e6b493adbdc0ffd``).
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import importlib.metadata
import json
import os
import platform
import statistics
import subprocess
import sys
import tempfile
import time
import tomllib
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
PROVENANCE_SCHEMA_VERSION = 1
PROVENANCE_REQUIRED_FIELDS = (
    "schema_version",
    "artifact_date",
    "source_commit",
    "commands",
    "os",
    "cpu_model",
    "rust_version",
    "python_version",
    "dependency_versions",
    "external_repository_commits",
    "seed_policy",
    "build_profile",
    "shots_or_error_budget",
    "artifact_hashes",
)

TROPIDIST_REPO = "https://github.com/Fanerst/tropidist"
TROPIDIST_REV = "1b33fa5607d816eb11a340793e6b493adbdc0ffd"
TROPIDIST_BASELINE_SOURCE = "qec-code/doc/distance_benchmark.md"
TROPIDIST_BASELINE_NOTE = (
    "Pinned reference baseline recorded on Apple M4 (macOS 27.0.1, 2026-12-03) "
    "from Fanerst/tropidist commit 1b33fa5607d816eb11a340793e6b493adbdc0ffd; "
    "not re-executed live in this run."
)

DEFAULT_SEEDS = (7, 11, 17)
DEFAULT_ITERATIONS = 500
DEFAULT_RESTARTS = 1
DEFAULT_STIM_WARMUP = 1
DEFAULT_STIM_TRIALS = 3
BB_TERMS = "a=3:0|0:1|0:2,b=0:3|1:0|2:0"


@dataclass(frozen=True)
class DistanceCase:
    case_id: str
    label: str
    code_id: str
    expected_n: int
    expected_k: int
    exact_dx: int
    exact_dz: int
    tropidist_ref_wall_s: float
    paper_instance: str | None = None

    @property
    def exact_distance(self) -> int:
        return min(self.exact_dx, self.exact_dz)


ALL_CASES: tuple[DistanceCase, ...] = (
    DistanceCase("steane", "Steane", "steane", 7, 1, 3, 3, 0.186),
    DistanceCase("surface_d5", "Rotated surface d=5", "surface_rotated:d=5", 25, 1, 5, 5, 0.198),
    DistanceCase("surface_d9", "Rotated surface d=9", "surface_rotated:d=9", 81, 1, 9, 9, 0.183),
    DistanceCase("toric_d5", "Toric d=5", "toric:d=5", 50, 2, 5, 5, 0.183),
    DistanceCase("toric_d9", "Toric d=9", "toric:d=9", 162, 2, 9, 9, 0.207),
    DistanceCase("color_d5", "6.6.6 color d=5", "color_666:d=5", 19, 1, 5, 5, 0.181),
    DistanceCase("color_d9", "6.6.6 color d=9", "color_666:d=9", 61, 1, 9, 9, 0.189),
    DistanceCase("bb72", "BB72", "bb72", 72, 12, 6, 6, 0.198, "bb72"),
    DistanceCase(
        "bb90",
        "BB90",
        "bb:lx=15,ly=3,a=9:0|0:1|0:2,b=0:0|2:0|7:0",
        90,
        8,
        10,
        10,
        0.200,
        "bb90",
    ),
    DistanceCase("bb108", "BB108", f"bb:lx=9,ly=6,{BB_TERMS}", 108, 8, 10, 10, 0.213, "bb108"),
    DistanceCase(
        "bb144",
        "BB144 (gross)",
        f"bb:lx=12,ly=6,{BB_TERMS}",
        144,
        12,
        12,
        12,
        0.252,
        "gross",
    ),
    DistanceCase(
        "bb288",
        "BB288 (two-gross)",
        "bb:lx=12,ly=12,a=3:0|0:2|0:7,b=0:3|1:0|2:0",
        288,
        12,
        18,
        18,
        1.909,
        "bb288",
    ),
)

CASE_BY_ID: dict[str, DistanceCase] = {case.case_id: case for case in ALL_CASES}

TIERS: dict[str, dict[str, Any]] = {
    "smoke": {
        "case_ids": ("steane", "surface_d5", "toric_d5", "color_d5"),
        "seeds": DEFAULT_SEEDS,
        "iterations": DEFAULT_ITERATIONS,
        "restarts": DEFAULT_RESTARTS,
        "time_limit_s": 10,
    },
    "full": {
        "case_ids": tuple(case.case_id for case in ALL_CASES),
        "seeds": DEFAULT_SEEDS,
        "iterations": DEFAULT_ITERATIONS,
        "restarts": DEFAULT_RESTARTS,
        "time_limit_s": 30,
    },
}

CSV_FIELDS = (
    "case_id",
    "label",
    "code_id",
    "n",
    "k",
    "exact_dx",
    "exact_dz",
    "exact_distance",
    "random_seeds",
    "random_bounds",
    "random_best_bound",
    "random_exact_hits",
    "random_seed_count",
    "random_wall_median_s",
    "highs_status",
    "highs_bound_type",
    "highs_weight",
    "highs_wall_s",
    "stim_status",
    "stim_dx",
    "stim_dz",
    "stim_distance",
    "stim_wall_median_s",
    "stim_max_col_weight",
    "tropidist_ref_dx",
    "tropidist_ref_dz",
    "tropidist_ref_wall_s",
    "tropidist_ref_rev",
    "witnesses_verified",
)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _cmd_stdout(args: list[str], cwd: Path = REPO_ROOT) -> str:
    result = subprocess.run(
        args,
        cwd=cwd,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return ""
    return result.stdout.strip()


def _detect_os() -> str:
    if sys.platform == "darwin":
        name = _cmd_stdout(["sw_vers", "-productName"]) or "macOS"
        ver = _cmd_stdout(["sw_vers", "-productVersion"])
        build = _cmd_stdout(["sw_vers", "-buildVersion"])
        if ver and build:
            return f"{name} {ver} (build {build})"
        if ver:
            return f"{name} {ver}"
    return f"{platform.system()} {platform.release()} ({platform.machine()})"


def _detect_cpu_model() -> str:
    if sys.platform == "darwin":
        brand = _cmd_stdout(["sysctl", "-n", "machdep.cpu.brand_string"])
        if brand:
            return brand
    if sys.platform.startswith("linux"):
        cpuinfo = Path("/proc/cpuinfo")
        if cpuinfo.is_file():
            for line in cpuinfo.read_text(encoding="utf-8", errors="ignore").splitlines():
                if line.lower().startswith("model name") and ":" in line:
                    return line.split(":", 1)[1].strip()
    return platform.processor() or platform.machine() or "unknown"


def _package_version(name: str) -> str:
    try:
        return importlib.metadata.version(name)
    except importlib.metadata.PackageNotFoundError:
        return "not_installed"


def _crate_version(crate_dir: str) -> str:
    cargo_toml = REPO_ROOT / crate_dir / "Cargo.toml"
    if not cargo_toml.is_file():
        return "unknown"
    data = tomllib.loads(cargo_toml.read_text(encoding="utf-8"))
    version = data.get("package", {}).get("version")
    if isinstance(version, str):
        return version
    workspace_toml = tomllib.loads((REPO_ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    ws_version = workspace_toml.get("workspace", {}).get("package", {}).get("version")
    return str(ws_version) if ws_version else "unknown"


def _repo_relative(path: Path, repo_root: Path = REPO_ROOT) -> str:
    resolved = path.resolve()
    root_resolved = repo_root.resolve()
    try:
        return resolved.relative_to(root_resolved).as_posix()
    except ValueError:
        return path.name


# ---------------------------------------------------------------------------
# Pure-Python GF(2) CSS linear algebra and witness verification
# ---------------------------------------------------------------------------


def _gf2_rref(rows: list[int], n_cols: int) -> tuple[list[int], list[int]]:
    """Return (rref_rows, pivot_cols) over GF(2) using integer bitmasks."""
    basis = list(rows)
    pivots: list[int] = []
    r = 0
    for col in range(n_cols):
        bit = 1 << col
        pivot_row = None
        for i in range(r, len(basis)):
            if basis[i] & bit:
                pivot_row = i
                break
        if pivot_row is None:
            continue
        basis[r], basis[pivot_row] = basis[pivot_row], basis[r]
        for i in range(len(basis)):
            if i != r and (basis[i] & bit):
                basis[i] ^= basis[r]
        pivots.append(col)
        r += 1
        if r == len(basis):
            break
    return basis[:r], pivots


def _gf2_nullspace(rows: list[int], n_cols: int) -> list[int]:
    """Return a basis of {v in F_2^n : rows * v = 0}."""
    rref_rows, pivots = _gf2_rref(rows, n_cols)
    pivot_set = set(pivots)
    null_basis: list[int] = []
    for free_col in range(n_cols):
        if free_col in pivot_set:
            continue
        vec = 1 << free_col
        for row, pcol in zip(rref_rows, pivots):
            if (row >> free_col) & 1:
                vec |= 1 << pcol
        null_basis.append(vec)
    return null_basis


def _gf2_in_rowspace(vec: int, rref_rows: list[int], pivots: list[int]) -> bool:
    rem = vec
    for row, pcol in zip(rref_rows, pivots):
        if (rem >> pcol) & 1:
            rem ^= row
    return rem == 0


def _css_logicals(hx: list[int], hz: list[int], n: int) -> tuple[int, list[int], list[int]]:
    """Compute (k, lx, lz) for a CSS code with check matrices hx and hz."""
    for rx in hx:
        for rz in hz:
            if (rx & rz).bit_count() % 2 != 0:
                raise ValueError("CSS orthogonality violation: Hx * Hz^T != 0 (mod 2)")

    rref_hx, piv_hx = _gf2_rref(hx, n)
    rref_hz, piv_hz = _gf2_rref(hz, n)
    k = n - len(piv_hx) - len(piv_hz)
    if k <= 0:
        raise ValueError(f"Expected positive logical dimension k, got {k}")

    # X-type logicals: basis of ker(Hz) / rowspace(Hx)
    ker_hz = _gf2_nullspace(hz, n)
    span_x = list(rref_hx)
    piv_x = list(piv_hx)
    lx: list[int] = []
    for cand in ker_hz:
        if not _gf2_in_rowspace(cand, span_x, piv_x):
            lx.append(cand)
            span_x, piv_x = _gf2_rref(span_x + [cand], n)

    # Z-type logicals: basis of ker(Hx) / rowspace(Hz)
    ker_hx = _gf2_nullspace(hx, n)
    span_z = list(rref_hz)
    piv_z = list(piv_hz)
    lz: list[int] = []
    for cand in ker_hx:
        if not _gf2_in_rowspace(cand, span_z, piv_z):
            lz.append(cand)
            span_z, piv_z = _gf2_rref(span_z + [cand], n)

    if len(lx) != k or len(lz) != k:
        raise ValueError(f"Logical basis size mismatch: k={k}, |Lx|={len(lx)}, |Lz|={len(lz)}")
    return k, lx, lz


def verify_pauli_witness(
    witness: dict[str, Any],
    hx: list[int],
    hz: list[int],
    lx: list[int],
    lz: list[int],
    n: int,
    expected_weight: int,
) -> None:
    """Verify a Pauli witness has exact weight, zero syndrome, and nontrivial logical action."""
    x_bits = witness["x"]
    z_bits = witness["z"]
    if len(x_bits) != n or len(z_bits) != n:
        raise ValueError(f"Witness length mismatch: expected {n}, got ({len(x_bits)}, {len(z_bits)})")
    if not set(x_bits).issubset({0, 1}) or not set(z_bits).issubset({0, 1}):
        raise ValueError("Witness entries must be binary {0, 1}")

    x_mask = sum(bit << i for i, bit in enumerate(x_bits))
    z_mask = sum(bit << i for i, bit in enumerate(z_bits))
    weight = (x_mask | z_mask).bit_count()
    if weight != witness["weight"] or weight != expected_weight:
        raise ValueError(
            f"Witness weight mismatch: actual={weight}, witness['weight']={witness['weight']}, "
            f"expected={expected_weight}"
        )

    # Zero syndrome: Z part commutes with Hx, X part commutes with Hz.
    if any((row & z_mask).bit_count() % 2 != 0 for row in hx):
        raise ValueError("Witness violates Hx syndrome condition (nonzero X-check syndrome)")
    if any((row & x_mask).bit_count() % 2 != 0 for row in hz):
        raise ValueError("Witness violates Hz syndrome condition (nonzero Z-check syndrome)")

    # Nontrivial logical action: anticommutes with at least one dual logical operator.
    has_logical_x = any((row & x_mask).bit_count() % 2 != 0 for row in lz)
    has_logical_z = any((row & z_mask).bit_count() % 2 != 0 for row in lx)
    if not (has_logical_x or has_logical_z):
        raise ValueError("Witness has trivial logical action (stabilizer)")


# ---------------------------------------------------------------------------
# Solver runners (qec-code random-window, qec-code HiGHS ILP, live Stim DEM)
# ---------------------------------------------------------------------------


def _export_css_matrix(binary: Path, code_id: str, which: str, dest: Path) -> tuple[int, list[int]]:
    raw = subprocess.check_output(
        [str(binary), "code", "css", "export", code_id, which],
        cwd=REPO_ROOT,
    )
    dest.write_bytes(raw)
    matrix = json.loads(raw)
    n = int(matrix["num_cols"])
    rows = [sum(1 << col for col in row) for row in matrix["rows"]]
    return n, rows


def _run_random_window(
    binary: Path,
    case: DistanceCase,
    seeds: tuple[int, ...],
    iterations: int,
    restarts: int,
    hx: list[int],
    hz: list[int],
    lx: list[int],
    lz: list[int],
    n: int,
    env: dict[str, str],
) -> dict[str, Any]:
    bounds: list[int] = []
    wall_times: list[float] = []
    witnesses_verified = 0

    for seed in seeds:
        cmd = [
            str(binary),
            "code",
            "css-distance",
            "random-window-upper-bound",
            "--code-id",
            case.code_id,
            "--iterations",
            str(iterations),
            "--restarts",
            str(restarts),
            "--seed",
            str(seed),
            "--json",
        ]
        start = time.perf_counter()
        proc = subprocess.run(cmd, cwd=REPO_ROOT, env=env, capture_output=True, text=True, check=False)
        elapsed = time.perf_counter() - start
        if proc.returncode != 0:
            raise RuntimeError(
                f"qec-code random-window failed for {case.case_id} seed={seed}: "
                f"{proc.stderr.strip() or proc.stdout.strip()}"
            )
        parsed = json.loads(proc.stdout)
        if parsed.get("status") != "completed":
            raise RuntimeError(f"Unexpected random-window status for {case.case_id}: {parsed}")
        upper_bound = int(parsed["upper_bound"])
        verify_pauli_witness(parsed["witness"], hx, hz, lx, lz, n, upper_bound)
        if upper_bound < case.exact_distance:
            raise RuntimeError(
                f"Random-window bound {upper_bound} < exact distance {case.exact_distance} "
                f"for {case.case_id}"
            )
        witnesses_verified += 1
        bounds.append(upper_bound)
        wall_times.append(elapsed)

    return {
        "seeds": list(seeds),
        "bounds": bounds,
        "best_bound": min(bounds),
        "exact_hits": bounds.count(case.exact_distance),
        "seed_count": len(seeds),
        "wall_times_s": wall_times,
        "wall_median_s": statistics.median(wall_times),
        "witnesses_verified": witnesses_verified,
    }


def _run_highs_ilp(
    binary: Path,
    case: DistanceCase,
    hx_path: Path,
    hz_path: Path,
    time_limit_s: int,
    hx: list[int],
    hz: list[int],
    lx: list[int],
    lz: list[int],
    n: int,
    env: dict[str, str],
) -> dict[str, Any]:
    cmd = [
        str(binary),
        "code",
        "css-distance",
        "exact",
        "--hx",
        str(hx_path),
        "--hz",
        str(hz_path),
        "--backend",
        "highs",
        "--threads",
        "1",
        "--mip-gap",
        "0",
        "--time-limit-seconds",
        str(time_limit_s),
        "--json",
    ]
    start = time.perf_counter()
    proc = subprocess.run(
        cmd,
        cwd=REPO_ROOT,
        env=env,
        capture_output=True,
        text=True,
        timeout=time_limit_s + 30,
        check=False,
    )
    elapsed = time.perf_counter() - start
    if proc.returncode != 0 and "reached its time limit without a feasible incumbent" in proc.stderr:
        return {
            "status": "timeout_no_incumbent",
            "bound_type": "",
            "weight": None,
            "wall_s": elapsed,
            "witnesses_verified": 0,
        }
    if proc.returncode != 0:
        raise RuntimeError(
            f"qec-code HiGHS ILP failed for {case.case_id}: "
            f"{proc.stderr.strip() or proc.stdout.strip()}"
        )
    parsed = json.loads(proc.stdout)
    weight = int(parsed["distance"])
    verify_pauli_witness(parsed["witness"], hx, hz, lx, lz, n, weight)
    if weight < case.exact_distance:
        raise RuntimeError(
            f"HiGHS weight {weight} < exact distance {case.exact_distance} for {case.case_id}"
        )
    if parsed.get("bound_type") == "exact" and weight != case.exact_distance:
        raise RuntimeError(
            f"HiGHS exact weight {weight} != expected {case.exact_distance} for {case.case_id}"
        )
    return {
        "status": str(parsed["status"]),
        "bound_type": str(parsed["bound_type"]),
        "weight": weight,
        "wall_s": elapsed,
        "witnesses_verified": 1,
    }


def _max_column_weight(rows: list[int], n: int) -> int:
    return max((sum((row >> q) & 1 for row in rows) for q in range(n)), default=0)


def _build_sector_dem(
    checks: list[int],
    dual_logicals: list[int],
    n: int,
) -> tuple[Any, dict[tuple[tuple[int, ...], tuple[int, ...]], int]]:
    """Build a code-capacity Stim DEM for one CSS sector and map error signatures to qubits."""
    import stim

    lines: list[str] = []
    sig_to_qubit: dict[tuple[tuple[int, ...], tuple[int, ...]], int] = {}
    for q in range(n):
        dets = tuple(i for i, row in enumerate(checks) if (row >> q) & 1)
        obs = tuple(j for j, row in enumerate(dual_logicals) if (row >> q) & 1)
        tokens = [f"D{i}" for i in dets] + [f"L{j}" for j in obs]
        if tokens:
            lines.append("error(0.01) " + " ".join(tokens))
            sig_to_qubit.setdefault((dets, obs), q)
    return stim.DetectorErrorModel("\n".join(lines)), sig_to_qubit


def _stim_error_to_witness(
    err_dem: Any,
    sig_to_qubit: dict[tuple[tuple[int, ...], tuple[int, ...]], int],
    n: int,
    side: str,
) -> dict[str, Any]:
    bits = [0] * n
    for inst in err_dem:
        if inst.type != "error":
            continue
        dets = tuple(sorted(t.val for t in inst.targets_copy() if t.is_relative_detector_id()))
        obs = tuple(sorted(t.val for t in inst.targets_copy() if t.is_logical_observable_id()))
        sig = (dets, obs)
        if sig not in sig_to_qubit:
            raise RuntimeError(f"Could not map Stim error signature {sig} back to a code qubit")
        bits[sig_to_qubit[sig]] ^= 1
    zero = [0] * n
    return {
        "x": bits if side == "x" else zero,
        "z": bits if side == "z" else zero,
        "weight": sum(bits),
    }


def _run_stim_graphlike(
    case: DistanceCase,
    hx: list[int],
    hz: list[int],
    lx: list[int],
    lz: list[int],
    n: int,
) -> dict[str, Any]:
    max_col_hx = _max_column_weight(hx, n)
    max_col_hz = _max_column_weight(hz, n)
    max_col = max(max_col_hx, max_col_hz)

    try:
        import stim  # noqa: F401
    except ImportError:
        return {
            "status": "stim_not_installed",
            "dx": None,
            "dz": None,
            "distance": None,
            "wall_median_s": None,
            "max_col_weight": max_col,
            "witnesses_verified": 0,
        }

    if max_col > 2:
        return {
            "status": "not_applicable_non_graphlike",
            "dx": None,
            "dz": None,
            "distance": None,
            "wall_median_s": None,
            "max_col_weight": max_col,
            "witnesses_verified": 0,
        }

    # Z errors are detected by Hx and anticommute with Lx -> d_Z.
    # X errors are detected by Hz and anticommute with Lz -> d_X.
    dem_z, map_z = _build_sector_dem(hx, lx, n)
    dem_x, map_x = _build_sector_dem(hz, lz, n)

    timings: list[float] = []
    err_x = None
    err_z = None
    total_passes = DEFAULT_STIM_WARMUP + DEFAULT_STIM_TRIALS
    for idx in range(total_passes):
        start = time.perf_counter()
        err_x = dem_x.shortest_graphlike_error(ignore_ungraphlike_errors=False)
        err_z = dem_z.shortest_graphlike_error(ignore_ungraphlike_errors=False)
        elapsed = time.perf_counter() - start
        if idx >= DEFAULT_STIM_WARMUP:
            timings.append(elapsed)

    assert err_x is not None and err_z is not None
    dx = len(err_x)
    dz = len(err_z)
    wit_x = _stim_error_to_witness(err_x, map_x, n, "x")
    wit_z = _stim_error_to_witness(err_z, map_z, n, "z")
    verify_pauli_witness(wit_x, hx, hz, lx, lz, n, dx)
    verify_pauli_witness(wit_z, hx, hz, lx, lz, n, dz)

    if dx != case.exact_dx or dz != case.exact_dz:
        raise RuntimeError(
            f"Stim graphlike distance ({dx}, {dz}) != expected ({case.exact_dx}, {case.exact_dz}) "
            f"for {case.case_id}"
        )

    return {
        "status": "ok",
        "dx": dx,
        "dz": dz,
        "distance": min(dx, dz),
        "wall_median_s": statistics.median(timings),
        "max_col_weight": max_col,
        "witnesses_verified": 2,
    }


# ---------------------------------------------------------------------------
# Plot, Markdown summary, and Provenance v1 emission
# ---------------------------------------------------------------------------


def _render_plot(cases_summary: list[dict[str, Any]], png_path: Path, tier_name: str) -> bool:
    """Lazy-import matplotlib to render a clean comparison plot. Returns True if written."""
    try:
        import matplotlib

        matplotlib.use("Agg")
        import matplotlib.pyplot as plt
        import numpy as np
    except ImportError:
        return False

    labels = [c["label"] for c in cases_summary]
    y_pos = np.arange(len(labels))

    rw_times = [c["random_window"]["wall_median_s"] for c in cases_summary]
    highs_times = [c["highs"]["wall_s"] for c in cases_summary]
    highs_exact = [c["highs"]["bound_type"] == "exact" for c in cases_summary]
    tropi_times = [c["tropidist_reference"]["wall_median_s"] for c in cases_summary]
    stim_pts = [
        (i, c["stim_graphlike"]["wall_median_s"])
        for i, c in enumerate(cases_summary)
        if c["stim_graphlike"]["status"] == "ok" and c["stim_graphlike"]["wall_median_s"] is not None
    ]

    exact_d = [c["exact_distance"] for c in cases_summary]
    rw_best = [c["random_window"]["best_bound"] for c in cases_summary]
    highs_w = [c["highs"]["weight"] for c in cases_summary]

    fig_h = max(4.6, 0.48 * len(labels) + 1.8)
    fig, (ax1, ax2) = plt.subplots(
        1,
        2,
        figsize=(13.5, fig_h),
        gridspec_kw={"width_ratios": [1.45, 1.0]},
        sharey=True,
    )

    # Left panel: Wall-clock runtime (log scale)
    ax1.scatter(rw_times, y_pos - 0.18, color="#1f77b4", marker="o", s=55, zorder=4,
                label="qec-code random-window (live median)")
    ax1.scatter(
        [t for t, ex in zip(highs_times, highs_exact) if ex],
        [y + 0.0 for y, ex in zip(y_pos, highs_exact) if ex],
        color="#d62728",
        marker="s",
        s=52,
        zorder=4,
        label="qec-code HiGHS ILP (live, exact)",
    )
    if any(not ex for ex in highs_exact):
        ax1.scatter(
            [t for t, ex in zip(highs_times, highs_exact) if not ex],
            [y + 0.0 for y, ex in zip(y_pos, highs_exact) if not ex],
            facecolors="none",
            edgecolors="#d62728",
            marker="s",
            s=62,
            linewidths=1.6,
            zorder=4,
            label="qec-code HiGHS ILP (live, time limit)",
        )
    if stim_pts:
        ax1.scatter(
            [t for _, t in stim_pts],
            [i + 0.18 for i, _ in stim_pts],
            color="#2ca02c",
            marker="^",
            s=58,
            zorder=4,
            label="Stim shortest_graphlike_error (live, graphlike)",
        )
    ax1.scatter(
        tropi_times,
        y_pos + 0.30,
        color="#7f7f7f",
        marker="D",
        s=42,
        alpha=0.85,
        zorder=3,
        label="tropidist ref baseline (1b33fa56, pinned)",
    )

    ax1.set_xscale("log")
    ax1.set_xlabel("Wall-clock time (seconds, log scale)")
    ax1.set_title("Runtime Comparison")
    ax1.set_yticks(y_pos)
    ax1.set_yticklabels(labels)
    ax1.invert_yaxis()
    ax1.grid(True, axis="x", linestyle="--", alpha=0.35)
    ax1.legend(loc="lower left", fontsize=8.2, frameon=True, framealpha=0.92)

    # Right panel: Distance accuracy (exact vs random-window best vs HiGHS)
    bar_h = 0.26
    ax2.barh(y_pos - bar_h, exact_d, height=bar_h, color="#4c78a8", alpha=0.88,
             label="Exact distance (reference)")
    ax2.barh(y_pos, rw_best, height=bar_h, color="#54a24b", alpha=0.88,
             label="qec-code random-window best")
    highs_plot_w = [w if w is not None else 0 for w in highs_w]
    ax2.barh(y_pos + bar_h, highs_plot_w, height=bar_h, color="#e45756", alpha=0.82,
             label="qec-code HiGHS ILP")

    for i, c in enumerate(cases_summary):
        hits = c["random_window"]["exact_hits"]
        total = c["random_window"]["seed_count"]
        max_w = max(exact_d[i], rw_best[i], highs_plot_w[i])
        tag = f"d={exact_d[i]} | RW {hits}/{total}"
        if c["highs"]["bound_type"] != "exact":
            tag += f" | ILP <= {c['highs']['weight']}" if c["highs"]["weight"] is not None else " | ILP timeout"
        ax2.text(max_w + 0.35, y_pos[i], tag, va="center", fontsize=8.0, color="#222222")

    max_x = max(max(exact_d), max(rw_best), max(highs_plot_w))
    ax2.set_xlim(0, max_x * 1.62)
    ax2.set_xlabel("Code distance / upper bound weight")
    ax2.set_title("Distance Verification")
    ax2.grid(True, axis="x", linestyle="--", alpha=0.35)
    ax2.legend(loc="upper right", fontsize=8.2, frameon=True, framealpha=0.92)

    fig.suptitle(
        f"CSS Code-Distance Benchmark ({tier_name}): qec-code vs Stim & Pinned tropidist Baseline",
        fontsize=12,
        fontweight="bold",
    )
    fig.tight_layout(rect=(0, 0, 1, 0.95))
    fig.savefig(png_path, dpi=180)
    plt.close(fig)
    return True


def _render_summary_markdown(
    summary: dict[str, Any],
    provenance: dict[str, Any],
    tier_name: str,
) -> str:
    lines = [
        f"# CSS Code-Distance Benchmark ({tier_name})",
        "",
        "Live release `qec-code` (random-window upper-bound search and exact HiGHS ILP)",
        "compared against live `stim.DetectorErrorModel.shortest_graphlike_error` (on",
        "graphlike surface/toric codes) and the pinned `tropidist` reference baseline from",
        f"`{TROPIDIST_BASELINE_SOURCE}` (commit `{TROPIDIST_REV[:8]}`).",
        "",
        "## Environment",
        "",
        f"- **Date (UTC):** `{provenance['artifact_date']['value']}`",
        f"- **Source commit:** `{provenance['source_commit']['value']}`",
        f"- **OS:** `{provenance['os']['value']}`",
        f"- **CPU:** `{provenance['cpu_model']['value']}`",
        f"- **Rust:** `{provenance['rust_version']['value']}`",
        f"- **Python:** `{provenance['python_version']['value']}`",
        f"- **Build profile:** `{provenance['build_profile']['value']['profile']}`",
        "",
        "## Results",
        "",
        "| CSS code | `(n, k)` | Exact `d` | `qec-code` random-window (best, hits, median) | `qec-code` HiGHS ILP (result, wall) | Stim `shortest_graphlike_error` (live) | `tropidist` ref (`1b33fa56`, pinned) |",
        "| --- | ---: | ---: | --- | --- | --- | --- |",
    ]

    for c in summary["cases"]:
        rw = c["random_window"]
        hi = c["highs"]
        st = c["stim_graphlike"]
        tr = c["tropidist_reference"]

        rw_cell = f"<= {rw['best_bound']}, {rw['exact_hits']}/{rw['seed_count']}, {rw['wall_median_s']:.4f} s"
        if hi["bound_type"] == "exact":
            hi_cell = f"exact {hi['weight']}, {hi['wall_s']:.4f} s"
        elif hi["weight"] is not None:
            hi_cell = f"<= {hi['weight']} at limit ({hi['wall_s']:.2f} s)"
        else:
            hi_cell = f"{hi['status']} ({hi['wall_s']:.2f} s)"

        if st["status"] == "ok":
            st_cell = f"exact {st['distance']}, {st['wall_median_s'] * 1000.0:.3f} ms"
        elif st["status"] == "not_applicable_non_graphlike":
            st_cell = f"N/A (col deg {st['max_col_weight']})"
        else:
            st_cell = st["status"]

        tr_cell = f"{tr['dx']}/{tr['dz']}, {tr['wall_median_s']:.3f} s (pinned)"

        lines.append(
            f"| {c['label']} | {c['n']}, {c['k']} | {c['exact_distance']} | "
            f"{rw_cell} | {hi_cell} | {st_cell} | {tr_cell} |"
        )

    totals = summary["totals"]
    lines.extend(
        [
            "",
            "## Verification Summary",
            "",
            f"- Cases evaluated: `{summary['case_count']}`",
            f"- Random-window exact-distance seed hits: `{totals['random_exact_hits']}/{totals['random_total_runs']}`",
            f"- HiGHS ILP exact certifications within time limit: `{totals['highs_exact_count']}/{summary['case_count']}`",
            f"- Live Stim graphlike certifications: `{totals['stim_exact_count']}/{totals['stim_applicable_count']}` applicable graphlike cases",
            f"- Pauli witnesses verified (exact weight, zero syndrome, nontrivial logical action): `{totals['witnesses_verified']}` (`all_witnesses_verified={summary['all_witnesses_verified']}`)",
            "",
            "## Claims Limit",
            "",
            "Live timings apply only to the recorded `qec-code` release binary, `stim` wheel,",
            "and hardware/software environment captured in `provenance.json`. Pinned `tropidist`",
            f"timings are reproduced from `{TROPIDIST_BASELINE_SOURCE}` (`{TROPIDIST_REV[:8]}`)",
            "as a reference baseline and were not re-executed during this run.",
            "",
        ]
    )
    return "\n".join(lines)


def build_provenance_record(
    *,
    tier_name: str,
    case_ids: tuple[str, ...],
    seeds: tuple[int, ...],
    iterations: int,
    restarts: int,
    time_limit_s: int,
    qec_code_bin: Path,
    commands: list[str],
    artifact_paths: list[Path],
    repo_root: Path = REPO_ROOT,
) -> dict[str, Any]:
    artifact_hashes = {
        _repo_relative(path, repo_root): {"sha256": sha256_file(path)}
        for path in artifact_paths
    }
    provenance = {
        "schema_version": PROVENANCE_SCHEMA_VERSION,
        "artifact_date": {
            "status": "recorded",
            "value": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        },
        "source_commit": {
            "status": "recorded",
            "value": _cmd_stdout(["git", "rev-parse", "HEAD"], cwd=repo_root) or "unknown",
        },
        "commands": {
            "status": "recorded",
            "value": commands,
        },
        "os": {
            "status": "recorded",
            "value": _detect_os(),
        },
        "cpu_model": {
            "status": "recorded",
            "value": _detect_cpu_model(),
        },
        "rust_version": {
            "status": "recorded",
            "value": _cmd_stdout(["rustc", "--version"], cwd=repo_root) or "unknown",
        },
        "python_version": {
            "status": "recorded",
            "value": f"Python {platform.python_version()}",
        },
        "dependency_versions": {
            "status": "recorded",
            "value": {
                "qec-code": _crate_version("qec-code"),
                "qec-ilp-core": _crate_version("qec-ilp-core"),
                "stim": _package_version("stim"),
                "numpy": _package_version("numpy"),
                "matplotlib": _package_version("matplotlib"),
                "cargo": _cmd_stdout(["cargo", "--version"], cwd=repo_root) or "unknown",
            },
        },
        "external_repository_commits": {
            "status": "recorded",
            "value": [
                {
                    "repository": TROPIDIST_REPO,
                    "commit": TROPIDIST_REV,
                    "role": "pinned_reference_baseline",
                    "source_doc": TROPIDIST_BASELINE_SOURCE,
                    "note": TROPIDIST_BASELINE_NOTE,
                }
            ],
        },
        "seed_policy": {
            "status": "recorded",
            "value": {
                "random_window_seeds": list(seeds),
                "iterations": iterations,
                "restarts": restarts,
                "target_weight": None,
                "highs_threads": 1,
                "highs_mip_gap": 0,
                "stim_warmup_pairs": DEFAULT_STIM_WARMUP,
                "stim_timed_pairs": DEFAULT_STIM_TRIALS,
            },
        },
        "build_profile": {
            "status": "recorded",
            "value": {
                "profile": "release",
                "binary": _repo_relative(qec_code_bin, repo_root),
                "features": ["cli", "distance-ilp-highs"],
                "build_command": "cargo build --locked --release -p qec-code --features cli,distance-ilp-highs",
            },
        },
        "shots_or_error_budget": {
            "status": "recorded",
            "value": {
                "tier": tier_name,
                "cases": list(case_ids),
                "random_window_iterations": iterations,
                "random_window_restarts": restarts,
                "random_window_seeds": list(seeds),
                "highs_time_limit_seconds": time_limit_s,
            },
        },
        "artifact_hashes": {
            "status": "recorded",
            "value": artifact_hashes,
        },
    }

    artifacts_meta = []
    for path in artifact_paths:
        rel = _repo_relative(path, repo_root)
        kind = {
            ".csv": "csv",
            ".png": "image",
            ".json": "summary",
            ".md": "report",
        }.get(path.suffix.lower(), "artifact")
        artifacts_meta.append({"path": rel, "kind": kind, "checked": True})

    return {
        "schema_version": 1,
        "family_id": "qec-code-random-window",
        "site_evidence_item": {
            "id": f"qec-code-distance-{tier_name}",
            "title": f"CSS code-distance benchmark ({tier_name}): qec-code vs Stim & pinned tropidist",
            "status": "existing",
            "tier": tier_name,
            "artifacts": artifacts_meta,
            "commands": commands,
            "provenance": provenance,
            "provenance_requirements": [
                "OS",
                "CPU model",
                "Rust version",
                "Python version",
                "dependency versions",
                "external repository commits",
                "command line",
                "seeds",
                "build profile",
                "shots or error budgets",
                "date",
            ],
            "provenance_sources": [
                "qec-code/doc/distance_benchmark.md",
                "benchmarks/qec_code_random_window/README.md",
                _repo_relative(artifact_paths[0].parent / "provenance.json", repo_root),
            ],
            "claims_limit": (
                "Checked code-distance artifacts document live qec-code random-window and HiGHS ILP "
                "runs plus live Stim shortest_graphlike_error on graphlike CSS codes in the recorded "
                "environment; tropidist timings are a pinned reference baseline from commit 1b33fa56."
            ),
            "caveats": [
                "HiGHS ILP runs single-threaded with a fixed wall-clock limit; large BB codes may terminate at the limit with a feasible upper-bound witness.",
                "Stim shortest_graphlike_error applies only to graphlike CSS codes (column weight <= 2: rotated surface and toric codes).",
                "Pinned tropidist timings from qec-code/doc/distance_benchmark.md (1b33fa56) are reference baselines and were not re-executed live.",
            ],
        },
        "provenance": provenance,
    }


# ---------------------------------------------------------------------------
# Main benchmark runner and bundle verifier
# ---------------------------------------------------------------------------


def run_distance_track(
    *,
    tier_name: str,
    out_dir: Path,
    qec_code_bin: Path,
    seeds: tuple[int, ...] | None = None,
    iterations: int | None = None,
    restarts: int | None = None,
    time_limit_s: int | None = None,
    skip_plot: bool = False,
) -> Path:
    if tier_name not in TIERS:
        raise ValueError(f"Unknown tier {tier_name!r}; expected one of {sorted(TIERS)}")
    if not qec_code_bin.is_file():
        raise FileNotFoundError(
            f"qec-code release binary not found at {qec_code_bin}. "
            "Build it with: cargo build --locked --release -p qec-code --features cli,distance-ilp-highs"
        )

    tier_cfg = TIERS[tier_name]
    case_ids: tuple[str, ...] = tier_cfg["case_ids"]
    eff_seeds = seeds if seeds is not None else tier_cfg["seeds"]
    eff_iterations = iterations if iterations is not None else tier_cfg["iterations"]
    eff_restarts = restarts if restarts is not None else tier_cfg["restarts"]
    eff_time_limit = time_limit_s if time_limit_s is not None else tier_cfg["time_limit_s"]

    out_dir.mkdir(parents=True, exist_ok=True)
    env = dict(
        os.environ,
        OMP_NUM_THREADS="1",
        OPENBLAS_NUM_THREADS="1",
        VECLIB_MAXIMUM_THREADS="1",
        MKL_NUM_THREADS="1",
    )

    csv_rows: list[dict[str, Any]] = []
    cases_summary: list[dict[str, Any]] = []

    with tempfile.TemporaryDirectory(prefix="qec_code_distance_") as tmp_str:
        tmp_root = Path(tmp_str)
        for case_id in case_ids:
            case = CASE_BY_ID[case_id]
            print(f"[distance-{tier_name}] running {case.case_id} ({case.code_id})", flush=True)
            case_tmp = tmp_root / case.case_id
            case_tmp.mkdir()
            hx_path = case_tmp / "hx.json"
            hz_path = case_tmp / "hz.json"
            nx, hx = _export_css_matrix(qec_code_bin, case.code_id, "hx", hx_path)
            nz, hz = _export_css_matrix(qec_code_bin, case.code_id, "hz", hz_path)
            if nx != nz or nx != case.expected_n:
                raise RuntimeError(
                    f"Matrix column count mismatch for {case.case_id}: "
                    f"nx={nx}, nz={nz}, expected={case.expected_n}"
                )
            k, lx, lz = _css_logicals(hx, hz, nx)
            if k != case.expected_k:
                raise RuntimeError(
                    f"Logical qubit count mismatch for {case.case_id}: k={k}, expected={case.expected_k}"
                )

            rw = _run_random_window(
                qec_code_bin, case, eff_seeds, eff_iterations, eff_restarts, hx, hz, lx, lz, nx, env
            )
            hi = _run_highs_ilp(
                qec_code_bin, case, hx_path, hz_path, eff_time_limit, hx, hz, lx, lz, nx, env
            )
            st = _run_stim_graphlike(case, hx, hz, lx, lz, nx)

            witnesses_verified = (
                rw["witnesses_verified"] + hi["witnesses_verified"] + st["witnesses_verified"]
            )

            cases_summary.append(
                {
                    "case_id": case.case_id,
                    "label": case.label,
                    "code_id": case.code_id,
                    "paper_instance": case.paper_instance,
                    "n": nx,
                    "k": k,
                    "exact_dx": case.exact_dx,
                    "exact_dz": case.exact_dz,
                    "exact_distance": case.exact_distance,
                    "random_window": rw,
                    "highs": hi,
                    "stim_graphlike": st,
                    "tropidist_reference": {
                        "source": TROPIDIST_BASELINE_SOURCE,
                        "commit": TROPIDIST_REV,
                        "mode": "pinned_reference_baseline",
                        "dx": case.exact_dx,
                        "dz": case.exact_dz,
                        "distance": case.exact_distance,
                        "wall_median_s": case.tropidist_ref_wall_s,
                    },
                    "witnesses_verified": witnesses_verified,
                }
            )

            csv_rows.append(
                {
                    "case_id": case.case_id,
                    "label": case.label,
                    "code_id": case.code_id,
                    "n": nx,
                    "k": k,
                    "exact_dx": case.exact_dx,
                    "exact_dz": case.exact_dz,
                    "exact_distance": case.exact_distance,
                    "random_seeds": ";".join(map(str, rw["seeds"])),
                    "random_bounds": ";".join(map(str, rw["bounds"])),
                    "random_best_bound": rw["best_bound"],
                    "random_exact_hits": rw["exact_hits"],
                    "random_seed_count": rw["seed_count"],
                    "random_wall_median_s": f"{rw['wall_median_s']:.6f}",
                    "highs_status": hi["status"],
                    "highs_bound_type": hi["bound_type"],
                    "highs_weight": "" if hi["weight"] is None else hi["weight"],
                    "highs_wall_s": f"{hi['wall_s']:.6f}",
                    "stim_status": st["status"],
                    "stim_dx": "" if st["dx"] is None else st["dx"],
                    "stim_dz": "" if st["dz"] is None else st["dz"],
                    "stim_distance": "" if st["distance"] is None else st["distance"],
                    "stim_wall_median_s": (
                        "" if st["wall_median_s"] is None else f"{st['wall_median_s']:.6f}"
                    ),
                    "stim_max_col_weight": st["max_col_weight"],
                    "tropidist_ref_dx": case.exact_dx,
                    "tropidist_ref_dz": case.exact_dz,
                    "tropidist_ref_wall_s": f"{case.tropidist_ref_wall_s:.3f}",
                    "tropidist_ref_rev": TROPIDIST_REV[:8],
                    "witnesses_verified": witnesses_verified,
                }
            )

    csv_path = out_dir / "results.csv"
    with csv_path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=CSV_FIELDS)
        writer.writeheader()
        writer.writerows(csv_rows)

    totals = {
        "random_exact_hits": sum(c["random_window"]["exact_hits"] for c in cases_summary),
        "random_total_runs": sum(c["random_window"]["seed_count"] for c in cases_summary),
        "highs_exact_count": sum(1 for c in cases_summary if c["highs"]["bound_type"] == "exact"),
        "highs_feasible_count": sum(1 for c in cases_summary if c["highs"]["weight"] is not None),
        "stim_applicable_count": sum(
            1 for c in cases_summary if c["stim_graphlike"]["max_col_weight"] <= 2
        ),
        "stim_exact_count": sum(
            1 for c in cases_summary if c["stim_graphlike"]["status"] == "ok"
        ),
        "witnesses_verified": sum(c["witnesses_verified"] for c in cases_summary),
    }

    summary = {
        "schema_version": 1,
        "track": "qec-code-css-distance",
        "tier": tier_name,
        "case_count": len(cases_summary),
        "all_witnesses_verified": True,
        "tropidist_reference_baseline": {
            "repository": TROPIDIST_REPO,
            "commit": TROPIDIST_REV,
            "source_doc": TROPIDIST_BASELINE_SOURCE,
            "note": TROPIDIST_BASELINE_NOTE,
        },
        "totals": totals,
        "cases": cases_summary,
    }

    summary_json_path = out_dir / "summary.json"
    summary_json_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    artifact_paths: list[Path] = [csv_path, summary_json_path]
    png_path = out_dir / "code_distance_benchmark.png"
    if not skip_plot and _render_plot(cases_summary, png_path, tier_name):
        artifact_paths.append(png_path)

    commands = [
        "cargo build --locked --release -p qec-code --features cli,distance-ilp-highs",
        (
            f"python3 -m benchmarks.qec_code_random_window.distance_track run "
            f"--tier {tier_name} --out {_repo_relative(out_dir)}"
        ),
    ]

    prelim = build_provenance_record(
        tier_name=tier_name,
        case_ids=case_ids,
        seeds=eff_seeds,
        iterations=eff_iterations,
        restarts=eff_restarts,
        time_limit_s=eff_time_limit,
        qec_code_bin=qec_code_bin,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    summary_md_path = out_dir / "summary.md"
    summary_md_path.write_text(
        _render_summary_markdown(summary, prelim["provenance"], tier_name),
        encoding="utf-8",
    )
    artifact_paths.append(summary_md_path)

    final_record = build_provenance_record(
        tier_name=tier_name,
        case_ids=case_ids,
        seeds=eff_seeds,
        iterations=eff_iterations,
        restarts=eff_restarts,
        time_limit_s=eff_time_limit,
        qec_code_bin=qec_code_bin,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    provenance_path = out_dir / "provenance.json"
    provenance_path.write_text(json.dumps(final_record, indent=2) + "\n", encoding="utf-8")
    return provenance_path


def _check_provenance_object(prov: Any, prefix: str) -> list[str]:
    errors: list[str] = []
    if not isinstance(prov, dict):
        return [f"{prefix} must be a JSON object"]
    if prov.get("schema_version") != PROVENANCE_SCHEMA_VERSION:
        errors.append(f"{prefix}.schema_version must be {PROVENANCE_SCHEMA_VERSION}")
    for field in PROVENANCE_REQUIRED_FIELDS:
        if field == "schema_version":
            continue
        if field not in prov:
            errors.append(f"{prefix} missing required field {field}")
            continue
        entry = prov[field]
        if not isinstance(entry, dict):
            errors.append(f"{prefix}.{field} must be an object")
            continue
        if entry.get("status") != "recorded":
            errors.append(
                f"{prefix}.{field} must have status='recorded', got {entry.get('status')!r}"
            )
            continue
        if "value" not in entry or entry["value"] in (None, ""):
            errors.append(f"{prefix}.{field} recorded entry must have non-empty value")
    return errors


def verify_distance_bundle(bundle_dir: Path, *, repo_root: Path = REPO_ROOT) -> list[str]:
    """Verify provenance, artifact SHA-256 hashes, distances, and runtimes (stdlib only)."""
    errors: list[str] = []
    provenance_path = bundle_dir / "provenance.json"
    if not provenance_path.is_file():
        return [f"missing provenance file: {provenance_path}"]

    try:
        payload = json.loads(provenance_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [f"invalid provenance JSON: {exc.msg}"]

    provenance = payload.get("provenance")
    errors.extend(_check_provenance_object(provenance, "provenance"))

    site_item = payload.get("site_evidence_item")
    if not isinstance(site_item, dict):
        errors.append("provenance.json missing site_evidence_item object")
    else:
        errors.extend(_check_provenance_object(site_item.get("provenance"), "site_evidence_item.provenance"))

    artifact_hashes = (
        provenance.get("artifact_hashes", {}).get("value")
        if isinstance(provenance, dict) and isinstance(provenance.get("artifact_hashes"), dict)
        else None
    )
    if not isinstance(artifact_hashes, dict) or not artifact_hashes:
        errors.append("provenance.artifact_hashes must record at least one artifact")
    else:
        for rel_path, digest_entry in artifact_hashes.items():
            if not isinstance(digest_entry, dict) or "sha256" not in digest_entry:
                errors.append(f"artifact_hashes entry for {rel_path} missing sha256")
                continue
            candidate = bundle_dir / Path(rel_path).name
            if not candidate.is_file():
                candidate = repo_root / rel_path
            if not candidate.is_file():
                errors.append(f"missing artifact file: {rel_path}")
                continue
            actual = sha256_file(candidate)
            if actual != digest_entry["sha256"]:
                errors.append(
                    f"sha256 mismatch for {rel_path}: expected {digest_entry['sha256']}, got {actual}"
                )

    summary_path = bundle_dir / "summary.json"
    csv_path = bundle_dir / "results.csv"
    if not summary_path.is_file():
        errors.append(f"missing summary.json in {bundle_dir}")
        return errors
    if not csv_path.is_file():
        errors.append(f"missing results.csv in {bundle_dir}")
        return errors

    try:
        summary = json.loads(summary_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        errors.append(f"invalid summary.json: {exc.msg}")
        return errors

    if not summary.get("all_witnesses_verified"):
        errors.append("summary.json does not report all_witnesses_verified=true")

    cases = summary.get("cases")
    if not isinstance(cases, list) or not cases:
        errors.append("summary.json has no cases")
        return errors
    if summary.get("case_count") != len(cases):
        errors.append(
            f"summary.json case_count ({summary.get('case_count')}) != len(cases) ({len(cases)})"
        )

    with csv_path.open(encoding="utf-8") as handle:
        csv_rows = list(csv.DictReader(handle))
    if len(csv_rows) != len(cases):
        errors.append(f"results.csv row count ({len(csv_rows)}) != summary.json cases ({len(cases)})")

    csv_by_id = {row["case_id"]: row for row in csv_rows}

    for c in cases:
        cid = c.get("case_id")
        if cid not in CASE_BY_ID:
            errors.append(f"unknown case_id in summary.json: {cid!r}")
            continue
        spec = CASE_BY_ID[cid]

        if c.get("n") != spec.expected_n or c.get("k") != spec.expected_k:
            errors.append(
                f"{cid}: (n, k) mismatch: got ({c.get('n')}, {c.get('k')}), "
                f"expected ({spec.expected_n}, {spec.expected_k})"
            )
        if c.get("exact_distance") != spec.exact_distance:
            errors.append(
                f"{cid}: exact_distance mismatch: got {c.get('exact_distance')}, "
                f"expected {spec.exact_distance}"
            )

        rw = c.get("random_window", {})
        bounds = rw.get("bounds", [])
        if not bounds or any(b < spec.exact_distance for b in bounds):
            errors.append(f"{cid}: invalid random_window bounds {bounds} for exact d={spec.exact_distance}")
        if rw.get("best_bound") != min(bounds, default=None):
            errors.append(f"{cid}: random_window best_bound mismatch")
        if not isinstance(rw.get("wall_median_s"), (int, float)) or rw["wall_median_s"] <= 0:
            errors.append(f"{cid}: random_window wall_median_s must be positive")

        hi = c.get("highs", {})
        if not isinstance(hi.get("wall_s"), (int, float)) or hi["wall_s"] <= 0:
            errors.append(f"{cid}: highs wall_s must be positive")
        hi_w = hi.get("weight")
        if hi.get("bound_type") == "exact":
            if hi_w != spec.exact_distance:
                errors.append(
                    f"{cid}: highs exact weight {hi_w} != expected exact distance {spec.exact_distance}"
                )
        elif hi_w is not None and hi_w < spec.exact_distance:
            errors.append(f"{cid}: highs upper bound {hi_w} < exact distance {spec.exact_distance}")

        st = c.get("stim_graphlike", {})
        if st.get("status") == "ok":
            if st.get("distance") != spec.exact_distance:
                errors.append(
                    f"{cid}: stim distance {st.get('distance')} != expected {spec.exact_distance}"
                )
            if not isinstance(st.get("wall_median_s"), (int, float)) or st["wall_median_s"] <= 0:
                errors.append(f"{cid}: stim wall_median_s must be positive")

        if cid not in csv_by_id:
            errors.append(f"{cid}: missing from results.csv")
            continue
        row = csv_by_id[cid]
        if int(row["exact_distance"]) != spec.exact_distance:
            errors.append(
                f"{cid}: results.csv exact_distance={row['exact_distance']} != {spec.exact_distance}"
            )
        if int(row["random_best_bound"]) != rw.get("best_bound"):
            errors.append(
                f"{cid}: results.csv random_best_bound={row['random_best_bound']} != summary {rw.get('best_bound')}"
            )
        csv_hi_w = None if row["highs_weight"] == "" else int(row["highs_weight"])
        if csv_hi_w != hi_w:
            errors.append(f"{cid}: results.csv highs_weight={csv_hi_w} != summary {hi_w}")
        if float(row["random_wall_median_s"]) <= 0 or float(row["highs_wall_s"]) <= 0:
            errors.append(f"{cid}: results.csv wall times must be positive")

    return errors


def _default_qec_code_bin() -> Path:
    suffix = ".exe" if os.name == "nt" else ""
    return REPO_ROOT / "target" / "release" / f"qec-code{suffix}"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Run or verify the canonical CSS code-distance benchmark track."
    )
    sub = parser.add_subparsers(dest="command", required=True)

    run_p = sub.add_parser("run", help="Run the CSS code-distance benchmark and emit provenance.")
    run_p.add_argument("--tier", choices=sorted(TIERS), default="smoke")
    run_p.add_argument(
        "--out",
        type=Path,
        required=True,
        help="Output directory for results.csv, summary.json, summary.md, plot, and provenance.json.",
    )
    run_p.add_argument(
        "--qec-code-bin",
        type=Path,
        default=_default_qec_code_bin(),
        help="Path to release qec-code binary built with cli,distance-ilp-highs.",
    )
    run_p.add_argument("--seeds", nargs="+", type=int, default=None)
    run_p.add_argument("--iterations", type=int, default=None)
    run_p.add_argument("--restarts", type=int, default=None)
    run_p.add_argument("--time-limit", type=int, default=None)
    run_p.add_argument("--skip-plot", action="store_true")

    verify_p = sub.add_parser("verify", help="Verify a CSS code-distance provenance bundle.")
    verify_p.add_argument("--dir", type=Path, required=True)

    args = parser.parse_args(argv)
    if args.command == "run":
        provenance_path = run_distance_track(
            tier_name=args.tier,
            out_dir=args.out,
            qec_code_bin=args.qec_code_bin,
            seeds=tuple(args.seeds) if args.seeds is not None else None,
            iterations=args.iterations,
            restarts=args.restarts,
            time_limit_s=args.time_limit,
            skip_plot=args.skip_plot,
        )
        errors = verify_distance_bundle(args.out)
        if errors:
            for err in errors:
                print(f"error: {err}", file=sys.stderr)
            return 1
        print(f"PASS: wrote and verified {provenance_path}")
        return 0

    errors = verify_distance_bundle(args.dir)
    if errors:
        for err in errors:
            print(f"error: {err}", file=sys.stderr)
        return 1
    print(f"PASS: verified CSS code-distance bundle in {args.dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
