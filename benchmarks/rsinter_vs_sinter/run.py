"""End-to-end multi-core rsinter vs. Python Sinter threshold-sweep benchmark."""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
import math
import os
import platform
import re
import shutil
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
BENCH_DIR = Path(__file__).resolve().parent
FIXTURES_DIR = BENCH_DIR / "fixtures"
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

FISHER_ALPHA = 0.01
FIXTURE_NAME_RE = re.compile(r"^surface_d(\d+)_r(\d+)_p([0-9.]+)\.stim$")


@dataclass(frozen=True)
class TierSpec:
    name: str
    distances: tuple[int, ...]
    p_values: tuple[float, ...]
    worker_counts: tuple[int, ...]
    shots_per_task: int
    start_batch_size: int
    max_batch_size: int


TIERS: dict[str, TierSpec] = {
    "smoke": TierSpec(
        name="smoke",
        distances=(5, 9),
        p_values=(0.003, 0.005),
        worker_counts=(1, 4),
        shots_per_task=2_000,
        start_batch_size=512,
        max_batch_size=2_048,
    ),
    "full": TierSpec(
        name="full",
        distances=(5, 9),
        p_values=(0.002, 0.003, 0.005, 0.007),
        worker_counts=(1, 4, 8),
        shots_per_task=100_000,
        start_batch_size=1_024,
        max_batch_size=8_192,
    ),
}


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def wilson_interval(errors: int, shots: int, z: float = 1.959963984540054) -> list[float]:
    if shots <= 0:
        return [0.0, 1.0]
    p = errors / shots
    z2 = z * z
    denom = 1.0 + z2 / shots
    center = (p + z2 / (2.0 * shots)) / denom
    margin = (z / denom) * math.sqrt((p * (1.0 - p) + z2 / (4.0 * shots)) / shots)
    return [max(0.0, center - margin), min(1.0, center + margin)]


def fisher_exact_two_sided(a: int, b: int, c: int, d: int) -> float:
    """Pure-Python exact two-sided Fisher test for a 2x2 contingency table."""
    if min(a, b, c, d) < 0:
        raise ValueError(f"negative cell in 2x2 table: {(a, b, c, d)}")
    r1 = a + b
    r2 = c + d
    c1 = a + c
    c2 = b + d
    n = r1 + r2
    if n == 0 or r1 == 0 or r2 == 0 or c1 == 0 or c2 == 0:
        return 1.0

    log_const = (
        math.lgamma(r1 + 1)
        + math.lgamma(r2 + 1)
        + math.lgamma(c1 + 1)
        + math.lgamma(c2 + 1)
        - math.lgamma(n + 1)
    )

    def log_prob(x: int) -> float:
        return (
            log_const
            - math.lgamma(x + 1)
            - math.lgamma(r1 - x + 1)
            - math.lgamma(c1 - x + 1)
            - math.lgamma(r2 - c1 + x + 1)
        )

    lo = max(0, c1 - r2)
    hi = min(r1, c1)
    p_obs = math.exp(log_prob(a))
    cutoff = p_obs * (1.0 + 1e-7)

    p_sum = 0.0
    for x in range(lo, hi + 1):
        px = math.exp(log_prob(x))
        if px <= cutoff:
            p_sum += px
    return min(1.0, p_sum)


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


def _crate_version(crate_dir: str) -> str:
    cargo_toml = REPO_ROOT / crate_dir / "Cargo.toml"
    if not cargo_toml.is_file():
        return "unknown"
    data = tomllib.loads(cargo_toml.read_text(encoding="utf-8"))
    package = data.get("package", {})
    version = package.get("version")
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


def _python_has_sinter_stack(python_exe: str) -> bool:
    res = subprocess.run(
        [python_exe, "-c", "import stim, sinter, pymatching"],
        capture_output=True,
        text=True,
        check=False,
    )
    return res.returncode == 0


def resolve_sinter_python(explicit: str | None = None) -> str:
    candidates: list[str] = []
    if explicit:
        candidates.append(explicit)
    env_override = os.environ.get("SINTER_PYTHON")
    if env_override:
        candidates.append(env_override)
    candidates.append(sys.executable)
    venv_default = "/tmp/bench-venv/bin/python3"
    if Path(venv_default).is_file():
        candidates.append(venv_default)

    for candidate in candidates:
        if _python_has_sinter_stack(candidate):
            return candidate
    raise RuntimeError(
        "Could not find a Python interpreter with stim, sinter, and pymatching installed. "
        "Pass --sinter-python <PATH> or install stim, sinter, and pymatching."
    )


def _probe_python_versions(python_exe: str) -> dict[str, str]:
    code = (
        "import importlib.metadata, json, platform\n"
        "pkgs = ['stim', 'sinter', 'pymatching', 'numpy', 'matplotlib']\n"
        "out = {'python': f'Python {platform.python_version()}'}\n"
        "for p in pkgs:\n"
        "    try:\n"
        "        out[p] = importlib.metadata.version(p)\n"
        "    except importlib.metadata.PackageNotFoundError:\n"
        "        out[p] = 'not_installed'\n"
        "print(json.dumps(out))\n"
    )
    raw = _cmd_stdout([python_exe, "-c", code])
    return json.loads(raw) if raw else {}


def ensure_rsinter_binary(explicit: Path | None = None) -> Path:
    if explicit is not None:
        if not explicit.is_file():
            raise FileNotFoundError(f"rsinter binary not found: {explicit}")
        return explicit
    default_bin = REPO_ROOT / "target/release/rsinter"
    if not default_bin.is_file():
        subprocess.run(
            [
                "cargo",
                "build",
                "--release",
                "-p",
                "rsinter",
                "--features",
                "rmatching-runner",
                "--bin",
                "rsinter",
            ],
            cwd=REPO_ROOT,
            check=True,
        )
    return default_bin


def fixture_paths_for_tier(tier: TierSpec) -> list[Path]:
    paths: list[Path] = []
    for d in tier.distances:
        for p in tier.p_values:
            path = FIXTURES_DIR / f"surface_d{d}_r{d}_p{p:.3f}.stim"
            if not path.is_file():
                raise FileNotFoundError(f"Missing pinned fixture: {path}")
            paths.append(path)
    return paths


def parse_fixture_meta(filename: str) -> tuple[int, int, float]:
    match = FIXTURE_NAME_RE.match(filename)
    if not match:
        raise ValueError(f"Unexpected fixture filename: {filename}")
    return int(match.group(1)), int(match.group(2)), float(match.group(3))


def _run_timed_subprocess(cmd: list[str], cwd: Path = REPO_ROOT) -> tuple[float, float]:
    """Run a command under OS peak-RSS timing and return (wall_seconds, peak_rss_mb)."""
    use_darwin_time = sys.platform == "darwin" and Path("/usr/bin/time").is_file()
    use_linux_time = sys.platform.startswith("linux") and Path("/usr/bin/time").is_file()

    if use_darwin_time:
        wrapped = ["/usr/bin/time", "-l", *cmd]
    elif use_linux_time:
        wrapped = ["/usr/bin/time", "-v", *cmd]
    else:
        wrapped = cmd

    t0 = time.perf_counter()
    proc = subprocess.run(
        wrapped,
        cwd=cwd,
        capture_output=True,
        text=True,
        check=False,
    )
    wall_seconds = time.perf_counter() - t0
    if proc.returncode != 0:
        raise RuntimeError(
            f"Command failed (rc={proc.returncode}): {' '.join(cmd)}\n"
            f"stdout:\n{proc.stdout}\nstderr:\n{proc.stderr}"
        )

    peak_rss_mb = 0.0
    if use_darwin_time:
        match = re.search(r"(\d+)\s+maximum resident set size", proc.stderr)
        if match:
            peak_rss_mb = int(match.group(1)) / (1024.0 * 1024.0)
    elif use_linux_time:
        match = re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", proc.stderr)
        if match:
            peak_rss_mb = int(match.group(1)) / 1024.0

    if peak_rss_mb <= 0.0:
        import resource

        usage = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        peak_rss_mb = (
            usage / (1024.0 * 1024.0) if sys.platform == "darwin" else usage / 1024.0
        )

    return wall_seconds, peak_rss_mb


def _parse_sinter_style_csv(csv_path: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    with csv_path.open(encoding="utf-8") as handle:
        reader = csv.DictReader(handle)
        for raw in reader:
            cleaned = {k.strip(): v.strip() for k, v in raw.items() if k is not None}
            meta = json.loads(cleaned["json_metadata"])
            rows.append(
                {
                    "circuit": meta["circuit"],
                    "shots": int(cleaned["shots"]),
                    "errors": int(cleaned["errors"]),
                    "discards": int(cleaned["discards"]),
                    "task_seconds": float(cleaned["seconds"]),
                    "decoder": cleaned["decoder"],
                }
            )
    return rows


def _run_rsinter_sweep(
    *,
    rsinter_bin: Path,
    fixtures: list[Path],
    workers: int,
    tier: TierSpec,
    tmp_dir: Path,
) -> tuple[float, float, list[dict[str, Any]]]:
    out_csv = tmp_dir / f"rsinter_w{workers}.csv"
    cmd = [
        str(rsinter_bin),
        "collect",
        "--circuits",
        *[str(p) for p in fixtures],
        "--decoder",
        "rmatching",
        "--num-workers",
        str(workers),
        "--max-shots",
        str(tier.shots_per_task),
        "--start-batch-size",
        str(tier.start_batch_size),
        "--max-batch-size",
        str(tier.max_batch_size),
        "--save-resume-filepath",
        str(out_csv),
    ]
    wall_s, rss_mb = _run_timed_subprocess(cmd)
    return wall_s, rss_mb, _parse_sinter_style_csv(out_csv)


def _run_sinter_sweep(
    *,
    sinter_python: str,
    fixtures: list[Path],
    workers: int,
    tier: TierSpec,
    tmp_dir: Path,
) -> tuple[float, float, list[dict[str, Any]]]:
    out_csv = tmp_dir / f"sinter_w{workers}.csv"
    script = (
        "import json, pathlib, sys, sinter\n"
        "cfg = json.loads(sys.argv[1])\n"
        "tasks = [\n"
        "    sinter.Task(\n"
        "        circuit_path=pathlib.Path(p),\n"
        "        json_metadata={'circuit': pathlib.Path(p).name},\n"
        "    )\n"
        "    for p in cfg['circuits']\n"
        "]\n"
        "sinter.collect(\n"
        "    num_workers=cfg['workers'],\n"
        "    tasks=tasks,\n"
        "    decoders=['pymatching'],\n"
        "    max_shots=cfg['shots_per_task'],\n"
        "    start_batch_size=cfg['start_batch_size'],\n"
        "    max_batch_size=cfg['max_batch_size'],\n"
        "    save_resume_filepath=cfg['out_csv'],\n"
        ")\n"
    )
    payload = json.dumps(
        {
            "circuits": [str(p) for p in fixtures],
            "workers": workers,
            "shots_per_task": tier.shots_per_task,
            "start_batch_size": tier.start_batch_size,
            "max_batch_size": tier.max_batch_size,
            "out_csv": str(out_csv),
        }
    )
    cmd = [sinter_python, "-c", script, payload]
    wall_s, rss_mb = _run_timed_subprocess(cmd)
    return wall_s, rss_mb, _parse_sinter_style_csv(out_csv)


def _build_summary(
    *,
    tier: TierSpec,
    fixtures: list[Path],
    rows: list[dict[str, Any]],
) -> dict[str, Any]:
    by_tool_workers: dict[tuple[str, int], dict[str, Any]] = {}
    for row in rows:
        key = (row["tool"], int(row["workers"]))
        if key not in by_tool_workers:
            by_tool_workers[key] = {
                "wall_seconds": float(row["sweep_wall_seconds"]),
                "shots_per_second": float(row["sweep_shots_per_second"]),
                "peak_rss_mb": float(row["peak_rss_mb"]),
                "total_shots": 0,
                "total_errors": 0,
            }
        by_tool_workers[key]["total_shots"] += int(row["shots"])
        by_tool_workers[key]["total_errors"] += int(row["errors"])

    rs_1w_wall = by_tool_workers[("rsinter", tier.worker_counts[0])]["wall_seconds"]
    si_1w_wall = by_tool_workers[("sinter", tier.worker_counts[0])]["wall_seconds"]

    scaling: list[dict[str, Any]] = []
    for w in tier.worker_counts:
        rs = by_tool_workers[("rsinter", w)]
        si = by_tool_workers[("sinter", w)]
        scaling.append(
            {
                "workers": w,
                "rsinter": {
                    "wall_seconds": round(rs["wall_seconds"], 6),
                    "shots_per_second": round(rs["shots_per_second"], 2),
                    "peak_rss_mb": round(rs["peak_rss_mb"], 3),
                    "speedup_vs_1w": round(rs_1w_wall / rs["wall_seconds"], 4),
                    "total_shots": rs["total_shots"],
                },
                "sinter": {
                    "wall_seconds": round(si["wall_seconds"], 6),
                    "shots_per_second": round(si["shots_per_second"], 2),
                    "peak_rss_mb": round(si["peak_rss_mb"], 3),
                    "speedup_vs_1w": round(si_1w_wall / si["wall_seconds"], 4),
                    "total_shots": si["total_shots"],
                },
                "rsinter_vs_sinter_throughput_ratio": round(
                    rs["shots_per_second"] / si["shots_per_second"], 4
                ),
                "sinter_vs_rsinter_rss_ratio": round(
                    si["peak_rss_mb"] / rs["peak_rss_mb"], 4
                ),
            }
        )

    # Aggregate LER counts per circuit across all worker runs for maximum statistical power.
    counts: dict[tuple[str, str], list[int]] = {}
    for row in rows:
        key = (row["tool"], row["circuit"])
        if key not in counts:
            counts[key] = [0, 0]
        counts[key][0] += int(row["shots"])
        counts[key][1] += int(row["errors"])

    ler_agreement: list[dict[str, Any]] = []
    for path in fixtures:
        name = path.name
        d, r, p = parse_fixture_meta(name)
        rs_shots, rs_errors = counts[("rsinter", name)]
        si_shots, si_errors = counts[("sinter", name)]
        p_val = fisher_exact_two_sided(
            rs_errors,
            rs_shots - rs_errors,
            si_errors,
            si_shots - si_errors,
        )
        consistent = bool((rs_errors == 0 and si_errors == 0) or p_val >= FISHER_ALPHA)
        ler_agreement.append(
            {
                "circuit": name,
                "distance": d,
                "rounds": r,
                "p": p,
                "rsinter_shots": rs_shots,
                "rsinter_errors": rs_errors,
                "rsinter_ler": rs_errors / rs_shots,
                "rsinter_wilson_95": wilson_interval(rs_errors, rs_shots),
                "sinter_shots": si_shots,
                "sinter_errors": si_errors,
                "sinter_ler": si_errors / si_shots,
                "sinter_wilson_95": wilson_interval(si_errors, si_shots),
                "fisher_p_value": float(p_val),
                "ler_consistent": consistent,
            }
        )

    all_consistent = all(item["ler_consistent"] for item in ler_agreement)
    max_w_entry = scaling[-1]
    return {
        "schema_version": 1,
        "tier": tier.name,
        "workload": "surface_code:rotated_memory_x",
        "num_tasks": len(fixtures),
        "shots_per_task": tier.shots_per_task,
        "total_shots_per_sweep": len(fixtures) * tier.shots_per_task,
        "worker_counts": list(tier.worker_counts),
        "fisher_alpha": FISHER_ALPHA,
        "all_ler_consistent": all_consistent,
        "scaling": scaling,
        "ler_agreement": ler_agreement,
        "headline": {
            "max_workers": max_w_entry["workers"],
            "rsinter_max_workers_wall_seconds": max_w_entry["rsinter"]["wall_seconds"],
            "sinter_max_workers_wall_seconds": max_w_entry["sinter"]["wall_seconds"],
            "rsinter_max_workers_shots_per_second": max_w_entry["rsinter"]["shots_per_second"],
            "sinter_max_workers_shots_per_second": max_w_entry["sinter"]["shots_per_second"],
            "rsinter_max_workers_peak_rss_mb": max_w_entry["rsinter"]["peak_rss_mb"],
            "sinter_max_workers_peak_rss_mb": max_w_entry["sinter"]["peak_rss_mb"],
            "rsinter_scaling_1w_to_max": max_w_entry["rsinter"]["speedup_vs_1w"],
            "sinter_scaling_1w_to_max": max_w_entry["sinter"]["speedup_vs_1w"],
            "sinter_vs_rsinter_rss_ratio_max_workers": max_w_entry["sinter_vs_rsinter_rss_ratio"],
        },
    }


def _render_plot(summary: dict[str, Any], out_png: Path) -> None:
    """Lazy-import matplotlib to render throughput, RSS, and LER agreement panels."""
    import matplotlib

    matplotlib.use("Agg")
    import matplotlib.pyplot as plt

    scaling = summary["scaling"]
    workers = [s["workers"] for s in scaling]
    rs_sps = [s["rsinter"]["shots_per_second"] / 1e3 for s in scaling]
    si_sps = [s["sinter"]["shots_per_second"] / 1e3 for s in scaling]
    rs_rss = [s["rsinter"]["peak_rss_mb"] for s in scaling]
    si_rss = [s["sinter"]["peak_rss_mb"] for s in scaling]

    fig, axes = plt.subplots(1, 3, figsize=(14.5, 4.3), dpi=160)
    c_rs = "#1f6feb"
    c_si = "#d97706"

    # Panel 1: Throughput vs workers
    ax = axes[0]
    ax.plot(workers, rs_sps, marker="o", linewidth=2.0, color=c_rs, label="rsinter (rstim + rmatching)")
    ax.plot(workers, si_sps, marker="s", linewidth=2.0, linestyle="--", color=c_si, label="Sinter (stim + pymatching)")
    ax.set_title("Aggregate Throughput vs Workers")
    ax.set_xlabel("Workers")
    ax.set_ylabel("Throughput (kshots/s)")
    ax.set_xticks(workers)
    ax.grid(True, alpha=0.3)
    ax.legend(fontsize=8.5, loc="upper left")

    # Panel 2: Peak RSS vs workers
    ax = axes[1]
    x_pos = list(range(len(workers)))
    width = 0.36
    ax.bar([x - width / 2 for x in x_pos], rs_rss, width=width, color=c_rs, label="rsinter (single process)")
    ax.bar([x + width / 2 for x in x_pos], si_rss, width=width, color=c_si, label="Sinter (parent RSS lower bound)")
    ax.set_title("Peak Resident Set Size (RSS)")
    ax.set_xlabel("Workers")
    ax.set_ylabel("Peak RSS (MB)")
    ax.set_xticks(x_pos)
    ax.set_xticklabels([str(w) for w in workers])
    ax.set_ylim(0, max(max(rs_rss), max(si_rss)) * 1.28)
    ax.grid(True, axis="y", alpha=0.3)
    ax.legend(fontsize=8.5, loc="upper left")

    # Panel 3: LER agreement
    ax = axes[2]
    distances = sorted({item["distance"] for item in summary["ler_agreement"]})
    colors_d = {5: "#0f766e", 9: "#7c3aed"}
    for d in distances:
        items = sorted(
            [it for it in summary["ler_agreement"] if it["distance"] == d],
            key=lambda it: it["p"],
        )
        ps = [it["p"] for it in items]
        rs_ler = [max(it["rsinter_ler"], 1e-6) for it in items]
        si_ler = [max(it["sinter_ler"], 1e-6) for it in items]
        col = colors_d.get(d, "#334155")
        ax.plot(ps, si_ler, linestyle="--", marker="s", color=col, alpha=0.75, label=f"Sinter d={d}")
        ax.plot(ps, rs_ler, linestyle="-", marker="o", color=col, label=f"rsinter d={d}")
    ax.set_yscale("log")
    ax.set_title("Logical Error Rate Agreement")
    ax.set_xlabel("Physical error rate p")
    ax.set_ylabel("Logical error rate (LER)")
    ax.grid(True, which="both", alpha=0.25)
    ax.legend(fontsize=8.0, loc="lower right")

    fig.suptitle(
        f"End-to-End Multi-Core Sweep: rsinter vs. Sinter ({summary['tier']}, "
        f"{summary['total_shots_per_sweep']:,} shots/sweep)",
        fontsize=11.5,
        y=1.01,
    )
    fig.tight_layout()
    fig.savefig(out_png, bbox_inches="tight")
    plt.close(fig)


def _render_summary_markdown(summary: dict[str, Any], provenance: dict[str, Any]) -> str:
    tier_name = summary["tier"]
    lines = [
        f"# End-to-End Multi-Core `rsinter` vs. Python `Sinter` Benchmark ({tier_name})",
        "",
        "Paired end-to-end parallel sampling-and-decoding sweep comparing release `rsinter`",
        "(`rstim` + `rmatching`, Rayon thread pool) against Python `Sinter` (`stim` + `pymatching`,",
        "`multiprocessing` worker pool) on identical pinned rotated surface-code memory-X `.stim` circuits.",
        "",
        "## Environment",
        "",
        f"- **Date (UTC):** `{provenance['artifact_date']['value']}`",
        f"- **Source commit:** `{provenance['source_commit']['value']}`",
        f"- **OS:** `{provenance['os']['value']}`",
        f"- **CPU:** `{provenance['cpu_model']['value']}`",
        f"- **Rust:** `{provenance['rust_version']['value']}`",
        f"- **Python:** `{provenance['python_version']['value']}`",
        f"- **Workload:** `{summary['workload']}` ({summary['num_tasks']} circuits x {summary['shots_per_task']:,} shots = {summary['total_shots_per_sweep']:,} shots/sweep)",
        "",
        "## Multi-Core Scaling & Peak RSS",
        "",
        "| Workers | rsinter wall (s) | rsinter shots/s | rsinter RSS (MB) | Sinter wall (s) | Sinter shots/s | Sinter RSS* (MB) | rsinter/Sinter throughput | Sinter/rsinter RSS |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for entry in summary["scaling"]:
        rs = entry["rsinter"]
        si = entry["sinter"]
        lines.append(
            f"| {entry['workers']} | {rs['wall_seconds']:.3f} | {rs['shots_per_second']:,.0f} | "
            f"{rs['peak_rss_mb']:.1f} | {si['wall_seconds']:.3f} | {si['shots_per_second']:,.0f} | "
            f"{si['peak_rss_mb']:.1f} | {entry['rsinter_vs_sinter_throughput_ratio']:.2f}x | "
            f"{entry['sinter_vs_rsinter_rss_ratio']:.2f}x |"
        )

    lines.extend(
        [
            "",
            "*Note on RSS: `/usr/bin/time -l` measures peak resident set size of the main process. "
            "`rsinter` runs all worker threads inside a single process (full RSS), whereas `Sinter` "
            "spawns `num_workers` separate Python worker subprocesses, so the recorded Sinter RSS is "
            "a lower bound on its total multi-process memory footprint.",
            "",
            "## Logical Error Rate Agreement (Fisher Exact Test)",
            "",
            "| Circuit | d | r | p | rsinter LER (errors/shots) | Sinter LER (errors/shots) | Fisher p | Consistent |",
            "| --- | ---: | ---: | ---: | --- | --- | ---: | --- |",
        ]
    )
    for item in summary["ler_agreement"]:
        lines.append(
            f"| `{item['circuit']}` | {item['distance']} | {item['rounds']} | {item['p']:.3f} | "
            f"{item['rsinter_ler']:.5f} ({item['rsinter_errors']}/{item['rsinter_shots']}) | "
            f"{item['sinter_ler']:.5f} ({item['sinter_errors']}/{item['sinter_shots']}) | "
            f"{item['fisher_p_value']:.4f} | `{item['ler_consistent']}` |"
        )

    lines.extend(
        [
            "",
            f"- All paired circuits pass Fisher exact consistency (`p >= {summary['fisher_alpha']}` or both zero errors): `{summary['all_ler_consistent']}`.",
            "",
            "## Claims Limit",
            "",
            "Recorded metrics apply only to the pinned rotated surface-code memory-X `.stim` fixtures,",
            "shot budgets, worker counts, and hardware/software environment captured in `provenance.json`.",
            "",
        ]
    )
    return "\n".join(lines)


def _build_provenance_record(
    *,
    tier: TierSpec,
    fixtures: list[Path],
    sinter_python: str,
    commands: list[str],
    artifact_paths: list[Path],
    repo_root: Path = REPO_ROOT,
) -> dict[str, Any]:
    py_versions = _probe_python_versions(sinter_python)
    artifact_hashes = {
        _repo_relative(path, repo_root): {"sha256": sha256_file(path)}
        for path in artifact_paths
    }
    fixture_hashes = {
        _repo_relative(path, repo_root): sha256_file(path) for path in fixtures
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
            "value": py_versions.get("python", f"Python {platform.python_version()}"),
        },
        "dependency_versions": {
            "status": "recorded",
            "value": {
                "stim": py_versions.get("stim", "unknown"),
                "sinter": py_versions.get("sinter", "unknown"),
                "pymatching": py_versions.get("pymatching", "unknown"),
                "numpy": py_versions.get("numpy", "unknown"),
                "matplotlib": py_versions.get("matplotlib", "unknown"),
                "rstim": _crate_version("rstim"),
                "rmatching": _crate_version("rmatching"),
                "rsinter": _crate_version("rsinter"),
                "cargo": _cmd_stdout(["cargo", "--version"], cwd=repo_root) or "unknown",
            },
        },
        "external_repository_commits": {
            "status": "recorded",
            "value": [],
        },
        "seed_policy": {
            "status": "recorded",
            "value": {
                "policy": "independent_os_entropy_per_worker",
                "rsinter": "StdRng::from_entropy() per Rayon task",
                "sinter": "Stim default OS-entropy seeding per multiprocessing worker",
                "validation": f"two-sided Fisher exact test per circuit (alpha={FISHER_ALPHA})",
            },
        },
        "build_profile": {
            "status": "recorded",
            "value": {
                "profile": "release",
                "features": ["rmatching-runner"],
                "rsinter_binary": "target/release/rsinter",
            },
        },
        "shots_or_error_budget": {
            "status": "recorded",
            "value": {
                "tier": tier.name,
                "shots_per_task": tier.shots_per_task,
                "num_tasks": len(fixtures),
                "total_shots_per_sweep": len(fixtures) * tier.shots_per_task,
                "worker_counts": list(tier.worker_counts),
                "start_batch_size": tier.start_batch_size,
                "max_batch_size": tier.max_batch_size,
                "distances": list(tier.distances),
                "p_values": list(tier.p_values),
                "fixture_sha256": fixture_hashes,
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
        "family_id": "rsinter-vs-sinter",
        "site_evidence_item": {
            "id": f"rsinter-vs-sinter-{tier.name}",
            "title": f"End-to-end multi-core rsinter vs. Python Sinter sweep ({tier.name})",
            "status": "existing",
            "tier": tier.name,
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
                "benchmarks/rsinter_vs_sinter/README.md",
                _repo_relative(artifact_paths[0].parent / "provenance.json", repo_root),
            ],
            "claims_limit": (
                "Checked end-to-end sweep artifacts compare release rsinter (rstim + rmatching) "
                "against Python Sinter (stim + pymatching) on identical pinned rotated surface-code "
                "memory-X circuits in the recorded environment only."
            ),
            "caveats": [
                "rsinter parallelizes across tasks via Rayon threads in one process; Sinter distributes batches across multiprocessing worker subprocesses.",
                "External /usr/bin/time -l peak RSS captures full single-process memory for rsinter and parent-process lower-bound RSS for Sinter.",
                "Logical error rates are verified per circuit with two-sided Fisher exact tests (alpha=0.01).",
            ],
        },
        "provenance": provenance,
    }


def run_benchmark(
    *,
    tier_name: str,
    out_dir: Path,
    sinter_python: str | None = None,
    rsinter_bin: Path | None = None,
    skip_plot: bool = False,
) -> Path:
    tier = TIERS[tier_name]
    fixtures = fixture_paths_for_tier(tier)
    resolved_py = resolve_sinter_python(sinter_python)
    resolved_rsinter = ensure_rsinter_binary(rsinter_bin)
    out_dir.mkdir(parents=True, exist_ok=True)

    rows: list[dict[str, Any]] = []
    total_shots_per_sweep = len(fixtures) * tier.shots_per_task

    with tempfile.TemporaryDirectory(prefix="rsinter_vs_sinter_") as tmp_name:
        tmp_dir = Path(tmp_name)
        for workers in tier.worker_counts:
            print(f"[rsinter-vs-sinter:{tier.name}] running rsinter workers={workers} ...", flush=True)
            rs_wall, rs_rss, rs_tasks = _run_rsinter_sweep(
                rsinter_bin=resolved_rsinter,
                fixtures=fixtures,
                workers=workers,
                tier=tier,
                tmp_dir=tmp_dir,
            )
            rs_sps = total_shots_per_sweep / rs_wall
            for t in rs_tasks:
                d, r, p = parse_fixture_meta(t["circuit"])
                rows.append(
                    {
                        "tool": "rsinter",
                        "decoder": t["decoder"],
                        "workers": workers,
                        "circuit": t["circuit"],
                        "distance": d,
                        "rounds": r,
                        "p": p,
                        "shots": t["shots"],
                        "errors": t["errors"],
                        "ler": t["errors"] / t["shots"],
                        "task_seconds": t["task_seconds"],
                        "sweep_wall_seconds": round(rs_wall, 6),
                        "sweep_shots_per_second": round(rs_sps, 2),
                        "peak_rss_mb": round(rs_rss, 3),
                        "status": "ok",
                    }
                )

            print(f"[rsinter-vs-sinter:{tier.name}] running sinter workers={workers} ...", flush=True)
            si_wall, si_rss, si_tasks = _run_sinter_sweep(
                sinter_python=resolved_py,
                fixtures=fixtures,
                workers=workers,
                tier=tier,
                tmp_dir=tmp_dir,
            )
            si_sps = total_shots_per_sweep / si_wall
            for t in si_tasks:
                d, r, p = parse_fixture_meta(t["circuit"])
                rows.append(
                    {
                        "tool": "sinter",
                        "decoder": t["decoder"],
                        "workers": workers,
                        "circuit": t["circuit"],
                        "distance": d,
                        "rounds": r,
                        "p": p,
                        "shots": t["shots"],
                        "errors": t["errors"],
                        "ler": t["errors"] / t["shots"],
                        "task_seconds": t["task_seconds"],
                        "sweep_wall_seconds": round(si_wall, 6),
                        "sweep_shots_per_second": round(si_sps, 2),
                        "peak_rss_mb": round(si_rss, 3),
                        "status": "ok",
                    }
                )

    csv_path = out_dir / "results.csv"
    fieldnames = [
        "tool",
        "decoder",
        "workers",
        "circuit",
        "distance",
        "rounds",
        "p",
        "shots",
        "errors",
        "ler",
        "task_seconds",
        "sweep_wall_seconds",
        "sweep_shots_per_second",
        "peak_rss_mb",
        "status",
    ]
    with csv_path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)

    summary = _build_summary(tier=tier, fixtures=fixtures, rows=rows)
    summary_json_path = out_dir / "summary.json"
    summary_json_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    artifact_paths = [csv_path, summary_json_path]
    png_path = out_dir / "rsinter_vs_sinter.png"
    if not skip_plot:
        _render_plot(summary, png_path)
        artifact_paths.append(png_path)

    commands = [
        f"python3 -m benchmarks.rsinter_vs_sinter.run --tier {tier.name} --out {_repo_relative(out_dir)}"
    ]

    prelim = _build_provenance_record(
        tier=tier,
        fixtures=fixtures,
        sinter_python=resolved_py,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    summary_md_path = out_dir / "summary.md"
    summary_md_path.write_text(
        _render_summary_markdown(summary, prelim["provenance"]),
        encoding="utf-8",
    )
    artifact_paths.append(summary_md_path)

    final_record = _build_provenance_record(
        tier=tier,
        fixtures=fixtures,
        sinter_python=resolved_py,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    provenance_path = out_dir / "provenance.json"
    provenance_path.write_text(json.dumps(final_record, indent=2) + "\n", encoding="utf-8")
    return provenance_path


def verify_bundle(bundle_dir: Path, *, repo_root: Path = REPO_ROOT) -> list[str]:
    """Verify integrity, provenance completeness, metrics, and Fisher exact LER agreement."""
    errors: list[str] = []
    provenance_path = bundle_dir / "provenance.json"
    if not provenance_path.is_file():
        return [f"missing provenance file: {provenance_path}"]

    try:
        payload = json.loads(provenance_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [f"invalid provenance JSON: {exc.msg}"]

    provenance = payload.get("provenance")
    if not isinstance(provenance, dict):
        return ["provenance.json missing top-level provenance object"]

    if provenance.get("schema_version") != PROVENANCE_SCHEMA_VERSION:
        errors.append(f"provenance.schema_version must be {PROVENANCE_SCHEMA_VERSION}")

    for field in PROVENANCE_REQUIRED_FIELDS:
        if field == "schema_version":
            continue
        if field not in provenance:
            errors.append(f"provenance missing required field {field}")
            continue
        entry = provenance[field]
        if not isinstance(entry, dict):
            errors.append(f"provenance.{field} must be an object")
            continue
        if entry.get("status") != "recorded":
            errors.append(
                f"provenance.{field} must have status='recorded', got {entry.get('status')!r}"
            )
            continue
        if "value" not in entry or entry["value"] in (None, ""):
            errors.append(f"provenance.{field} recorded entry must have non-empty value")

    # Reject any nested 'not_recorded' status anywhere in provenance.
    def _scan_not_recorded(obj: Any, path: str) -> None:
        if isinstance(obj, dict):
            if obj.get("status") == "not_recorded":
                errors.append(f"provenance field at {path} has status='not_recorded'")
            for k, v in obj.items():
                _scan_not_recorded(v, f"{path}.{k}")
        elif isinstance(obj, list):
            for idx, v in enumerate(obj):
                _scan_not_recorded(v, f"{path}[{idx}]")

    _scan_not_recorded(provenance, "provenance")

    artifact_hashes = (
        provenance.get("artifact_hashes", {}).get("value")
        if isinstance(provenance.get("artifact_hashes"), dict)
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

    csv_path = bundle_dir / "results.csv"
    csv_rows: list[dict[str, str]] = []
    if not csv_path.is_file():
        errors.append(f"missing results.csv in {bundle_dir}")
    else:
        with csv_path.open(encoding="utf-8") as handle:
            csv_rows = list(csv.DictReader(handle))
        if not csv_rows:
            errors.append("results.csv has no rows")
        else:
            tools = {row.get("tool") for row in csv_rows}
            if not {"rsinter", "sinter"}.issubset(tools):
                errors.append(
                    f"results.csv must contain both rsinter and sinter, found {sorted(t for t in tools if t)}"
                )
            for idx, row in enumerate(csv_rows):
                if row.get("status") != "ok":
                    errors.append(f"non-ok row {idx} in results.csv: status={row.get('status')!r}")
                for col in ("sweep_wall_seconds", "sweep_shots_per_second", "peak_rss_mb"):
                    val = float(row.get(col, "0") or 0)
                    if not math.isfinite(val) or val <= 0.0:
                        errors.append(f"row {idx} in results.csv has non-positive {col}={val}")
                if int(row.get("shots", "0") or 0) <= 0:
                    errors.append(f"row {idx} in results.csv has non-positive shots")

    summary_path = bundle_dir / "summary.json"
    if not summary_path.is_file():
        errors.append(f"missing summary.json in {bundle_dir}")
    else:
        summary = json.loads(summary_path.read_text(encoding="utf-8"))
        if not summary.get("all_ler_consistent"):
            errors.append("summary.json reports all_ler_consistent=false")

        ler_items = summary.get("ler_agreement")
        if not isinstance(ler_items, list) or not ler_items:
            errors.append("summary.json missing non-empty ler_agreement list")
        else:
            alpha = float(summary.get("fisher_alpha", FISHER_ALPHA))
            # Cross-check summary counts against CSV and independently recompute Fisher exact test.
            csv_counts: dict[tuple[str, str], list[int]] = {}
            for row in csv_rows:
                key = (row["tool"], row["circuit"])
                if key not in csv_counts:
                    csv_counts[key] = [0, 0]
                csv_counts[key][0] += int(row["shots"])
                csv_counts[key][1] += int(row["errors"])

            for item in ler_items:
                circuit = item["circuit"]
                rs_shots = int(item["rsinter_shots"])
                rs_errors = int(item["rsinter_errors"])
                si_shots = int(item["sinter_shots"])
                si_errors = int(item["sinter_errors"])
                if rs_shots <= 0 or si_shots <= 0:
                    errors.append(f"summary.json {circuit} has non-positive shot count")
                    continue
                if rs_errors < 0 or rs_errors > rs_shots or si_errors < 0 or si_errors > si_shots:
                    errors.append(f"summary.json {circuit} has out-of-range error count")
                    continue
                if csv_counts:
                    expected_rs = csv_counts.get(("rsinter", circuit))
                    expected_si = csv_counts.get(("sinter", circuit))
                    if expected_rs != [rs_shots, rs_errors]:
                        errors.append(
                            f"summary.json rsinter counts for {circuit} ({rs_shots}, {rs_errors}) "
                            f"do not match results.csv ({expected_rs})"
                        )
                    if expected_si != [si_shots, si_errors]:
                        errors.append(
                            f"summary.json sinter counts for {circuit} ({si_shots}, {si_errors}) "
                            f"do not match results.csv ({expected_si})"
                        )
                recomputed_p = fisher_exact_two_sided(
                    rs_errors,
                    rs_shots - rs_errors,
                    si_errors,
                    si_shots - si_errors,
                )
                consistent = (rs_errors == 0 and si_errors == 0) or recomputed_p >= alpha
                if not consistent:
                    errors.append(
                        f"Fisher exact LER mismatch for {circuit}: "
                        f"rsinter={rs_errors}/{rs_shots}, sinter={si_errors}/{si_shots}, "
                        f"p={recomputed_p:.6g} < {alpha}"
                    )

        scaling = summary.get("scaling")
        if not isinstance(scaling, list) or not scaling:
            errors.append("summary.json missing non-empty scaling list")
        else:
            for entry in scaling:
                for tool in ("rsinter", "sinter"):
                    stats = entry.get(tool, {})
                    for metric in ("wall_seconds", "shots_per_second", "peak_rss_mb"):
                        val = float(stats.get(metric, 0.0))
                        if not math.isfinite(val) or val <= 0.0:
                            errors.append(
                                f"summary.json scaling w={entry.get('workers')} {tool}.{metric}={val} must be positive"
                            )

    return errors


def main(argv: list[str] | None = None) -> int:
    raw_argv = list(sys.argv[1:] if argv is None else argv)
    if not raw_argv or raw_argv[0] not in ("run", "verify", "-h", "--help"):
        raw_argv = ["run", *raw_argv]

    parser = argparse.ArgumentParser(
        description="Run or verify the end-to-end multi-core rsinter vs. Sinter benchmark."
    )
    sub = parser.add_subparsers(dest="command", required=True)

    run_p = sub.add_parser("run", help="Run the rsinter vs. Sinter benchmark.")
    run_p.add_argument("--tier", choices=sorted(TIERS), default="smoke")
    run_p.add_argument(
        "--out",
        type=Path,
        default=Path("benchmarks/rsinter_vs_sinter/results/smoke"),
    )
    run_p.add_argument("--sinter-python", type=str, default=None)
    run_p.add_argument("--rsinter-bin", type=Path, default=None)
    run_p.add_argument("--skip-plot", action="store_true")

    verify_p = sub.add_parser("verify", help="Verify an rsinter vs. Sinter bundle.")
    verify_p.add_argument("--dir", type=Path, required=True)

    args = parser.parse_args(raw_argv)
    if args.command == "run":
        provenance_path = run_benchmark(
            tier_name=args.tier,
            out_dir=args.out,
            sinter_python=args.sinter_python,
            rsinter_bin=args.rsinter_bin,
            skip_plot=args.skip_plot,
        )
        errors = verify_bundle(args.out)
        if errors:
            for err in errors:
                print(f"error: {err}", file=sys.stderr)
            return 1
        print(f"PASS: wrote and verified {provenance_path}")
        return 0

    errors = verify_bundle(args.dir)
    if errors:
        for err in errors:
            print(f"error: {err}", file=sys.stderr)
        return 1
    print(f"PASS: verified rsinter vs. Sinter bundle in {args.dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
