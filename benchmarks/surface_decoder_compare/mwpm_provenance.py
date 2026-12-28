"""Surface-code MWPM benchmark (rmatching vs PyMatching) with canonical provenance."""

from __future__ import annotations

import argparse
import csv
import hashlib
import importlib.metadata
import json
import math
import platform
import subprocess
import sys
import tomllib
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

from scipy.stats import fisher_exact

from .cases import materialize_case_bundle
from .drivers.pymatching_driver import PymatchingDriver
from .drivers.rust_bridge import RustBridgeDriver
from .run_compare import write_results
from .schema import CaseSpec, DEFAULT_BATCH_SIZE, ResultRow, TierConfig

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

MWPM_TIERS: dict[str, tuple[TierConfig, tuple[int, ...], tuple[float, ...], Path]] = {
    "smoke": (
        TierConfig(name="smoke", max_shots=2_000, max_errors=20),
        (3,),
        (0.002, 0.005, 0.010),
        REPO_ROOT / "benchmarks/surface_decoder/spec.toml",
    ),
    "full": (
        TierConfig(name="full", max_shots=10_000, max_errors=200),
        (3, 5, 7),
        (0.002, 0.005, 0.010),
        REPO_ROOT / "benchmarks/surface_decoder/full.toml",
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


def summarize_mwpm_rows(rows: list[ResultRow]) -> dict[str, Any]:
    by_case: dict[tuple[int, int, float], dict[str, ResultRow]] = {}
    for row in rows:
        key = (row.distance, row.rounds, row.p)
        by_case.setdefault(key, {})[row.decoder] = row

    cases: list[dict[str, Any]] = []
    for (distance, rounds, p), pair in sorted(by_case.items()):
        rm = pair.get("rmatching")
        pm = pair.get("pymatching")
        if rm is None or pm is None:
            raise ValueError(
                f"Missing paired MWPM rows for d={distance}, r={rounds}, p={p}"
            )
        if rm.status != "ok" or pm.status != "ok":
            raise ValueError(
                f"Non-ok MWPM row for d={distance}, r={rounds}, p={p}: "
                f"rmatching={rm.status}, pymatching={pm.status}"
            )

        rm_sps = (1e6 / rm.decode_us_per_shot) if rm.decode_us_per_shot > 0 else 0.0
        pm_sps = (1e6 / pm.decode_us_per_shot) if pm.decode_us_per_shot > 0 else 0.0
        table = [
            [rm.logical_errors, max(0, rm.shots_used - rm.logical_errors)],
            [pm.logical_errors, max(0, pm.shots_used - pm.logical_errors)],
        ]
        _, p_value = fisher_exact(table)
        ler_consistent = bool(
            (rm.logical_errors == 0 and pm.logical_errors == 0) or p_value >= 0.01
        )
        latency_ratio = (
            rm.decode_us_per_shot / pm.decode_us_per_shot
            if pm.decode_us_per_shot > 0
            else 0.0
        )

        cases.append(
            {
                "distance": distance,
                "rounds": rounds,
                "p": p,
                "seed": rm.seed,
                "num_dets": rm.num_dets,
                "num_obs": rm.num_obs,
                "rmatching": {
                    "backend": rm.backend,
                    "shots_used": rm.shots_used,
                    "logical_errors": rm.logical_errors,
                    "logical_error_rate": rm.logical_error_rate,
                    "wilson_95": wilson_interval(rm.logical_errors, rm.shots_used),
                    "compile_us": rm.compile_us,
                    "total_decode_us": rm.total_decode_us,
                    "decode_us_per_shot": rm.decode_us_per_shot,
                    "shots_per_second": rm_sps,
                },
                "pymatching": {
                    "backend": pm.backend,
                    "shots_used": pm.shots_used,
                    "logical_errors": pm.logical_errors,
                    "logical_error_rate": pm.logical_error_rate,
                    "wilson_95": wilson_interval(pm.logical_errors, pm.shots_used),
                    "compile_us": pm.compile_us,
                    "total_decode_us": pm.total_decode_us,
                    "decode_us_per_shot": pm.decode_us_per_shot,
                    "shots_per_second": pm_sps,
                },
                "comparison": {
                    "ler_diff_rmatching_minus_pymatching": (
                        rm.logical_error_rate - pm.logical_error_rate
                    ),
                    "ler_fisher_p_value": float(p_value),
                    "ler_consistent": ler_consistent,
                    "rmatching_vs_pymatching_latency_ratio": latency_ratio,
                },
            }
        )

    all_consistent = all(case["comparison"]["ler_consistent"] for case in cases)
    return {
        "schema_version": 1,
        "workload": "surface_code:rotated_memory_x",
        "decoders": ["rmatching", "pymatching"],
        "case_count": len(cases),
        "all_ler_consistent": all_consistent,
        "cases": cases,
    }


def render_summary_markdown(
    summary: dict[str, Any], provenance: dict[str, Any], tier_name: str
) -> str:
    lines = [
        f"# Surface-Code MWPM Decoder Comparison ({tier_name})",
        "",
        "Paired `rmatching` (Rust) versus `PyMatching` (Python/C++) comparison on identical",
        "Stim-generated rotated surface-code memory-X `.dem` and bit-packed syndrome streams.",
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
        "## Speed and Logical Error Rate Summary",
        "",
        "| d | r | p | rmatching LER | PyMatching LER | Fisher p | rmatching us/shot | rmatching shots/s | PyMatching us/shot | PyMatching shots/s |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for case in summary["cases"]:
        rm = case["rmatching"]
        pm = case["pymatching"]
        cmp = case["comparison"]
        lines.append(
            f"| {case['distance']} | {case['rounds']} | {case['p']:.3f} | "
            f"{rm['logical_error_rate']:.5f} ({rm['logical_errors']}/{rm['shots_used']}) | "
            f"{pm['logical_error_rate']:.5f} ({pm['logical_errors']}/{pm['shots_used']}) | "
            f"{cmp['ler_fisher_p_value']:.4f} | "
            f"{rm['decode_us_per_shot']:.3f} | {rm['shots_per_second']:,.0f} | "
            f"{pm['decode_us_per_shot']:.3f} | {pm['shots_per_second']:,.0f} |"
        )
    lines.extend(
        [
            "",
            "## Statistical Agreement",
            "",
            f"- All paired cases pass Fisher exact consistency (`p >= 0.01` or both zero errors): "
            f"`{summary['all_ler_consistent']}`.",
            "",
            "## Claims Limit",
            "",
            "Recorded metrics apply only to the stated rotated surface-code memory-X circuits,",
            "shot/error budgets, seed policy, and hardware/software environment captured in `provenance.json`.",
            "",
        ]
    )
    return "\n".join(lines)


def build_provenance_record(
    *,
    tier_name: str,
    tier: TierConfig,
    distances: tuple[int, ...],
    p_values: tuple[float, ...],
    seed: int,
    batch_size: int,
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
                "sinter": _package_version("sinter"),
                "numpy": _package_version("numpy"),
                "scipy": _package_version("scipy"),
                "rmatching": _crate_version("rmatching"),
                "rsinter": _crate_version("rsinter"),
                "rstim": _crate_version("rstim"),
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
                "sampler_seed": seed,
                "case_seed_formula": "seed + distance * 10000 + int(p * 1000000)",
                "shared_shot_pool": True,
            },
        },
        "build_profile": {
            "status": "recorded",
            "value": {
                "profile": "release",
                "bridge_binary": "target/release/surface_decoder_compare_bridge",
                "plotter_binary": "target/release/rsinter",
            },
        },
        "shots_or_error_budget": {
            "status": "recorded",
            "value": {
                "tier": tier_name,
                "shots_budget": tier.max_shots,
                "errors_budget": tier.max_errors,
                "batch_size": batch_size,
                "distances": list(distances),
                "p_values": list(p_values),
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
        suffix = path.suffix.lower()
        kind = {
            ".csv": "csv",
            ".png": "image",
            ".json": "summary",
            ".md": "report",
        }.get(suffix, "artifact")
        artifacts_meta.append({"path": rel, "kind": kind, "checked": True})

    return {
        "schema_version": 1,
        "family_id": "surface-decoder-comparison",
        "site_evidence_item": {
            "id": f"surface-decoder-mwpm-{tier_name}",
            "title": f"Refreshed surface-code MWPM comparison ({tier_name})",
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
                "docs/showcases/benchmark-evidence.md",
                "benchmarks/surface_decoder_compare/README.md",
                _repo_relative(artifact_paths[0].parent / "provenance.json", repo_root),
            ],
            "claims_limit": (
                "Checked MWPM comparison artifacts document rmatching versus PyMatching on "
                "identical rotated surface-code memory-X syndrome streams in the recorded environment only."
            ),
            "caveats": [
                "Timing reflects decode-only wall time for the recorded release binary and PyMatching wheel on one machine.",
                "Logical error rates are paired on identical sampled syndrome batches and checked with Fisher exact tests.",
            ],
        },
        "provenance": provenance,
    }


def _plot_csv(spec_path: Path, csv_path: Path, png_path: Path) -> None:
    rsinter_bin = REPO_ROOT / "target/release/rsinter"
    if rsinter_bin.is_file():
        cmd = [
            str(rsinter_bin),
            "bench",
            "plot-surface-compare-csv",
            "--spec",
            str(spec_path),
            "--input",
            str(csv_path),
            "--out",
            str(png_path),
        ]
    else:
        cmd = [
            "cargo",
            "run",
            "--release",
            "--locked",
            "-p",
            "rsinter",
            "--features",
            "full",
            "--bin",
            "rsinter",
            "--",
            "bench",
            "plot-surface-compare-csv",
            "--spec",
            str(spec_path),
            "--input",
            str(csv_path),
            "--out",
            str(png_path),
        ]
    subprocess.run(cmd, cwd=REPO_ROOT, check=True)


def run_mwpm_benchmark(
    *,
    tier_name: str,
    output_dir: Path,
    seed: int = 12345,
    batch_size: int = DEFAULT_BATCH_SIZE,
    skip_plot: bool = False,
) -> Path:
    tier, distances, p_values, spec_path = MWPM_TIERS[tier_name]
    output_dir.mkdir(parents=True, exist_ok=True)
    case_specs = [
        CaseSpec(distance=distance, rounds=distance, p=p)
        for distance in distances
        for p in p_values
    ]
    drivers = {
        "rmatching": RustBridgeDriver("rmatching"),
        "pymatching": PymatchingDriver(),
    }

    scratch_root = output_dir / "_cases_tmp"
    rows: list[ResultRow] = []
    for spec in case_specs:
        bundle = materialize_case_bundle(scratch_root, spec, tier, seed)
        for driver in drivers.values():
            print(
                f"[mwpm-{tier_name}] case={spec.slug} decoder={driver.name}",
                flush=True,
            )
            rows.append(driver.run_case(bundle, batch_size=batch_size))

    # Remove temporary sampled streams after decoding so checked-in directory stays lean.
    import shutil

    shutil.rmtree(scratch_root, ignore_errors=True)

    csv_path = output_dir / "results.csv"
    write_results(rows, csv_path)

    summary = summarize_mwpm_rows(rows)
    summary_json_path = output_dir / "summary.json"
    summary_json_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    artifact_paths = [csv_path, summary_json_path]
    png_path = output_dir / "surface_decoder_mwpm_compare.png"
    if not skip_plot:
        _plot_csv(spec_path, csv_path, png_path)
        artifact_paths.append(png_path)

    commands = [
        (
            f"python3 -m benchmarks.surface_decoder_compare.mwpm_provenance run "
            f"--tier {tier_name} --output-dir {_repo_relative(output_dir)} --seed {seed}"
        )
    ]

    # Build preliminary provenance to render summary.md, then recompute with summary.md hash.
    prelim = build_provenance_record(
        tier_name=tier_name,
        tier=tier,
        distances=distances,
        p_values=p_values,
        seed=seed,
        batch_size=batch_size,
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
        tier=tier,
        distances=distances,
        p_values=p_values,
        seed=seed,
        batch_size=batch_size,
        commands=commands,
        artifact_paths=artifact_paths,
    )
    provenance_path = output_dir / "provenance.json"
    provenance_path.write_text(
        json.dumps(final_record, indent=2) + "\n", encoding="utf-8"
    )
    return provenance_path


def verify_mwpm_bundle(
    bundle_dir: Path, *, repo_root: Path = REPO_ROOT
) -> list[str]:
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
        errors.append(
            f"provenance.schema_version must be {PROVENANCE_SCHEMA_VERSION}"
        )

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

    csv_path = bundle_dir / "results.csv"
    if not csv_path.is_file():
        errors.append(f"missing results.csv in {bundle_dir}")
    else:
        with csv_path.open(encoding="utf-8") as handle:
            rows = list(csv.DictReader(handle))
        if not rows:
            errors.append("results.csv has no rows")
        else:
            decoders = {row["decoder"] for row in rows}
            if not {"rmatching", "pymatching"}.issubset(decoders):
                errors.append(
                    f"results.csv must contain both rmatching and pymatching, found {sorted(decoders)}"
                )
            for row in rows:
                if row.get("status") != "ok":
                    errors.append(
                        f"non-ok row in results.csv: decoder={row.get('decoder')} status={row.get('status')}"
                    )

    summary_path = bundle_dir / "summary.json"
    if not summary_path.is_file():
        errors.append(f"missing summary.json in {bundle_dir}")
    else:
        summary = json.loads(summary_path.read_text(encoding="utf-8"))
        if not summary.get("all_ler_consistent"):
            errors.append("summary.json reports LER inconsistency between rmatching and pymatching")

    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Run or verify the surface-code MWPM comparison with canonical provenance."
    )
    sub = parser.add_subparsers(dest="command", required=True)

    run_p = sub.add_parser("run", help="Run the MWPM comparison and emit provenance.")
    run_p.add_argument("--tier", choices=sorted(MWPM_TIERS), default="smoke")
    run_p.add_argument(
        "--output-dir",
        type=Path,
        default=Path("benchmarks/surface_decoder_compare/results/mwpm-smoke"),
    )
    run_p.add_argument("--seed", type=int, default=12345)
    run_p.add_argument("--batch-size", type=int, default=DEFAULT_BATCH_SIZE)
    run_p.add_argument("--skip-plot", action="store_true")

    verify_p = sub.add_parser("verify", help="Verify an MWPM provenance bundle.")
    verify_p.add_argument("--dir", type=Path, required=True)

    args = parser.parse_args(argv)
    if args.command == "run":
        provenance_path = run_mwpm_benchmark(
            tier_name=args.tier,
            output_dir=args.output_dir,
            seed=args.seed,
            batch_size=args.batch_size,
            skip_plot=args.skip_plot,
        )
        errors = verify_mwpm_bundle(args.output_dir)
        if errors:
            for err in errors:
                print(f"error: {err}", file=sys.stderr)
            return 1
        print(f"PASS: wrote and verified {provenance_path}")
        return 0

    errors = verify_mwpm_bundle(args.dir)
    if errors:
        for err in errors:
            print(f"error: {err}", file=sys.stderr)
        return 1
    print(f"PASS: verified MWPM bundle in {args.dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
