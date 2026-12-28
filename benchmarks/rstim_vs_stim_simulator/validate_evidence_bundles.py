from __future__ import annotations

import argparse
import hashlib
import json
import sys
import tomllib
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from benchmarks.rstim_vs_stim_simulator.portable_provenance import (
    SCHEMA_VERSION,
    load_catalog,
    validate_catalog,
)

PROVENANCE_V1_REQUIRED_KEYS = (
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


def _sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _load_json_object(path: Path, label: str, errors: list[str]) -> dict[str, Any] | None:
    if not path.is_file():
        errors.append(f"missing {label}: {path.name}")
        return None
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        errors.append(f"invalid {label} JSON: {error}")
        return None
    if not isinstance(data, dict):
        errors.append(f"{label} must be a JSON object")
        return None
    return data


def validate_matrix_bundle(bundle_dir: Path, *, repo_root: Path = REPO_ROOT) -> list[str]:
    errors: list[str] = []
    bundle_dir = bundle_dir.resolve()
    if not bundle_dir.is_dir():
        return [f"bundle directory does not exist: {bundle_dir}"]

    summary = _load_json_object(bundle_dir / "summary.json", "summary", errors)
    provenance = _load_json_object(bundle_dir / "provenance.json", "provenance", errors)
    artifact_hashes = _load_json_object(bundle_dir / "artifact-sha256.json", "artifact-sha256", errors)

    if summary is not None:
        rows = summary.get("rows")
        if not isinstance(rows, list) or not rows:
            errors.append('summary field "rows" must be a non-empty list')
        else:
            for idx, row in enumerate(rows):
                if not isinstance(row, dict):
                    errors.append(f"summary rows[{idx}] must be an object")
                    continue
                case_id = str(row.get("case_id", f"rows[{idx}]"))
                variant = str(row.get("variant", "unknown"))
                rate = row.get("median_shots_per_second")
                if not isinstance(rate, (int, float)) or isinstance(rate, bool) or rate <= 0:
                    errors.append(
                        f"{case_id}/{variant}: median_shots_per_second must be positive, got {rate!r}"
                    )
                fixture_rel = row.get("fixture_path")
                expected_hash = row.get("fixture_sha256")
                if not isinstance(fixture_rel, str) or not fixture_rel:
                    errors.append(f"{case_id}/{variant}: missing fixture_path")
                elif not isinstance(expected_hash, str) or len(expected_hash) != 64:
                    errors.append(f"{case_id}/{variant}: missing or invalid fixture_sha256")
                else:
                    fixture_file = (repo_root / fixture_rel).resolve()
                    if not fixture_file.is_file():
                        errors.append(f"{case_id}/{variant}: fixture file does not exist: {fixture_rel}")
                    else:
                        actual_hash = _sha256_file(fixture_file)
                        if actual_hash != expected_hash:
                            errors.append(
                                f"{case_id}/{variant}: fixture_sha256 mismatch for {fixture_rel} "
                                f"(expected {expected_hash}, actual {actual_hash})"
                            )

    if provenance is not None:
        if provenance.get("schema_version") != 1:
            errors.append(f"provenance schema_version must be 1, got {provenance.get('schema_version')!r}")
        for key in PROVENANCE_V1_REQUIRED_KEYS:
            if key == "schema_version":
                continue
            if key not in provenance:
                errors.append(f"missing required provenance field: {key}")
                continue
            entry = provenance[key]
            if not isinstance(entry, dict):
                errors.append(f"provenance field {key} must be an object")
                continue
            status = entry.get("status")
            if status == "not_recorded":
                errors.append(f"provenance field {key} must be recorded (not_recorded is disallowed)")
                continue
            if status != "recorded":
                errors.append(f"provenance field {key} has invalid status: {status!r}")
                continue
            if "value" not in entry or entry["value"] is None or entry["value"] == "":
                errors.append(f"provenance field {key} has empty recorded value")

        dep_entry = provenance.get("dependency_versions")
        if isinstance(dep_entry, dict) and dep_entry.get("status") == "recorded":
            dep_val = dep_entry.get("value")
            if not isinstance(dep_val, dict) or not dep_val.get("stim_version"):
                errors.append("missing required provenance field: stim_version")

        prov_hashes_entry = provenance.get("artifact_hashes")
        if isinstance(prov_hashes_entry, dict) and prov_hashes_entry.get("status") == "recorded":
            prov_hashes = prov_hashes_entry.get("value")
            if not isinstance(prov_hashes, dict) or not prov_hashes:
                errors.append("provenance artifact_hashes must be a non-empty object")
            else:
                for filename, meta in prov_hashes.items():
                    target = bundle_dir / filename
                    expected = meta.get("sha256") if isinstance(meta, dict) else None
                    if not target.is_file():
                        errors.append(f"provenance artifact_hashes references missing file: {filename}")
                    elif not isinstance(expected, str) or _sha256_file(target) != expected:
                        errors.append(f"provenance artifact_hashes sha256 mismatch for {filename}")

    if artifact_hashes is not None:
        for filename, expected in artifact_hashes.items():
            target = bundle_dir / filename
            if not target.is_file():
                errors.append(f"artifact-sha256 references missing file: {filename}")
            elif not isinstance(expected, str) or _sha256_file(target) != expected:
                errors.append(f"artifact-sha256 mismatch for {filename}")

    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate portable rstim-vs-Stim evidence bundles.")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--catalog", type=Path)
    group.add_argument("--bundle", type=Path)
    args = parser.parse_args(argv)
    if args.bundle is not None:
        errors = validate_matrix_bundle(args.bundle)
        if errors:
            for error in errors:
                print(f"{args.bundle}: {error}", file=sys.stderr)
            return 1
        summary = json.loads((args.bundle / "summary.json").read_text(encoding="utf-8"))
        print(
            f"PASS compiled-steady matrix bundle rows={len(summary['rows'])} "
            "provenance_recorded=13 not_recorded=0"
        )
        return 0

    try:
        catalog = load_catalog(args.catalog)
    except (OSError, tomllib.TOMLDecodeError, ValueError) as error:
        print(f"{args.catalog}: {error}", file=sys.stderr)
        return 1
    errors = validate_catalog(catalog, args.catalog)
    if errors:
        for error in errors:
            print(f"{args.catalog}: {error}", file=sys.stderr)
        return 1
    print(f"PASS portable evidence catalog bundles={len(catalog['bundles'])} schema={SCHEMA_VERSION}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
