"""Reviewer-facing atom-loss and delayed-erasure benchmark track with canonical provenance.

Quantifies:
1. Steady-state sampling overhead of native atom-loss and delayed-erasure (dual-rail)
   simulation versus Pauli-only sampling.
2. Logical error rate and decoding throughput of erasure-conditioned decoding versus
   erasure-unaware baseline decoding across Mid-SWAP atom-loss and dual-rail cavity cases.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import importlib.metadata
import json
import math
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

from .artifacts import native_total, wilson
from .run import checked, decoder_case, generate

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

SAMPLING_CSV_HEADER = [
    "track",
    "workload",
    "distance",
    "rounds",
    "shots",
    "repeats",
    "pauli_only_median_s",
    "pauli_only_shots_per_s",
    "erasure_median_s",
    "erasure_shots_per_s",
    "overhead_ratio",
]

DECODING_CSV_HEADER = [
    "track",
    "case_label",
    "distance",
    "rounds",
    "loss_param",
    "decoder",
    "conditioned",
    "shots",
    "errors",
    "logical_error_rate",
    "wilson_low",
    "wilson_high",
    "median_total_s",
    "shots_per_s",
]

TRACK_TIERS: dict[str, dict[str, Any]] = {
    "smoke": {
        "sampling_distances": [3, 5],
        "sampling_shots": 512,
        "sampling_repeats": 3,
        "decoding_cases": [(3, 3, 0.003), (3, 3, 0.01)],
        "decoding_shots": 500,
        "decoding_repeats": 3,
        "dual_rail_train_shots": 2048,
        "dual_rail_eval_shots": 1024,
        "dual_rail_sample_shots": 512,
        "dual_rail_repeats": 3,
    },
    "full": {
        "sampling_distances": [3, 5, 7],
        "sampling_shots": 1024,
        "sampling_repeats": 3,
        "decoding_cases": [(3, 3, 0.003), (3, 3, 0.01), (5, 5, 0.003), (5, 5, 0.01)],
        "decoding_shots": 5000,
        "decoding_repeats": 3,
        "dual_rail_train_shots": 8192,
        "dual_rail_eval_shots": 4096,
        "dual_rail_sample_shots": 1024,
        "dual_rail_repeats": 3,
    },
}


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _cmd_stdout(args: list[str], cwd: Path = REPO_ROOT) -> str:
    result = subprocess.run(args, cwd=cwd, capture_output=True, text=True, check=False)
    return result.stdout.strip() if result.returncode == 0 else ""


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
    ws = tomllib.loads((REPO_ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    return str(ws.get("workspace", {}).get("package", {}).get("version", "unknown"))


def _repo_relative(path: Path, repo_root: Path = REPO_ROOT) -> str:
    try:
        return path.resolve().relative_to(repo_root.resolve()).as_posix()
    except ValueError:
        return path.name


def measure_midswap_sampling_overhead(
    *,
    rstim_bin: Path,
    sampler_bin: Path,
    work_dir: Path,
    distances: list[int],
    shots: int,
    repeats: int,
    pauli_p: float = 0.001,
    loss_p: float = 0.003,
) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    for distance in distances:
        case_dir = work_dir / f"sampling-d{distance}"
        case_dir.mkdir(parents=True, exist_ok=True)
        pauli_circuit = case_dir / "pauli_only.stim"
        loss_circuit = case_dir / "atom_loss.stim"
        generate(rstim_bin, pauli_circuit, distance, distance, 0.0, pauli=pauli_p)
        generate(rstim_bin, loss_circuit, distance, distance, loss_p, pauli=pauli_p)

        pauli_json = case_dir / "pauli_only.json"
        loss_json = case_dir / "atom_loss.json"
        checked([sampler_bin, pauli_circuit, shots, repeats, pauli_json])
        checked([sampler_bin, loss_circuit, shots, repeats, loss_json])

        pauli_data = json.loads(pauli_json.read_text(encoding="utf-8"))
        loss_data = json.loads(loss_json.read_text(encoding="utf-8"))
        pauli_secs = [r["sample_seconds"] for r in pauli_data["records"]]
        loss_secs = [r["sample_seconds"] for r in loss_data["records"]]
        pauli_med = statistics.median(pauli_secs)
        loss_med = statistics.median(loss_secs)

        rows.append(
            {
                "track": "midswap-atom-loss",
                "workload": f"surface_code:rotated_memory_z_midswap_d{distance}_r{distance}",
                "distance": distance,
                "rounds": distance,
                "shots": shots,
                "repeats": repeats,
                "pauli_probability": pauli_p,
                "loss_probability": loss_p,
                "pauli_only_seconds": pauli_secs,
                "pauli_only_median_s": pauli_med,
                "pauli_only_shots_per_s": shots / pauli_med,
                "erasure_seconds": loss_secs,
                "erasure_median_s": loss_med,
                "erasure_shots_per_s": shots / loss_med,
                "overhead_ratio": loss_med / pauli_med,
            }
        )
    return rows


def run_dual_rail_benchmark(
    *,
    dual_rail_bin: Path,
    work_dir: Path,
    train_shots: int,
    eval_shots: int,
    sample_shots: int,
    repeats: int,
    seed: int,
) -> dict[str, Any]:
    out_json = work_dir / "dual_rail.json"
    checked(
        [
            dual_rail_bin,
            "--out",
            out_json,
            "--train-shots",
            train_shots,
            "--eval-shots",
            eval_shots,
            "--sample-shots",
            sample_shots,
            "--repeats",
            repeats,
            "--seed",
            seed,
        ]
    )
    data = json.loads(out_json.read_text(encoding="utf-8"))
    for profile in data["profiles"]:
        for key in ("conditioned", "unconditioned"):
            entry = profile["decoding"][key]
            entry["wilson_95"] = wilson(entry["errors"], entry["shots"])
    return data


def _build_csv_tables(
    sampling_rows: list[dict[str, Any]],
    midswap_decoding: list[dict[str, Any]],
    dual_rail: dict[str, Any],
) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    sampling_csv: list[dict[str, Any]] = []
    for row in sampling_rows:
        sampling_csv.append(
            {
                "track": row["track"],
                "workload": row["workload"],
                "distance": row["distance"],
                "rounds": row["rounds"],
                "shots": row["shots"],
                "repeats": row["repeats"],
                "pauli_only_median_s": f"{row['pauli_only_median_s']:.9f}",
                "pauli_only_shots_per_s": f"{row['pauli_only_shots_per_s']:.2f}",
                "erasure_median_s": f"{row['erasure_median_s']:.9f}",
                "erasure_shots_per_s": f"{row['erasure_shots_per_s']:.2f}",
                "overhead_ratio": f"{row['overhead_ratio']:.6f}",
            }
        )

    pauli_dr = dual_rail["pauli_only_sampling"]
    for prof in dual_rail["profiles"]:
        s = prof["sampling"]
        sampling_csv.append(
            {
                "track": "dual-rail-delayed-erasure",
                "workload": f"{dual_rail['workload']}:{prof['profile']}",
                "distance": dual_rail["distance"],
                "rounds": dual_rail["rounds"],
                "shots": s["shots"],
                "repeats": s["repeats"],
                "pauli_only_median_s": f"{pauli_dr['median_seconds']:.9f}",
                "pauli_only_shots_per_s": f"{pauli_dr['shots_per_second']:.2f}",
                "erasure_median_s": f"{s['median_seconds']:.9f}",
                "erasure_shots_per_s": f"{s['shots_per_second']:.2f}",
                "overhead_ratio": f"{s['overhead_vs_pauli_only']:.6f}",
            }
        )

    decoding_csv: list[dict[str, Any]] = []
    for case in midswap_decoding:
        d = case["distance"]
        r = case["rounds"]
        loss = case["loss_probability"]
        label = f"midswap_d{d}_p{loss:.3f}"
        for decoder_name in (
            "envelope-matching",
            "envelope-matching-offline",
            "pymatching-envelope",
            "pymatching-fixed",
        ):
            entry = case["decoders"][decoder_name]
            med_s = statistics.median(entry["total_seconds"])
            w_lo, w_hi = entry["wilson_95"]
            decoding_csv.append(
                {
                    "track": "midswap-atom-loss",
                    "case_label": label,
                    "distance": d,
                    "rounds": r,
                    "loss_param": f"{loss:.4f}",
                    "decoder": decoder_name,
                    "conditioned": "false" if decoder_name == "pymatching-fixed" else "true",
                    "shots": entry["shots"],
                    "errors": entry["errors"],
                    "logical_error_rate": f"{entry['logical_error_rate']:.8f}",
                    "wilson_low": f"{w_lo:.8f}",
                    "wilson_high": f"{w_hi:.8f}",
                    "median_total_s": f"{med_s:.9f}",
                    "shots_per_s": f"{entry['shots'] / med_s:.2f}",
                }
            )

    for prof in dual_rail["profiles"]:
        label = f"dual_rail_{prof['profile']}_d{dual_rail['distance']}"
        for key, decoder_name, is_cond in (
            ("conditioned", "dual-rail-conditioned", "true"),
            ("unconditioned", "dual-rail-unconditioned", "false"),
        ):
            entry = prof["decoding"][key]
            w_lo, w_hi = entry["wilson_95"]
            decoding_csv.append(
                {
                    "track": "dual-rail-delayed-erasure",
                    "case_label": label,
                    "distance": dual_rail["distance"],
                    "rounds": dual_rail["rounds"],
                    "loss_param": f"{prof['cz_first_erasure']:.4f}",
                    "decoder": decoder_name,
                    "conditioned": is_cond,
                    "shots": entry["shots"],
                    "errors": entry["errors"],
                    "logical_error_rate": f"{entry['logical_error_rate']:.8f}",
                    "wilson_low": f"{w_lo:.8f}",
                    "wilson_high": f"{w_hi:.8f}",
                    "median_total_s": f"{entry['median_decode_seconds']:.9f}",
                    "shots_per_s": f"{entry['shots_per_second']:.2f}",
                }
            )

    return sampling_csv, decoding_csv


def render_plot(
    sampling_rows: list[dict[str, Any]],
    midswap_decoding: list[dict[str, Any]],
    dual_rail: dict[str, Any],
    out_png: Path,
) -> None:
    fig, (ax_samp, ax_ler) = plt.subplots(1, 2, figsize=(12.5, 4.8), dpi=160)

    # Panel A: Sampling throughput (shots/s)
    labels = [f"Mid-SWAP d={r['distance']}" for r in sampling_rows] + [
        f"Dual-rail ({p['profile']})" for p in dual_rail["profiles"]
    ]
    pauli_sps = [r["pauli_only_shots_per_s"] for r in sampling_rows] + [
        dual_rail["pauli_only_sampling"]["shots_per_second"]
        for _ in dual_rail["profiles"]
    ]
    erasure_sps = [r["erasure_shots_per_s"] for r in sampling_rows] + [
        p["sampling"]["shots_per_second"] for p in dual_rail["profiles"]
    ]
    x = np.arange(len(labels))
    width = 0.36
    ax_samp.bar(x - width / 2, pauli_sps, width, label="Pauli-only baseline", color="#4c78a8")
    ax_samp.bar(x + width / 2, erasure_sps, width, label="Native atom-loss / erasure", color="#f58518")
    ax_samp.set_yscale("log")
    ax_samp.set_ylabel("Sampling throughput (shots / s)")
    ax_samp.set_title("A. Native Erasure Sampling Throughput")
    ax_samp.set_xticks(x)
    ax_samp.set_xticklabels(labels, rotation=20, ha="right", fontsize=8)
    ax_samp.grid(True, axis="y", linestyle="--", alpha=0.4)
    ax_samp.legend(fontsize=8)

    # Panel B: Conditioned vs. unconditioned decoding LER
    case_labels = [
        f"Mid-SWAP d={c['distance']}\np={c['loss_probability']:.3f}" for c in midswap_decoding
    ] + [f"Dual-rail\n{p['profile']}" for p in dual_rail["profiles"]]
    cond_ler = [c["decoders"]["envelope-matching"]["logical_error_rate"] for c in midswap_decoding] + [
        p["decoding"]["conditioned"]["logical_error_rate"] for p in dual_rail["profiles"]
    ]
    uncond_ler = [c["decoders"]["pymatching-fixed"]["logical_error_rate"] for c in midswap_decoding] + [
        p["decoding"]["unconditioned"]["logical_error_rate"] for p in dual_rail["profiles"]
    ]
    cond_err_lo = [
        max(0.0, c["decoders"]["envelope-matching"]["logical_error_rate"] - c["decoders"]["envelope-matching"]["wilson_95"][0])
        for c in midswap_decoding
    ] + [
        max(0.0, p["decoding"]["conditioned"]["logical_error_rate"] - p["decoding"]["conditioned"]["wilson_95"][0])
        for p in dual_rail["profiles"]
    ]
    cond_err_hi = [
        max(0.0, c["decoders"]["envelope-matching"]["wilson_95"][1] - c["decoders"]["envelope-matching"]["logical_error_rate"])
        for c in midswap_decoding
    ] + [
        max(0.0, p["decoding"]["conditioned"]["wilson_95"][1] - p["decoding"]["conditioned"]["logical_error_rate"])
        for p in dual_rail["profiles"]
    ]
    uncond_err_lo = [
        max(0.0, c["decoders"]["pymatching-fixed"]["logical_error_rate"] - c["decoders"]["pymatching-fixed"]["wilson_95"][0])
        for c in midswap_decoding
    ] + [
        max(0.0, p["decoding"]["unconditioned"]["logical_error_rate"] - p["decoding"]["unconditioned"]["wilson_95"][0])
        for p in dual_rail["profiles"]
    ]
    uncond_err_hi = [
        max(0.0, c["decoders"]["pymatching-fixed"]["wilson_95"][1] - c["decoders"]["pymatching-fixed"]["logical_error_rate"])
        for c in midswap_decoding
    ] + [
        max(0.0, p["decoding"]["unconditioned"]["wilson_95"][1] - p["decoding"]["unconditioned"]["logical_error_rate"])
        for p in dual_rail["profiles"]
    ]

    x2 = np.arange(len(case_labels))
    ax_ler.bar(
        x2 - width / 2,
        uncond_ler,
        width,
        yerr=[uncond_err_lo, uncond_err_hi],
        capsize=3,
        label="Erasure-unaware baseline",
        color="#e45756",
    )
    ax_ler.bar(
        x2 + width / 2,
        cond_ler,
        width,
        yerr=[cond_err_lo, cond_err_hi],
        capsize=3,
        label="Erasure-conditioned decoder",
        color="#54a24b",
    )
    ax_ler.set_ylabel("Logical error rate (95% Wilson CI)")
    ax_ler.set_title("B. Conditioned vs. Erasure-Unaware Decoding LER")
    ax_ler.set_xticks(x2)
    ax_ler.set_xticklabels(case_labels, fontsize=8)
    ax_ler.grid(True, axis="y", linestyle="--", alpha=0.4)
    ax_ler.legend(fontsize=8)

    fig.tight_layout()
    out_png.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(out_png)
    plt.close(fig)


def render_summary_markdown(
    summary: dict[str, Any], provenance: dict[str, Any], tier_name: str
) -> str:
    lines = [
        f"# Atom-Loss and Delayed-Erasure Benchmark Track ({tier_name})",
        "",
        "Quantifies (1) steady-state sampling overhead of native atom-loss and persistent",
        "dual-rail delayed-erasure simulation versus Pauli-only sampling, and (2) logical",
        "error rate and throughput of erasure-conditioned versus erasure-unaware decoding.",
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
        "## 1. Steady-State Sampling Overhead",
        "",
        "| Track | Workload | Shots | Pauli-only shots/s | Erasure shots/s | Overhead (erasure/Pauli) |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for row in summary["sampling_overhead_table"]:
        lines.append(
            f"| {row['track']} | `{row['workload']}` | {row['shots']} | "
            f"{float(row['pauli_only_shots_per_s']):,.0f} | "
            f"{float(row['erasure_shots_per_s']):,.0f} | "
            f"{float(row['overhead_ratio']):.2f}x |"
        )

    lines.extend(
        [
            "",
            "## 2. Erasure-Conditioned vs. Erasure-Unaware Decoding",
            "",
            "| Track | Case | Decoder | Conditioned | LER (errors/shots) | 95% Wilson CI | Throughput (shots/s) |",
            "| --- | --- | --- | --- | --- | --- | --- |",
        ]
    )
    for row in summary["decoding_comparison_table"]:
        lines.append(
            f"| {row['track']} | `{row['case_label']}` | `{row['decoder']}` | {row['conditioned']} | "
            f"{float(row['logical_error_rate']):.5f} ({row['errors']}/{row['shots']}) | "
            f"[{float(row['wilson_low']):.5f}, {float(row['wilson_high']):.5f}] | "
            f"{float(row['shots_per_s']):,.0f} |"
        )

    lines.extend(
        [
            "",
            "## Claims Limit",
            "",
            "Recorded timings and error rates apply strictly to the stated Mid-SWAP and",
            "dual-rail cavity workloads, seeds, shot budgets, and hardware/software",
            "environment captured in `provenance.json`. No threshold fit or universal",
            "decoder ranking is claimed.",
            "",
        ]
    )
    return "\n".join(lines)


def build_provenance_record(
    *,
    tier_name: str,
    tier_cfg: dict[str, Any],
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
                "stim": _package_version("stim"),
                "pymatching": _package_version("pymatching"),
                "numpy": _package_version("numpy"),
                "scipy": _package_version("scipy"),
                "matplotlib": _package_version("matplotlib"),
                "rstim": _crate_version("rstim"),
                "renvelope": _crate_version("renvelope"),
                "rmatching": _crate_version("rmatching"),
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
                "midswap_sampling_seed_base": 1700,
                "midswap_decoding_seed": 20260911,
                "dual_rail_seed": 20260920,
                "shared_shot_pool_per_case": True,
            },
        },
        "build_profile": {
            "status": "recorded",
            "value": {
                "profile": "release",
                "rstim_binary": "target/release/rstim",
                "sampling_binary": "target/release/examples/atom_loss_sampling_benchmark",
                "exporter_binary": "target/release/examples/export_matching_benchmark",
                "offline_binary": "target/release/examples/offline_matching_benchmark",
                "dual_rail_binary": "target/release/examples/dual_rail_erasure_benchmark",
            },
        },
        "shots_or_error_budget": {
            "status": "recorded",
            "value": {
                "tier": tier_name,
                "midswap_sampling_distances": tier_cfg["sampling_distances"],
                "midswap_sampling_shots": tier_cfg["sampling_shots"],
                "midswap_sampling_repeats": tier_cfg["sampling_repeats"],
                "midswap_decoding_cases": [
                    {"distance": d, "rounds": r, "loss_probability": p}
                    for d, r, p in tier_cfg["decoding_cases"]
                ],
                "midswap_decoding_shots": tier_cfg["decoding_shots"],
                "midswap_decoding_repeats": tier_cfg["decoding_repeats"],
                "dual_rail_train_shots": tier_cfg["dual_rail_train_shots"],
                "dual_rail_eval_shots": tier_cfg["dual_rail_eval_shots"],
                "dual_rail_sample_shots": tier_cfg["dual_rail_sample_shots"],
                "dual_rail_repeats": tier_cfg["dual_rail_repeats"],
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
        "family_id": "atom-loss-erasure-track",
        "site_evidence_item": {
            "id": f"atom-loss-erasure-track-{tier_name}",
            "title": f"Atom-loss and delayed-erasure benchmark track ({tier_name})",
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
                "benchmarks/atom_loss/README.md",
                _repo_relative(artifact_paths[0].parent / "provenance.json", repo_root),
            ],
            "claims_limit": (
                "Checked atom-loss and delayed-erasure artifacts document steady-state sampling "
                "overhead and conditioned versus erasure-unaware decoding on the stated Mid-SWAP "
                "and dual-rail workloads in the recorded environment only."
            ),
            "caveats": [
                "Mid-SWAP PyMatching fixed-weight baseline still uses canonical syndromes from the envelope compiler, isolating weight conditioning.",
                "Dual-rail cavity conditioned vs. unconditioned comparison uses empirical joint-logical fits on identical evaluation shots.",
            ],
        },
        "provenance": provenance,
    }


def _write_csv(path: Path, header: list[str], rows: list[dict[str, Any]]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=header)
        writer.writeheader()
        for row in rows:
            writer.writerow(row)


def run_erasure_track(*, tier_name: str, output_dir: Path) -> Path:
    tier_cfg = TRACK_TIERS[tier_name]
    output_dir.mkdir(parents=True, exist_ok=True)

    rstim_bin = REPO_ROOT / "target/release/rstim"
    sampler_bin = REPO_ROOT / "target/release/examples/atom_loss_sampling_benchmark"
    exporter_bin = REPO_ROOT / "target/release/examples/export_matching_benchmark"
    dual_rail_bin = REPO_ROOT / "target/release/examples/dual_rail_erasure_benchmark"
    for binary in (rstim_bin, sampler_bin, exporter_bin, dual_rail_bin):
        if not binary.is_file():
            raise FileNotFoundError(
                f"Required release binary missing: {binary}. Build release targets first."
            )

    with tempfile.TemporaryDirectory(prefix="atom-loss-track-") as tmp:
        work_dir = Path(tmp)
        print(f"[erasure-track:{tier_name}] measuring Mid-SWAP sampling overhead...", flush=True)
        sampling_rows = measure_midswap_sampling_overhead(
            rstim_bin=rstim_bin,
            sampler_bin=sampler_bin,
            work_dir=work_dir / "sampling",
            distances=tier_cfg["sampling_distances"],
            shots=tier_cfg["sampling_shots"],
            repeats=tier_cfg["sampling_repeats"],
        )

        print(f"[erasure-track:{tier_name}] measuring Mid-SWAP conditioned vs unaware decoding...", flush=True)
        midswap_decoding: list[dict[str, Any]] = []
        for d, r, loss_p in tier_cfg["decoding_cases"]:
            print(f"  case d={d} r={r} p_loss={loss_p}", flush=True)
            case = decoder_case(
                rstim_bin,
                exporter_bin,
                work_dir / f"decode-d{d}-p{loss_p}",
                d,
                r,
                loss_p,
                tier_cfg["decoding_shots"],
                20260911,
                tier_cfg["decoding_repeats"],
            )
            midswap_decoding.append(case)

        print(f"[erasure-track:{tier_name}] measuring dual-rail delayed-erasure track...", flush=True)
        dual_rail = run_dual_rail_benchmark(
            dual_rail_bin=dual_rail_bin,
            work_dir=work_dir / "dual_rail",
            train_shots=tier_cfg["dual_rail_train_shots"],
            eval_shots=tier_cfg["dual_rail_eval_shots"],
            sample_shots=tier_cfg["dual_rail_sample_shots"],
            repeats=tier_cfg["dual_rail_repeats"],
            seed=20260920,
        )

    sampling_csv, decoding_csv = _build_csv_tables(sampling_rows, midswap_decoding, dual_rail)

    sampling_csv_path = output_dir / "sampling_overhead.csv"
    decoding_csv_path = output_dir / "decoding_comparison.csv"
    _write_csv(sampling_csv_path, SAMPLING_CSV_HEADER, sampling_csv)
    _write_csv(decoding_csv_path, DECODING_CSV_HEADER, decoding_csv)

    summary = {
        "schema_version": 1,
        "tier": tier_name,
        "workload_contract": {
            "midswap_sampling_distances": tier_cfg["sampling_distances"],
            "midswap_sampling_shots": tier_cfg["sampling_shots"],
            "midswap_decoding_cases": [
                {"distance": d, "rounds": r, "loss_probability": p}
                for d, r, p in tier_cfg["decoding_cases"]
            ],
            "midswap_decoding_shots": tier_cfg["decoding_shots"],
            "dual_rail_profiles": ["paper", "erasure-stress"],
            "dual_rail_eval_shots": tier_cfg["dual_rail_eval_shots"],
        },
        "sampling_overhead": sampling_rows,
        "midswap_decoding": midswap_decoding,
        "dual_rail_delayed_erasure": dual_rail,
        "sampling_overhead_table": sampling_csv,
        "decoding_comparison_table": decoding_csv,
    }
    summary_json_path = output_dir / "summary.json"
    summary_json_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    png_path = output_dir / "atom_loss_erasure_track.png"
    render_plot(sampling_rows, midswap_decoding, dual_rail, png_path)

    commands = [
        (
            f"python3 -m benchmarks.atom_loss.erasure_track run "
            f"--tier {tier_name} --output-dir {_repo_relative(output_dir)}"
        )
    ]

    artifact_paths = [sampling_csv_path, decoding_csv_path, summary_json_path, png_path]
    prelim = build_provenance_record(
        tier_name=tier_name,
        tier_cfg=tier_cfg,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    summary_md_path = output_dir / "summary.md"
    summary_md_path.write_text(
        render_summary_markdown(summary, prelim["provenance"], tier_name),
        encoding="utf-8",
    )
    artifact_paths.append(summary_md_path)

    final_record = build_provenance_record(
        tier_name=tier_name,
        tier_cfg=tier_cfg,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    provenance_path = output_dir / "provenance.json"
    provenance_path.write_text(json.dumps(final_record, indent=2) + "\n", encoding="utf-8")
    return provenance_path


def verify_erasure_track(
    bundle_dir: Path, *, repo_root: Path = REPO_ROOT
) -> list[str]:
    errors: list[str] = []
    provenance_path = bundle_dir / "provenance.json"
    if not provenance_path.is_file():
        return [f"missing provenance.json in {bundle_dir}"]

    try:
        payload = json.loads(provenance_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [f"invalid provenance.json: {exc.msg}"]

    provenance = payload.get("provenance")
    if not isinstance(provenance, dict):
        return ["provenance.json missing provenance object"]

    if provenance.get("schema_version") != PROVENANCE_SCHEMA_VERSION:
        errors.append(f"provenance.schema_version must be {PROVENANCE_SCHEMA_VERSION}")

    for field in PROVENANCE_REQUIRED_FIELDS:
        if field == "schema_version":
            continue
        if field not in provenance:
            errors.append(f"provenance missing required field {field}")
            continue
        entry = provenance[field]
        if not isinstance(entry, dict) or entry.get("status") != "recorded":
            errors.append(
                f"provenance.{field} must have status='recorded', got {entry!r}"
            )
            continue
        if "value" not in entry or entry["value"] in (None, ""):
            errors.append(f"provenance.{field} recorded entry must have non-empty value")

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
            candidate = repo_root / rel_path
            if not candidate.is_file():
                candidate = bundle_dir / Path(rel_path).name
            if not candidate.is_file():
                errors.append(f"missing artifact file: {rel_path}")
                continue
            actual = sha256_file(candidate)
            if actual != digest_entry["sha256"]:
                errors.append(
                    f"sha256 mismatch for {rel_path}: expected {digest_entry['sha256']}, got {actual}"
                )

    summary_path = bundle_dir / "summary.json"
    if not summary_path.is_file():
        errors.append(f"missing summary.json in {bundle_dir}")
        return errors

    summary = json.loads(summary_path.read_text(encoding="utf-8"))
    tier = summary.get("tier")
    if tier not in TRACK_TIERS:
        errors.append(f"unknown tier in summary.json: {tier!r}")
        return errors

    # Verify workload contract against declared tier
    expected_cfg = TRACK_TIERS[tier]
    contract = summary.get("workload_contract", {})
    if contract.get("midswap_sampling_distances") != expected_cfg["sampling_distances"]:
        errors.append("workload contract mismatch: midswap_sampling_distances")
    if contract.get("midswap_decoding_shots") != expected_cfg["decoding_shots"]:
        errors.append("workload contract mismatch: midswap_decoding_shots")
    if contract.get("dual_rail_profiles") != ["paper", "erasure-stress"]:
        errors.append("workload contract mismatch: dual_rail_profiles")

    # Verify Mid-SWAP decoding integrity and reject erasure-stripped outputs
    midswap_cases = summary.get("midswap_decoding", [])
    if len(midswap_cases) != len(expected_cfg["decoding_cases"]):
        errors.append("midswap_decoding case count does not match workload contract")
    for case in midswap_cases:
        decoders = case.get("decoders", {})
        required_decoders = {
            "envelope-matching",
            "envelope-matching-offline",
            "pymatching-envelope",
            "pymatching-fixed",
        }
        if not required_decoders.issubset(decoders):
            errors.append(f"missing required Mid-SWAP decoders in case d={case.get('distance')}")
            continue
        native = decoders["envelope-matching"]
        offline = decoders["envelope-matching-offline"]
        py_env = decoders["pymatching-envelope"]
        py_fix = decoders["pymatching-fixed"]
        for name, entry in (
            ("envelope-matching", native),
            ("envelope-matching-offline", offline),
            ("pymatching-envelope", py_env),
            ("pymatching-fixed", py_fix),
        ):
            if entry.get("status") != "ok":
                errors.append(f"decoder {name} did not succeed")
                continue
            shots = entry.get("shots", 0)
            errs = entry.get("errors", -1)
            if shots != expected_cfg["decoding_shots"] or not (0 <= errs <= shots):
                errors.append(f"invalid shot/error counts for {name}")
            if not math.isclose(entry.get("logical_error_rate", -1.0), errs / shots, rel_tol=1e-12):
                errors.append(f"LER mismatch for {name}")
            if entry.get("wilson_95") != wilson(errs, shots):
                errors.append(f"Wilson interval mismatch for {name}")
        if native.get("prediction_sha256") != offline.get("prediction_sha256"):
            errors.append("offline and streaming native predictions disagree")
        # Paired discordance consistency check
        for py_name, py_entry in (("pymatching-envelope", py_env), ("pymatching-fixed", py_entry if False else py_fix)):
            a = py_entry.get("paired_native_only_wrong")
            b = py_entry.get("paired_python_only_wrong")
            dis = py_entry.get("disagreements_with_native")
            if None in (a, b, dis):
                errors.append(f"missing paired discordance counts for {py_name}")
            else:
                if py_entry["errors"] - native["errors"] != b - a:
                    errors.append(f"paired discordance arithmetic mismatch for {py_name}")
                if a + b != dis:
                    errors.append(f"disagreements_with_native mismatch for {py_name}")
        # Reject erasure-stripped native decoder (if loss_patterns > 1 and native matches fixed-weight exactly when fixed-weight has errors and high loss)
        if (
            case.get("loss_probability", 0.0) >= 0.01
            and py_fix.get("errors", 0) > 0
            and native.get("prediction_sha256") == py_fix.get("prediction_sha256")
            and py_fix.get("disagreements_with_native", 0) == 0
        ):
            errors.append(
                f"erasure-stripped decoder detected at d={case.get('distance')} p={case.get('loss_probability')}: "
                "conditioned native predictions are identical to erasure-unaware baseline"
            )

    # Verify dual-rail delayed-erasure section
    dual_rail = summary.get("dual_rail_delayed_erasure", {})
    profiles = dual_rail.get("profiles", [])
    if [p.get("profile") for p in profiles] != ["paper", "erasure-stress"]:
        errors.append("dual_rail_delayed_erasure must include paper and erasure-stress profiles")
    for prof in profiles:
        dec = prof.get("decoding", {})
        if dec.get("flagged_shots", 0) <= 0:
            errors.append(f"dual-rail profile {prof.get('profile')} has zero flagged erasure shots")
        cond = dec.get("conditioned", {})
        uncond = dec.get("unconditioned", {})
        if cond.get("shots") != expected_cfg["dual_rail_eval_shots"] or uncond.get("shots") != expected_cfg["dual_rail_eval_shots"]:
            errors.append(f"dual-rail profile {prof.get('profile')} shot count mismatch")
        if dec.get("conditioned_only_correct", 0) - dec.get("blind_only_correct", 0) != uncond.get("errors", 0) - cond.get("errors", 0):
            errors.append(f"dual-rail paired discordance mismatch in {prof.get('profile')}")

    # Verify CSV tables match summary.json exactly
    expected_sampling_csv, expected_decoding_csv = _build_csv_tables(
        summary["sampling_overhead"],
        summary["midswap_decoding"],
        summary["dual_rail_delayed_erasure"],
    )
    for csv_name, expected_header, expected_rows in (
        ("sampling_overhead.csv", SAMPLING_CSV_HEADER, expected_sampling_csv),
        ("decoding_comparison.csv", DECODING_CSV_HEADER, expected_decoding_csv),
    ):
        csv_path = bundle_dir / csv_name
        if not csv_path.is_file():
            errors.append(f"missing {csv_name}")
            continue
        with csv_path.open(encoding="utf-8") as handle:
            reader = csv.DictReader(handle)
            actual_rows = list(reader)
            if reader.fieldnames != expected_header:
                errors.append(f"{csv_name} header mismatch")
            normalized_expected = [{k: str(v) for k, v in row.items()} for row in expected_rows]
            if actual_rows != normalized_expected:
                errors.append(f"{csv_name} contents differ from summary.json")

    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Run or verify the atom-loss and delayed-erasure benchmark track."
    )
    sub = parser.add_subparsers(dest="command", required=True)

    run_p = sub.add_parser("run", help="Run the benchmark track and emit provenance.")
    run_p.add_argument("--tier", choices=sorted(TRACK_TIERS), default="smoke")
    run_p.add_argument(
        "--output-dir",
        type=Path,
        default=Path("benchmarks/atom_loss/results/erasure-track"),
    )

    verify_p = sub.add_parser("verify", help="Verify an erasure-track bundle.")
    verify_p.add_argument(
        "--dir",
        type=Path,
        default=Path("benchmarks/atom_loss/results/erasure-track"),
    )

    args = parser.parse_args(argv)
    if args.command == "run":
        prov_path = run_erasure_track(tier_name=args.tier, output_dir=args.output_dir)
        errors = verify_erasure_track(args.output_dir)
        if errors:
            for err in errors:
                print(f"error: {err}", file=sys.stderr)
            return 1
        print(f"PASS: wrote and verified {prov_path}")
        return 0

    errors = verify_erasure_track(args.dir)
    if errors:
        for err in errors:
            print(f"error: {err}", file=sys.stderr)
        return 1
    print(f"PASS: verified atom-loss erasure track in {args.dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
