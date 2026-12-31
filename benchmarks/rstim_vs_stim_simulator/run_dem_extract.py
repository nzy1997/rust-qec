from __future__ import annotations

import argparse
import csv
from dataclasses import dataclass
from datetime import date
import hashlib
import json
import math
import os
import platform
import resource
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any


PACKAGE_DIR = Path(__file__).resolve().parent
REPO_ROOT = PACKAGE_DIR.parents[1]

TIMER_SCOPE = (
    "in_process_pre_parsed_dem_extraction_excluding_circuit_file_parse_and_serialization"
)
REQUIRED_PROVENANCE_FIELDS = (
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
REQUIRED_ARTIFACT_FILES = (
    "results.csv",
    "summary.json",
    "report.md",
    "provenance.json",
)
HASHED_ARTIFACT_FILES = (
    "results.csv",
    "summary.json",
    "report.md",
)
MAX_PROB_ABS_TOL = 1e-12
TOTAL_PROB_MASS_ABS_TOL = 1e-9


class BenchmarkError(RuntimeError):
    pass


@dataclass(frozen=True, slots=True)
class DemExtractCase:
    case_id: str
    circuit_family: str
    distance: int
    rounds: int
    decompose_errors: bool
    fixture_path: str


SMOKE_CASES: tuple[DemExtractCase, ...] = (
    DemExtractCase(
        case_id="surface-d5-r5-raw",
        circuit_family="surface_code_rotated_memory_z",
        distance=5,
        rounds=5,
        decompose_errors=False,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d5_r5.stim",
    ),
    DemExtractCase(
        case_id="surface-d5-r5-decomposed",
        circuit_family="surface_code_rotated_memory_z",
        distance=5,
        rounds=5,
        decompose_errors=True,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d5_r5.stim",
    ),
    DemExtractCase(
        case_id="surface-d11-r11-raw",
        circuit_family="surface_code_rotated_memory_z",
        distance=11,
        rounds=11,
        decompose_errors=False,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r11.stim",
    ),
    DemExtractCase(
        case_id="surface-d11-r11-decomposed",
        circuit_family="surface_code_rotated_memory_z",
        distance=11,
        rounds=11,
        decompose_errors=True,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r11.stim",
    ),
)

FULL_EXTRA_CASES: tuple[DemExtractCase, ...] = (
    DemExtractCase(
        case_id="surface-d17-r17-raw",
        circuit_family="surface_code_rotated_memory_z",
        distance=17,
        rounds=17,
        decompose_errors=False,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d17_r17.stim",
    ),
    DemExtractCase(
        case_id="surface-d17-r17-decomposed",
        circuit_family="surface_code_rotated_memory_z",
        distance=17,
        rounds=17,
        decompose_errors=True,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d17_r17.stim",
    ),
    DemExtractCase(
        case_id="surface-d25-r25-raw",
        circuit_family="surface_code_rotated_memory_z",
        distance=25,
        rounds=25,
        decompose_errors=False,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d25_r25.stim",
    ),
    DemExtractCase(
        case_id="surface-d25-r25-decomposed",
        circuit_family="surface_code_rotated_memory_z",
        distance=25,
        rounds=25,
        decompose_errors=True,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d25_r25.stim",
    ),
    DemExtractCase(
        case_id="bb144-r12-raw",
        circuit_family="bb144_memory_z",
        distance=12,
        rounds=12,
        decompose_errors=False,
        fixture_path="benchmarks/rstim_vs_stim_simulator/fixtures/bb144_memory_z_r12_p001.stim",
    ),
)

SKIPPED_FULL_CASES: tuple[dict[str, Any], ...] = (
    {
        "case_id": "bb144-r12-decomposed",
        "circuit_family": "bb144_memory_z",
        "distance": 12,
        "rounds": 12,
        "decompose_errors": True,
        "fixture_path": "benchmarks/rstim_vs_stim_simulator/fixtures/bb144_memory_z_r12_p001.stim",
        "reason": (
            "non-graphlike qLDPC circuit: Stim detector_error_model(decompose_errors=True) "
            "rejects weight-3+ hyperedges that cannot decompose into graphlike components"
        ),
    },
)


def cases_for_tier(tier: str) -> tuple[DemExtractCase, ...]:
    if tier == "smoke":
        return SMOKE_CASES
    if tier == "full":
        return SMOKE_CASES + FULL_EXTRA_CASES
    raise BenchmarkError(f"unsupported tier: {tier}")


def _sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _probe(command: list[str]) -> dict[str, Any]:
    try:
        completed = subprocess.run(
            command,
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            check=False,
            timeout=15,
        )
    except (OSError, subprocess.TimeoutExpired) as error:
        return {
            "status": "failed",
            "exit_code": None,
            "stdout": "",
            "stderr": str(error),
        }
    return {
        "status": "ok" if completed.returncode == 0 else "failed",
        "exit_code": completed.returncode,
        "stdout": completed.stdout.strip(),
        "stderr": completed.stderr.strip(),
    }


def _version_string(command: list[str]) -> str | None:
    result = _probe(command)
    if result["status"] == "ok" and result["stdout"]:
        return str(result["stdout"])
    return None


def _cpu_model() -> str:
    sysctl = _probe(["sysctl", "-n", "machdep.cpu.brand_string"])
    if sysctl["status"] == "ok" and sysctl["stdout"]:
        return str(sysctl["stdout"])
    return platform.processor() or platform.machine() or "unknown"


def _resolve_executable(raw: str) -> Path | None:
    resolved = shutil.which(raw)
    if resolved:
        return Path(resolved).resolve()
    candidate = Path(raw)
    if candidate.is_file():
        return candidate.resolve()
    repo_candidate = REPO_ROOT / raw
    if repo_candidate.is_file():
        return repo_candidate.resolve()
    return None


def _peak_rss_bytes() -> int:
    raw = int(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
    if raw < 0:
        return 0
    if sys.platform == "darwin":
        return raw
    return raw * 1024


def _median_int(values: list[int]) -> int:
    if not values:
        raise BenchmarkError("cannot compute median of empty sample list")
    ordered = sorted(values)
    mid = len(ordered) // 2
    if len(ordered) % 2 == 1:
        return ordered[mid]
    return (ordered[mid - 1] + ordered[mid]) // 2


def default_rstim_bench_path(profile: str) -> Path:
    return REPO_ROOT / "target" / profile / "examples" / "dem_extract_bench"


def build_rstim_bench(profile: str) -> Path:
    command = ["cargo", "build", "--locked"]
    if profile == "release":
        command.append("--release")
    command.extend(["-p", "rstim", "--example", "dem_extract_bench"])
    completed = subprocess.run(
        command,
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        detail = completed.stderr.strip() or completed.stdout.strip()
        raise BenchmarkError(f"failed to build rstim dem_extract_bench example: {detail}")
    binary = default_rstim_bench_path(profile)
    if not binary.is_file():
        raise BenchmarkError(f"expected built binary at {binary}")
    return binary


def _probe_stim_version() -> str:
    try:
        import stim
    except ImportError as error:
        raise BenchmarkError(f"stim is not importable: {error}") from error
    version = str(stim.__version__)
    if version != "1.15.0":
        raise BenchmarkError(f"DEM extraction benchmark requires stim==1.15.0, got {version!r}")
    return version


def _run_stim_worker_main(args: argparse.Namespace) -> int:
    import stim

    input_path = Path(args.input).resolve()
    decompose = args.decompose == "true"

    parse_start = time.perf_counter_ns()
    circuit = stim.Circuit.from_file(str(input_path))
    parse_elapsed_ns = time.perf_counter_ns() - parse_start

    for _ in range(args.warmup):
        _ = circuit.detector_error_model(decompose_errors=decompose)

    samples_ns: list[int] = []
    last_dem = None
    for _ in range(args.measure):
        start = time.perf_counter_ns()
        dem = circuit.detector_error_model(decompose_errors=decompose)
        elapsed_ns = time.perf_counter_ns() - start
        samples_ns.append(elapsed_ns)
        last_dem = dem

    rss_bytes = _peak_rss_bytes()
    assert last_dem is not None
    if args.dump_dem is not None:
        Path(args.dump_dem).write_text(str(last_dem) + "\n", encoding="utf-8")

    payload = {
        "engine": "stim",
        "version": f"stim {stim.__version__}",
        "decompose_errors": decompose,
        "warmup_rounds": args.warmup,
        "measure_rounds": args.measure,
        "parse_elapsed_ns": parse_elapsed_ns,
        "extract_elapsed_ns": samples_ns,
        "median_extract_ns": _median_int(samples_ns),
        "peak_rss_bytes": rss_bytes,
        "num_detectors": int(last_dem.num_detectors),
        "num_observables": int(last_dem.num_observables),
    }
    print(json.dumps(payload, sort_keys=True))
    return 0


def _run_worker_json(command: list[str], *, label: str) -> dict[str, Any]:
    env = dict(os.environ)
    python_path = env.get("PYTHONPATH")
    env["PYTHONPATH"] = str(REPO_ROOT) if not python_path else f"{REPO_ROOT}{os.pathsep}{python_path}"
    completed = subprocess.run(
        command,
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        check=False,
        env=env,
    )
    if completed.returncode != 0:
        detail = completed.stderr.strip() or completed.stdout.strip()
        raise BenchmarkError(f"{label} exited with {completed.returncode}: {detail}")
    try:
        payload = json.loads(completed.stdout.strip())
    except json.JSONDecodeError as error:
        raise BenchmarkError(f"{label} emitted invalid JSON: {error}") from error
    if not isinstance(payload, dict):
        raise BenchmarkError(f"{label} emitted non-object JSON")
    return payload


def _canonical_dem_mechanisms(dem_path: Path) -> tuple[int, int, dict[tuple[str, ...], float]]:
    import stim

    dem = stim.DetectorErrorModel.from_file(str(dem_path))
    mechanisms: dict[tuple[str, ...], float] = {}
    for inst in dem.flattened():
        if inst.type != "error":
            continue
        p = float(inst.args_copy()[0])
        key = tuple(sorted(str(t) for t in inst.targets_copy() if not t.is_separator()))
        prev = mechanisms.get(key, 0.0)
        mechanisms[key] = prev * (1.0 - p) + p * (1.0 - prev)
    return int(dem.num_detectors), int(dem.num_observables), mechanisms


def _compare_dems(rstim_dem_path: Path, stim_dem_path: Path) -> dict[str, Any]:
    r_dets, r_obs, r_mechs = _canonical_dem_mechanisms(rstim_dem_path)
    s_dets, s_obs, s_mechs = _canonical_dem_mechanisms(stim_dem_path)

    r_keys = set(r_mechs.keys())
    s_keys = set(s_mechs.keys())
    keys_equal = r_keys == s_keys
    if keys_equal:
        max_prob_abs_diff = max((abs(r_mechs[k] - s_mechs[k]) for k in s_keys), default=0.0)
    else:
        max_prob_abs_diff = float("inf")

    r_total_mass = sum(r_mechs.values())
    s_total_mass = sum(s_mechs.values())
    total_mass_diff = abs(r_total_mass - s_total_mass)

    equivalent = (
        r_dets == s_dets
        and r_obs == s_obs
        and keys_equal
        and max_prob_abs_diff <= MAX_PROB_ABS_TOL
        and total_mass_diff <= TOTAL_PROB_MASS_ABS_TOL
    )
    return {
        "rstim_num_detectors": r_dets,
        "stim_num_detectors": s_dets,
        "rstim_num_observables": r_obs,
        "stim_num_observables": s_obs,
        "rstim_num_error_mechanisms": len(r_mechs),
        "stim_num_error_mechanisms": len(s_mechs),
        "mechanism_keys_equal": keys_equal,
        "rstim_total_prob_mass": r_total_mass,
        "stim_total_prob_mass": s_total_mass,
        "max_prob_abs_diff": max_prob_abs_diff,
        "total_prob_mass_abs_diff": total_mass_diff,
        "dem_equivalent": equivalent,
    }


def _display_path(path: Path) -> str:
    resolved = path.resolve()
    repo_resolved = REPO_ROOT.resolve()
    try:
        return resolved.relative_to(repo_resolved).as_posix()
    except ValueError:
        return resolved.as_posix()


def _render_report(summary: dict[str, Any]) -> str:
    lines = [
        f"# DEM Extraction Speed Benchmark ({summary['tier']})",
        "",
        f"- **Timer scope**: `{summary['timer_scope']}`",
        f"- **Build profile**: `{summary['profile']}`",
        f"- **Warmup / measure rounds**: {summary['warmup_rounds']} / {summary['measure_rounds']}",
        f"- **All cases DEM-equivalent**: `{summary['all_dem_equivalent']}`",
        "",
        "| Case | Family | d | r | Decompose | Detectors | Mechanisms | rstim median (ms) | Stim median (ms) | Stim / rstim | rstim RSS (MiB) | Stim RSS (MiB) | Max |Δp| | Equiv |",
        "| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |",
    ]
    for row in summary["cases"]:
        lines.append(
            f"| {row['case_id']} | {row['circuit_family']} | {row['distance']} | {row['rounds']} | "
            f"{str(row['decompose_errors']).lower()} | {row['num_detectors']:,} | "
            f"{row['num_error_mechanisms']:,} | {row['rstim_median_extract_ms']:.3f} | "
            f"{row['stim_median_extract_ms']:.3f} | {row['rstim_vs_stim_speedup']:.2f}x | "
            f"{row['rstim_peak_rss_mb']:.1f} | {row['stim_peak_rss_mb']:.1f} | "
            f"{row['max_prob_abs_diff']:.2e} | {'PASS' if row['dem_equivalent'] else 'FAIL'} |"
        )
    if summary.get("skipped_cases"):
        lines.extend(["", "## Notes", ""])
        for skipped in summary["skipped_cases"]:
            lines.append(f"- `{skipped['case_id']}` skipped: {skipped['reason']}")
    lines.append("")
    return "\n".join(lines)


def _write_csv(path: Path, cases: list[dict[str, Any]]) -> None:
    fieldnames = [
        "case_id",
        "circuit_family",
        "distance",
        "rounds",
        "decompose_errors",
        "fixture_path",
        "fixture_sha256",
        "num_detectors",
        "num_observables",
        "num_error_mechanisms",
        "rstim_parse_ms",
        "stim_parse_ms",
        "rstim_median_extract_ms",
        "stim_median_extract_ms",
        "rstim_vs_stim_speedup",
        "rstim_peak_rss_mb",
        "stim_peak_rss_mb",
        "rstim_total_prob_mass",
        "stim_total_prob_mass",
        "max_prob_abs_diff",
        "total_prob_mass_abs_diff",
        "dem_equivalent",
    ]
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        for row in cases:
            writer.writerow(
                {
                    "case_id": row["case_id"],
                    "circuit_family": row["circuit_family"],
                    "distance": row["distance"],
                    "rounds": row["rounds"],
                    "decompose_errors": str(row["decompose_errors"]).lower(),
                    "fixture_path": row["fixture_path"],
                    "fixture_sha256": row["fixture_sha256"],
                    "num_detectors": row["num_detectors"],
                    "num_observables": row["num_observables"],
                    "num_error_mechanisms": row["num_error_mechanisms"],
                    "rstim_parse_ms": f"{row['rstim_parse_ms']:.6f}",
                    "stim_parse_ms": f"{row['stim_parse_ms']:.6f}",
                    "rstim_median_extract_ms": f"{row['rstim_median_extract_ms']:.6f}",
                    "stim_median_extract_ms": f"{row['stim_median_extract_ms']:.6f}",
                    "rstim_vs_stim_speedup": f"{row['rstim_vs_stim_speedup']:.6f}",
                    "rstim_peak_rss_mb": f"{row['rstim_peak_rss_mb']:.3f}",
                    "stim_peak_rss_mb": f"{row['stim_peak_rss_mb']:.3f}",
                    "rstim_total_prob_mass": f"{row['rstim_total_prob_mass']:.12f}",
                    "stim_total_prob_mass": f"{row['stim_total_prob_mass']:.12f}",
                    "max_prob_abs_diff": f"{row['max_prob_abs_diff']:.3e}",
                    "total_prob_mass_abs_diff": f"{row['total_prob_mass_abs_diff']:.3e}",
                    "dem_equivalent": str(row["dem_equivalent"]).lower(),
                }
            )


def _build_provenance(
    *,
    tier: str,
    profile: str,
    warmup_rounds: int,
    measure_rounds: int,
    cases: tuple[DemExtractCase, ...],
    stim_version: str,
    rstim_version: str,
    rustc_version: str,
    python_version: str,
    git_commit: str,
    cpu_model: str,
    os_name: str,
    out_dir: Path,
) -> dict[str, Any]:
    out_display = _display_path(out_dir)
    run_command = (
        f"python3 -m benchmarks.rstim_vs_stim_simulator.run_dem_extract "
        f"run --tier {tier} --profile {profile} --out {out_display}"
    )
    verify_command = (
        f"python3 -m benchmarks.rstim_vs_stim_simulator.run_dem_extract "
        f"verify --dir {out_display}"
    )
    local_hashes = {
        name: {"sha256": _sha256(out_dir / name)}
        for name in HASHED_ARTIFACT_FILES
    }
    site_hashes = {
        f"{out_display}/{name}": {"sha256": local_hashes[name]["sha256"]}
        for name in HASHED_ARTIFACT_FILES
    }

    base_provenance: dict[str, Any] = {
        "schema_version": 1,
        "artifact_date": {"status": "recorded", "value": date.today().isoformat()},
        "source_commit": {"status": "recorded", "value": git_commit},
        "commands": {"status": "recorded", "value": [run_command, verify_command]},
        "os": {"status": "recorded", "value": os_name},
        "cpu_model": {"status": "recorded", "value": cpu_model},
        "rust_version": {"status": "recorded", "value": rustc_version},
        "python_version": {"status": "recorded", "value": python_version},
        "dependency_versions": {
            "status": "recorded",
            "value": {
                "stim_version": stim_version,
                "rstim_version": rstim_version,
            },
        },
        "external_repository_commits": {"status": "recorded", "value": []},
        "seed_policy": {
            "status": "recorded",
            "value": "deterministic_exact_dem_analysis_no_rng_seed",
        },
        "build_profile": {
            "status": "recorded",
            "value": {
                "profile": profile,
                "rstim_helper": f"target/{profile}/examples/dem_extract_bench",
            },
        },
        "shots_or_error_budget": {
            "status": "recorded",
            "value": {
                "tier": tier,
                "case_count": len(cases),
                "warmup_rounds": warmup_rounds,
                "measure_rounds": measure_rounds,
                "max_prob_abs_tol": MAX_PROB_ABS_TOL,
                "total_prob_mass_abs_tol": TOTAL_PROB_MASS_ABS_TOL,
            },
        },
        "artifact_hashes": {"status": "recorded", "value": local_hashes},
    }

    site_provenance = {
        **base_provenance,
        "artifact_hashes": {"status": "recorded", "value": site_hashes},
    }
    site_evidence_item = {
        "id": f"dem-extract-{tier}-{profile}",
        "title": (
            "In-process rstim-vs-Stim DEM extraction benchmark "
            "(surface d=5..25 raw/decomposed, BB144 raw)"
        ),
        "status": "existing",
        "tier": tier,
        "artifacts": [
            {"path": f"{out_display}/results.csv", "kind": "csv", "checked": True},
            {"path": f"{out_display}/summary.json", "kind": "json", "checked": True},
            {"path": f"{out_display}/report.md", "kind": "markdown", "checked": True},
            {"path": f"{out_display}/provenance.json", "kind": "json", "checked": True},
        ],
        "commands": [
            "python3 -m benchmarks.rstim_vs_stim_simulator.run_dem_extract run --tier smoke --out /tmp/dem-extract-smoke",
            run_command,
            verify_command,
        ],
        "provenance": site_provenance,
    }

    return {
        **base_provenance,
        "site_evidence_item": site_evidence_item,
    }


def run_benchmark(args: argparse.Namespace) -> int:
    tier = str(args.tier)
    profile = str(args.profile)
    warmup_rounds = args.warmup_rounds if args.warmup_rounds is not None else (1 if tier == "smoke" else 2)
    measure_rounds = args.measure_rounds if args.measure_rounds is not None else (3 if tier == "smoke" else 7)
    if warmup_rounds < 0 or measure_rounds < 1:
        raise BenchmarkError("warmup_rounds must be >= 0 and measure_rounds must be >= 1")

    stim_version = _probe_stim_version()
    rstim_bin = Path(args.rstim_bin).resolve() if args.rstim_bin else build_rstim_bench(profile)
    if not rstim_bin.is_file():
        raise BenchmarkError(f"rstim benchmark binary not found: {rstim_bin}")

    cases = cases_for_tier(tier)
    case_rows: list[dict[str, Any]] = []

    with tempfile.TemporaryDirectory(prefix="dem-extract-") as temp_dir:
        temp_root = Path(temp_dir)
        for case in cases:
            fixture_abs = (REPO_ROOT / case.fixture_path).resolve()
            if not fixture_abs.is_file():
                raise BenchmarkError(f"missing fixture: {case.fixture_path}")
            fixture_sha256 = _sha256(fixture_abs)
            rstim_dem_path = temp_root / f"{case.case_id}.rstim.dem"
            stim_dem_path = temp_root / f"{case.case_id}.stim.dem"
            dec_flag = "true" if case.decompose_errors else "false"

            rstim_res = _run_worker_json(
                [
                    str(rstim_bin),
                    "--input",
                    str(fixture_abs),
                    "--decompose",
                    dec_flag,
                    "--warmup",
                    str(warmup_rounds),
                    "--measure",
                    str(measure_rounds),
                    "--dump-dem",
                    str(rstim_dem_path),
                ],
                label=f"rstim({case.case_id})",
            )
            stim_res = _run_worker_json(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                    "_stim-worker",
                    "--input",
                    str(fixture_abs),
                    "--decompose",
                    dec_flag,
                    "--warmup",
                    str(warmup_rounds),
                    "--measure",
                    str(measure_rounds),
                    "--dump-dem",
                    str(stim_dem_path),
                ],
                label=f"stim({case.case_id})",
            )

            equiv = _compare_dems(rstim_dem_path, stim_dem_path)
            if not equiv["dem_equivalent"]:
                raise BenchmarkError(
                    f"DEM structural equivalence failed for {case.case_id}: {equiv}"
                )

            rstim_median_ns = int(rstim_res["median_extract_ns"])
            stim_median_ns = int(stim_res["median_extract_ns"])
            if rstim_median_ns <= 0 or stim_median_ns <= 0:
                raise BenchmarkError(f"non-positive median extract timing for {case.case_id}")
            speedup = stim_median_ns / rstim_median_ns
            rstim_rss_bytes = int(rstim_res["peak_rss_bytes"])
            stim_rss_bytes = int(stim_res["peak_rss_bytes"])
            if rstim_rss_bytes <= 0 or stim_rss_bytes <= 0:
                raise BenchmarkError(f"non-positive peak RSS for {case.case_id}")

            case_rows.append(
                {
                    "case_id": case.case_id,
                    "circuit_family": case.circuit_family,
                    "distance": case.distance,
                    "rounds": case.rounds,
                    "decompose_errors": case.decompose_errors,
                    "fixture_path": case.fixture_path,
                    "fixture_sha256": fixture_sha256,
                    "num_detectors": equiv["stim_num_detectors"],
                    "num_observables": equiv["stim_num_observables"],
                    "num_error_mechanisms": equiv["stim_num_error_mechanisms"],
                    "rstim_num_detectors": equiv["rstim_num_detectors"],
                    "stim_num_detectors": equiv["stim_num_detectors"],
                    "rstim_num_observables": equiv["rstim_num_observables"],
                    "stim_num_observables": equiv["stim_num_observables"],
                    "rstim_num_error_mechanisms": equiv["rstim_num_error_mechanisms"],
                    "stim_num_error_mechanisms": equiv["stim_num_error_mechanisms"],
                    "mechanism_keys_equal": equiv["mechanism_keys_equal"],
                    "rstim_total_prob_mass": equiv["rstim_total_prob_mass"],
                    "stim_total_prob_mass": equiv["stim_total_prob_mass"],
                    "max_prob_abs_diff": equiv["max_prob_abs_diff"],
                    "total_prob_mass_abs_diff": equiv["total_prob_mass_abs_diff"],
                    "dem_equivalent": equiv["dem_equivalent"],
                    "rstim_parse_elapsed_ns": int(rstim_res["parse_elapsed_ns"]),
                    "stim_parse_elapsed_ns": int(stim_res["parse_elapsed_ns"]),
                    "rstim_parse_ms": int(rstim_res["parse_elapsed_ns"]) / 1_000_000.0,
                    "stim_parse_ms": int(stim_res["parse_elapsed_ns"]) / 1_000_000.0,
                    "rstim_extract_elapsed_ns": [int(x) for x in rstim_res["extract_elapsed_ns"]],
                    "stim_extract_elapsed_ns": [int(x) for x in stim_res["extract_elapsed_ns"]],
                    "rstim_median_extract_ns": rstim_median_ns,
                    "stim_median_extract_ns": stim_median_ns,
                    "rstim_median_extract_ms": rstim_median_ns / 1_000_000.0,
                    "stim_median_extract_ms": stim_median_ns / 1_000_000.0,
                    "rstim_vs_stim_speedup": round(speedup, 4),
                    "rstim_peak_rss_bytes": rstim_rss_bytes,
                    "stim_peak_rss_bytes": stim_rss_bytes,
                    "rstim_peak_rss_mb": round(rstim_rss_bytes / (1024.0 * 1024.0), 3),
                    "stim_peak_rss_mb": round(stim_rss_bytes / (1024.0 * 1024.0), 3),
                }
            )

    speedups = [float(r["rstim_vs_stim_speedup"]) for r in case_rows]
    geo_mean_speedup = math.exp(sum(math.log(s) for s in speedups) / len(speedups))
    summary: dict[str, Any] = {
        "schema_version": 1,
        "tier": tier,
        "profile": profile,
        "timer_scope": TIMER_SCOPE,
        "warmup_rounds": warmup_rounds,
        "measure_rounds": measure_rounds,
        "all_dem_equivalent": all(bool(r["dem_equivalent"]) for r in case_rows),
        "case_count": len(case_rows),
        "headline": {
            "min_rstim_vs_stim_speedup": round(min(speedups), 4),
            "max_rstim_vs_stim_speedup": round(max(speedups), 4),
            "geomean_rstim_vs_stim_speedup": round(geo_mean_speedup, 4),
            "median_rstim_vs_stim_speedup": round(statistics.median(speedups), 4),
        },
        "cases": case_rows,
        "skipped_cases": list(SKIPPED_FULL_CASES) if tier == "full" else [],
    }

    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    _write_csv(out_dir / "results.csv", case_rows)
    (out_dir / "summary.json").write_text(
        json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    (out_dir / "report.md").write_text(_render_report(summary), encoding="utf-8")

    python_executable = _resolve_executable("python3") or Path(sys.executable).resolve()
    python_version = (
        _version_string([str(python_executable), "--version"])
        or f"Python {platform.python_version()}"
    )
    rstim_version = _version_string([str(rstim_bin), "--version"]) or "rstim unknown"
    rustc_version = _version_string(["rustc", "--version"]) or "rustc unknown"
    git_commit = _version_string(["git", "rev-parse", "HEAD"]) or "unknown"
    cpu_model = _cpu_model()
    os_name = platform.platform()

    provenance = _build_provenance(
        tier=tier,
        profile=profile,
        warmup_rounds=warmup_rounds,
        measure_rounds=measure_rounds,
        cases=cases,
        stim_version=stim_version,
        rstim_version=rstim_version,
        rustc_version=rustc_version,
        python_version=python_version,
        git_commit=git_commit,
        cpu_model=cpu_model,
        os_name=os_name,
        out_dir=out_dir,
    )
    (out_dir / "provenance.json").write_text(
        json.dumps(provenance, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    print(
        f"PASS dem-extract run tier={tier} cases={len(case_rows)} "
        f"all_dem_equivalent={summary['all_dem_equivalent']} "
        f"geomean_speedup={summary['headline']['geomean_rstim_vs_stim_speedup']}x"
    )
    return 0


def _collect_not_recorded(obj: Any, prefix: str = "") -> list[str]:
    hits: list[str] = []
    if isinstance(obj, dict):
        if obj.get("status") == "not_recorded":
            hits.append(prefix or "<root>")
        for key, value in obj.items():
            child_prefix = f"{prefix}.{key}" if prefix else str(key)
            hits.extend(_collect_not_recorded(value, child_prefix))
    elif isinstance(obj, list):
        for idx, item in enumerate(obj):
            hits.extend(_collect_not_recorded(item, f"{prefix}[{idx}]"))
    return hits


def _validate_provenance_block(block: dict[str, Any], label: str) -> list[str]:
    errors: list[str] = []
    if block.get("schema_version") != 1:
        errors.append(f"{label}.schema_version must be 1")
    for field in REQUIRED_PROVENANCE_FIELDS:
        entry = block.get(field)
        if not isinstance(entry, dict):
            errors.append(f"{label}.{field} missing or not an object")
            continue
        if entry.get("status") != "recorded":
            errors.append(f"{label}.{field}.status must be 'recorded', got {entry.get('status')!r}")
        if "value" not in entry or entry["value"] is None:
            errors.append(f"{label}.{field}.value must be present and non-null")
    return errors


def verify_directory(target_dir: Path) -> list[str]:
    errors: list[str] = []
    if not target_dir.is_dir():
        return [f"directory does not exist: {target_dir}"]

    for filename in REQUIRED_ARTIFACT_FILES:
        if not (target_dir / filename).is_file():
            errors.append(f"missing required artifact file: {filename}")
    if errors:
        return errors

    try:
        provenance = json.loads((target_dir / "provenance.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"invalid provenance.json: {error}"]
    try:
        summary = json.loads((target_dir / "summary.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"invalid summary.json: {error}"]

    if not isinstance(provenance, dict):
        errors.append("provenance.json root must be an object")
    else:
        not_recorded = _collect_not_recorded(provenance)
        if not_recorded:
            errors.append(
                f"provenance.json contains not_recorded fields: {', '.join(not_recorded)}"
            )
        errors.extend(_validate_provenance_block(provenance, "provenance"))
        artifact_hashes = provenance.get("artifact_hashes", {}).get("value", {})
        if not isinstance(artifact_hashes, dict):
            errors.append("provenance.artifact_hashes.value must be an object")
        else:
            for filename in HASHED_ARTIFACT_FILES:
                entry = artifact_hashes.get(filename)
                if not isinstance(entry, dict) or not isinstance(entry.get("sha256"), str):
                    errors.append(f"provenance.artifact_hashes missing sha256 for {filename}")
                    continue
                actual = _sha256(target_dir / filename)
                if actual != entry["sha256"]:
                    errors.append(
                        f"artifact hash mismatch for {filename}: expected {entry['sha256']}, got {actual}"
                    )
        site_item = provenance.get("site_evidence_item")
        if not isinstance(site_item, dict):
            errors.append("provenance.site_evidence_item must be an object")
        else:
            for req_key in ("id", "title", "status", "tier", "artifacts", "commands", "provenance"):
                if req_key not in site_item:
                    errors.append(f"provenance.site_evidence_item missing key: {req_key}")
            if isinstance(site_item.get("provenance"), dict):
                errors.extend(
                    _validate_provenance_block(
                        site_item["provenance"], "provenance.site_evidence_item.provenance"
                    )
                )

    if not isinstance(summary, dict):
        errors.append("summary.json root must be an object")
        return errors

    tier = summary.get("tier")
    if tier not in ("smoke", "full"):
        errors.append(f"summary.tier must be 'smoke' or 'full', got {tier!r}")
        return errors
    if summary.get("all_dem_equivalent") is not True:
        errors.append("summary.all_dem_equivalent must be true")

    expected_cases = cases_for_tier(tier)
    expected_ids = [c.case_id for c in expected_cases]
    actual_cases = summary.get("cases")
    if not isinstance(actual_cases, list):
        errors.append("summary.cases must be a list")
        return errors
    actual_ids = [c.get("case_id") for c in actual_cases if isinstance(c, dict)]
    if actual_ids != expected_ids:
        errors.append(f"summary.cases case_ids mismatch: expected {expected_ids}, got {actual_ids}")

    stim_mod = None
    try:
        import stim as stim_mod  # type: ignore[no-redef]
    except ImportError:
        stim_mod = None

    circuit_counts_cache: dict[str, tuple[int, int]] = {}
    summary_by_id: dict[str, dict[str, Any]] = {}
    for row in actual_cases:
        if not isinstance(row, dict):
            errors.append("summary.cases contains non-object entry")
            continue
        cid = str(row.get("case_id", "<unknown>"))
        summary_by_id[cid] = row

        fixture_rel = row.get("fixture_path")
        fixture_sha = row.get("fixture_sha256")
        if not isinstance(fixture_rel, str) or not isinstance(fixture_sha, str):
            errors.append(f"{cid}: missing fixture_path or fixture_sha256")
        else:
            fixture_abs = (REPO_ROOT / fixture_rel).resolve()
            if not fixture_abs.is_file():
                errors.append(f"{cid}: fixture does not exist: {fixture_rel}")
            else:
                actual_sha = _sha256(fixture_abs)
                if actual_sha != fixture_sha:
                    errors.append(
                        f"{cid}: fixture_sha256 mismatch for {fixture_rel}: "
                        f"recorded {fixture_sha}, actual {actual_sha}"
                    )
                if stim_mod is not None:
                    if fixture_rel not in circuit_counts_cache:
                        c_obj = stim_mod.Circuit.from_file(str(fixture_abs))
                        circuit_counts_cache[fixture_rel] = (
                            int(c_obj.num_detectors),
                            int(c_obj.num_observables),
                        )
                    exp_dets, exp_obs = circuit_counts_cache[fixture_rel]
                    if row.get("num_detectors") != exp_dets:
                        errors.append(
                            f"{cid}: num_detectors {row.get('num_detectors')} != circuit num_detectors {exp_dets}"
                        )
                    if row.get("num_observables") != exp_obs:
                        errors.append(
                            f"{cid}: num_observables {row.get('num_observables')} != circuit num_observables {exp_obs}"
                        )

        if row.get("dem_equivalent") is not True:
            errors.append(f"{cid}: dem_equivalent is not true")
        if row.get("rstim_num_detectors") != row.get("stim_num_detectors"):
            errors.append(
                f"{cid}: rstim_num_detectors ({row.get('rstim_num_detectors')}) != "
                f"stim_num_detectors ({row.get('stim_num_detectors')})"
            )
        if row.get("num_detectors") != row.get("rstim_num_detectors"):
            errors.append(
                f"{cid}: num_detectors ({row.get('num_detectors')}) != "
                f"rstim_num_detectors ({row.get('rstim_num_detectors')})"
            )
        if row.get("rstim_num_observables") != row.get("stim_num_observables"):
            errors.append(
                f"{cid}: rstim_num_observables ({row.get('rstim_num_observables')}) != "
                f"stim_num_observables ({row.get('stim_num_observables')})"
            )
        if row.get("rstim_num_error_mechanisms") != row.get("stim_num_error_mechanisms"):
            errors.append(
                f"{cid}: rstim_num_error_mechanisms ({row.get('rstim_num_error_mechanisms')}) != "
                f"stim_num_error_mechanisms ({row.get('stim_num_error_mechanisms')})"
            )
        if row.get("mechanism_keys_equal") is not True:
            errors.append(f"{cid}: mechanism_keys_equal is not true")

        max_diff = row.get("max_prob_abs_diff")
        if not isinstance(max_diff, (int, float)) or max_diff > MAX_PROB_ABS_TOL:
            errors.append(f"{cid}: max_prob_abs_diff {max_diff!r} exceeds {MAX_PROB_ABS_TOL}")
        mass_diff = row.get("total_prob_mass_abs_diff")
        if not isinstance(mass_diff, (int, float)) or mass_diff > TOTAL_PROB_MASS_ABS_TOL:
            errors.append(
                f"{cid}: total_prob_mass_abs_diff {mass_diff!r} exceeds {TOTAL_PROB_MASS_ABS_TOL}"
            )

        for metric_key in (
            "rstim_median_extract_ns",
            "stim_median_extract_ns",
            "rstim_median_extract_ms",
            "stim_median_extract_ms",
            "rstim_peak_rss_bytes",
            "stim_peak_rss_bytes",
            "rstim_vs_stim_speedup",
        ):
            val = row.get(metric_key)
            if not isinstance(val, (int, float)) or isinstance(val, bool) or val <= 0:
                errors.append(f"{cid}: {metric_key} must be positive, got {val!r}")

    with (target_dir / "results.csv").open("r", encoding="utf-8", newline="") as handle:
        csv_rows = list(csv.DictReader(handle))
    if len(csv_rows) != len(actual_cases):
        errors.append(
            f"results.csv row count ({len(csv_rows)}) != summary.cases length ({len(actual_cases)})"
        )
    for csv_row in csv_rows:
        cid = csv_row.get("case_id", "")
        s_row = summary_by_id.get(cid)
        if s_row is None:
            errors.append(f"results.csv contains unknown case_id: {cid!r}")
            continue
        if csv_row.get("fixture_sha256") != s_row.get("fixture_sha256"):
            errors.append(f"results.csv {cid}: fixture_sha256 disagrees with summary.json")
        if csv_row.get("num_detectors") != str(s_row.get("num_detectors")):
            errors.append(f"results.csv {cid}: num_detectors disagrees with summary.json")
        if csv_row.get("dem_equivalent") != "true":
            errors.append(f"results.csv {cid}: dem_equivalent is not 'true'")

    report_text = (target_dir / "report.md").read_text(encoding="utf-8")
    if not report_text.strip():
        errors.append("report.md is empty")

    return errors


def _build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Run and verify the rstim-vs-Stim DEM extraction speed benchmark."
    )
    subparsers = parser.add_subparsers(dest="subcommand", required=True)

    run_parser = subparsers.add_parser("run", help="Run the DEM extraction benchmark.")
    run_parser.add_argument("--tier", choices=["smoke", "full"], required=True)
    run_parser.add_argument("--out", type=Path, required=True)
    run_parser.add_argument("--profile", choices=["release", "debug"], default="release")
    run_parser.add_argument("--warmup-rounds", type=int, default=None)
    run_parser.add_argument("--measure-rounds", type=int, default=None)
    run_parser.add_argument("--rstim-bin", type=Path, default=None)

    verify_parser = subparsers.add_parser("verify", help="Verify a DEM extraction result directory.")
    verify_parser.add_argument("--dir", type=Path, required=True, dest="target_dir")

    worker_parser = subparsers.add_parser("_stim-worker", help=argparse.SUPPRESS)
    worker_parser.add_argument("--input", required=True)
    worker_parser.add_argument("--decompose", choices=["true", "false"], required=True)
    worker_parser.add_argument("--warmup", type=int, required=True)
    worker_parser.add_argument("--measure", type=int, required=True)
    worker_parser.add_argument("--dump-dem", default=None)

    return parser


def main(argv: list[str] | None = None) -> int:
    raw_argv = list(sys.argv[1:] if argv is None else argv)
    if raw_argv and raw_argv[0] not in ("run", "verify", "_stim-worker", "-h", "--help"):
        if raw_argv[0].startswith("-"):
            raw_argv = ["run", *raw_argv]

    args = _build_parser().parse_args(raw_argv)
    try:
        if args.subcommand == "_stim-worker":
            return _run_stim_worker_main(args)
        if args.subcommand == "run":
            return run_benchmark(args)
        if args.subcommand == "verify":
            errors = verify_directory(args.target_dir)
            if errors:
                for err in errors:
                    print(f"FAIL: {err}", file=sys.stderr)
                return 1
            summary = json.loads((args.target_dir / "summary.json").read_text(encoding="utf-8"))
            print(
                f"PASS dem-extract verify dir={args.target_dir} tier={summary['tier']} "
                f"cases={summary['case_count']} not_recorded=0"
            )
            return 0
    except (BenchmarkError, OSError, ValueError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
