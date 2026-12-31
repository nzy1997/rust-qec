#!/usr/bin/env python3
"""Validate the benchmark site manifest and checked-artifact policy."""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any


ALLOWED_STATUSES = {"existing", "partial", "future", "local-only"}
REQUIRED_FAMILY_IDS = {
    "surface-decoder-comparison",
    "bb-circuit-bposd-comparison",
    "qec-code-random-window",
    "rstim-vs-stim-simulator",
    "internal-regression-evidence",
}
OPTIONAL_FAMILY_IDS = {
    "atom-loss-erasure-track",
    "rsinter-vs-sinter",
}
FAMILY_REQUIRED_FIELDS = {"id", "title", "status", "source_docs", "claims_limit", "evidence_items"}
ITEM_REQUIRED_FIELDS = {
    "id",
    "title",
    "status",
    "tier",
    "artifacts",
    "commands",
    "provenance_requirements",
    "provenance_sources",
    "claims_limit",
}
CHECKED_ARTIFACT_REFERENCE_RE = re.compile(
    r"benchmarks/(?:surface_decoder_compare|bb_circuit_bposd_compare)/results/full/[A-Za-z0-9._/-]+"
    r"|benchmarks/rstim_vs_stim_simulator/(?:results/(?:full|distributions|release|release-repetition-sample|release-surface-detect|release-dem-sample|compiled-steady-release)/[A-Za-z0-9._/-]+|cases\.full\.toml|fixtures/[A-Za-z0-9._/-]+\.stim)"
)
SHA256_RE = re.compile(r"^[0-9a-f]{64}$")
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
RSTIM_VS_STIM_FAMILY_ID = "rstim-vs-stim-simulator"
RSTIM_VS_STIM_REQUIRED_ARTIFACTS = {
    "benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json": "speed-summary",
    "benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md": "speed-report",
    "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json": "correctness-summary",
    "benchmarks/rstim_vs_stim_simulator/results/distributions/summary.json": "correctness-summary",
    "benchmarks/rstim_vs_stim_simulator/results/distributions/expanded-correctness.json": "correctness-summary",
    "benchmarks/rstim_vs_stim_simulator/results/distributions/report.md": "correctness-report",
    "benchmarks/rstim_vs_stim_simulator/results/release/summary.json": "speed-summary",
    "benchmarks/rstim_vs_stim_simulator/results/release/report.md": "speed-report",
    "benchmarks/rstim_vs_stim_simulator/results/release/environment.json": "environment",
    "benchmarks/rstim_vs_stim_simulator/results/release-repetition-sample/summary.json": "speed-summary",
    "benchmarks/rstim_vs_stim_simulator/results/release-repetition-sample/report.md": "speed-report",
    "benchmarks/rstim_vs_stim_simulator/results/release-repetition-sample/environment.json": "environment",
    "benchmarks/rstim_vs_stim_simulator/results/release-surface-detect/summary.json": "speed-summary",
    "benchmarks/rstim_vs_stim_simulator/results/release-surface-detect/report.md": "speed-report",
    "benchmarks/rstim_vs_stim_simulator/results/release-surface-detect/environment.json": "environment",
    "benchmarks/rstim_vs_stim_simulator/results/release-dem-sample/raw.jsonl": "speed-raw",
    "benchmarks/rstim_vs_stim_simulator/results/release-dem-sample/summary.json": "speed-summary",
    "benchmarks/rstim_vs_stim_simulator/results/release-dem-sample/report.md": "speed-report",
    "benchmarks/rstim_vs_stim_simulator/results/release-dem-sample/environment.json": "environment",
    "benchmarks/rstim_vs_stim_simulator/cases.full.toml": "fixture-manifest",
    "benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim": "stim-fixture",
    "docs/showcases/rstim-vs-stim-simulator.md": "showcase",
}
RSTIM_VS_STIM_OPTIONAL_ARTIFACTS = {
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/raw.jsonl": "speed-raw",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/summary.json": "speed-summary",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/report.md": "speed-report",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/environment.json": "environment",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-release/artifact-sha256.json": "artifact-hashes",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/summary.json": "json",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/report.md": "markdown",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/environment.json": "json",
    "benchmarks/rstim_vs_stim_simulator/results/compiled-steady-matrix-release/provenance.json": "json",
    "benchmarks/rstim_vs_stim_simulator/results/dem-extract-release/results.csv": "csv",
    "benchmarks/rstim_vs_stim_simulator/results/dem-extract-release/summary.json": "json",
    "benchmarks/rstim_vs_stim_simulator/results/dem-extract-release/report.md": "markdown",
}
RSTIM_VS_STIM_REQUIRED_PROVENANCE_REQUIREMENTS = (
    "OS",
    "CPU model",
    "Rust version",
    "Python version",
    "dependency versions",
    "Stim version",
    "external repository commits",
    "command line",
    "seeds",
    "build profile",
    "shot counts",
    "date",
)
RSTIM_VS_STIM_REQUIRED_SEED_POLICY_FIELDS = {
    "correctness_seeds",
    "speed_rstim_variants_seed",
    "speed_stim_cli_seed_policy",
}
BROAD_RSTIM_VS_STIM_CLAIM_RE = re.compile(
    r"(?:`?rstim`?\s+is\s+faster\s+than\s+`?stim`?"
    r"|`?rstim`?\s+beats\s+`?stim`?"
    r"|full\s+`?stim`?\s+parity)",
    re.IGNORECASE,
)


def find_broad_rstim_vs_stim_claim(value: Any) -> str | None:
    if isinstance(value, str):
        match = BROAD_RSTIM_VS_STIM_CLAIM_RE.search(value)
        return match.group(0) if match else None
    if isinstance(value, dict):
        for child in value.values():
            match = find_broad_rstim_vs_stim_claim(child)
            if match is not None:
                return match
    if isinstance(value, list):
        for child in value:
            match = find_broad_rstim_vs_stim_claim(child)
            if match is not None:
                return match
    return None


def git_ok(repo_root: Path, args: list[str]) -> bool:
    result = subprocess.run(
        ["git", *args],
        cwd=repo_root,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )
    return result.returncode == 0


def path_is_tracked(repo_root: Path, relative: str) -> bool:
    return git_ok(repo_root, ["ls-files", "--error-unmatch", "--", relative])


def path_is_ignored(repo_root: Path, relative: str) -> bool:
    return git_ok(repo_root, ["check-ignore", "--no-index", "-q", "--", relative])


def load_json(path: Path) -> Any:
    with path.open(encoding="utf-8") as handle:
        return json.load(handle)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def add_error(errors: list[str], scope: str, message: str) -> None:
    errors.append(f"{scope}: {message}")


def is_non_empty_string(value: Any) -> bool:
    return isinstance(value, str) and bool(value)


def validate_non_empty_string(scope: str, field: str, value: Any, errors: list[str]) -> str | None:
    if not is_non_empty_string(value):
        add_error(errors, scope, f"{field} must be a non-empty string")
        return None
    return value


def validate_repo_path(repo_root: Path, relative: str, scope: str, label: str, errors: list[str]) -> None:
    candidate = repo_root / relative
    if not candidate.exists():
        add_error(errors, scope, f"{label} {relative} does not exist")
        return
    if path_is_ignored(repo_root, relative):
        add_error(errors, scope, f"{label} {relative} is ignored")
        return
    if not path_is_tracked(repo_root, relative):
        add_error(errors, scope, f"{label} {relative} is not tracked by git")


def iter_checked_artifacts(manifest: dict[str, Any]) -> list[tuple[dict[str, Any], str, str]]:
    artifacts: list[tuple[dict[str, Any], str, str]] = []
    for family in manifest.get("families", []):
        if not isinstance(family, dict):
            continue
        for item in family.get("evidence_items", []):
            if not isinstance(item, dict):
                continue
            item_id = item.get("id", "<missing>")
            for artifact in item.get("artifacts", []):
                if not isinstance(artifact, dict):
                    continue
                if artifact.get("checked") is True and isinstance(artifact.get("path"), str):
                    artifacts.append((item, item_id, artifact["path"]))
    return artifacts


def iter_checked_artifact_paths(manifest: dict[str, Any]) -> list[tuple[str, str]]:
    return [(item_id, artifact_path) for _, item_id, artifact_path in iter_checked_artifacts(manifest)]


def validate_site_paths(repo_root: Path, site_root: Path, manifest: dict[str, Any], errors: list[str]) -> None:
    del repo_root
    for item, item_id, artifact_path in iter_checked_artifacts(manifest):
        copied = site_root / artifact_path
        scope = f"evidence item {item_id}"
        if not copied.is_file():
            add_error(
                errors,
                scope,
                f"checked artifact {artifact_path} was not copied to {site_root}",
            )
            continue

        recorded_digest = recorded_artifact_sha256(item, artifact_path)
        if recorded_digest is None:
            add_error(errors, scope, f"checked artifact {artifact_path} is missing recorded sha256 for site validation")
            continue
        if sha256_file(copied) != recorded_digest:
            add_error(errors, scope, f"copied artifact {artifact_path} sha256 digest does not match recorded hash")


def validate_artifact(repo_root: Path, family_id: str, item_id: str, artifact: dict[str, Any], errors: list[str]) -> None:
    scope = f"evidence item {item_id}"
    missing = [field for field in ("path", "kind", "checked") if field not in artifact]
    if missing:
        add_error(errors, scope, f"artifact missing required field {missing[0]}")
        return

    artifact_path = validate_non_empty_string(scope, "artifact path", artifact["path"], errors)
    validate_non_empty_string(scope, "artifact kind", artifact["kind"], errors)
    if artifact["checked"] is not True:
        add_error(errors, scope, f"artifact {artifact.get('path')} must set checked=True")
        return
    if artifact_path is None:
        return

    validate_repo_path(repo_root, artifact_path, scope, "artifact", errors)


def item_has_checked_artifacts(item: dict[str, Any]) -> bool:
    artifacts = item.get("artifacts")
    if not isinstance(artifacts, list):
        return False
    return any(isinstance(artifact, dict) and artifact.get("checked") is True for artifact in artifacts)


def family_has_checked_artifacts(family: dict[str, Any]) -> bool:
    items = family.get("evidence_items")
    if not isinstance(items, list):
        return False
    return any(isinstance(item, dict) and item_has_checked_artifacts(item) for item in items)


def iter_checked_items(family: dict[str, Any]) -> list[dict[str, Any]]:
    items = family.get("evidence_items")
    if not isinstance(items, list):
        return []
    return [item for item in items if isinstance(item, dict) and item_has_checked_artifacts(item)]


def validate_family_status_policy(scope: str, family: dict[str, Any], errors: list[str]) -> None:
    family_id = family.get("id")
    if family_id != RSTIM_VS_STIM_FAMILY_ID:
        return

    status = family.get("status")
    if status != "partial":
        add_error(
            errors,
            scope,
            f"{RSTIM_VS_STIM_FAMILY_ID} family status must be partial, not {status!r}",
        )
        return

    checked_items = iter_checked_items(family)
    if not checked_items:
        add_error(errors, scope, f"partial {RSTIM_VS_STIM_FAMILY_ID} family must list checked artifacts")
        return

    accepted_artifacts = {**RSTIM_VS_STIM_REQUIRED_ARTIFACTS, **RSTIM_VS_STIM_OPTIONAL_ARTIFACTS}
    found_required_artifacts: dict[str, tuple[str, str, bool]] = {}
    for item in checked_items:
        item_id = item.get("id", "<missing>")
        item_scope = f"evidence item {item_id}"
        artifacts = item.get("artifacts")
        if not isinstance(artifacts, list):
            continue
        for artifact in artifacts:
            if not isinstance(artifact, dict):
                continue
            artifact_path = artifact.get("path")
            if not isinstance(artifact_path, str):
                continue
            if artifact.get("checked") is True and artifact_path not in accepted_artifacts:
                add_error(
                    errors,
                    item_scope,
                    f"checked artifact {artifact_path} is not accepted by rstim-vs-Stim site policy",
                )
                continue
            expected_kind = accepted_artifacts.get(artifact_path)
            if expected_kind is None:
                continue
            artifact_checked = artifact.get("checked") is True
            artifact_kind = artifact.get("kind")
            found_required_artifacts[artifact_path] = (
                item_scope,
                artifact_kind if isinstance(artifact_kind, str) else repr(artifact_kind),
                artifact_checked,
            )
            if not artifact_checked:
                add_error(errors, item_scope, f"required checked artifact {artifact_path} must set checked=True")
            if artifact_kind != expected_kind:
                add_error(
                    errors,
                    item_scope,
                    f"required checked artifact {artifact_path} must have kind {expected_kind!r}, not {artifact_kind!r}",
                )

        requirements = item.get("provenance_requirements")
        requirement_set = {value for value in requirements if isinstance(value, str)} if isinstance(requirements, list) else set()
        for required in RSTIM_VS_STIM_REQUIRED_PROVENANCE_REQUIREMENTS:
            if required not in requirement_set:
                add_error(
                    errors,
                    item_scope,
                    f"provenance_requirements missing required rstim-vs-stim label {required!r}",
                )
        validate_rstim_vs_stim_seed_policy(item_scope, item, errors)

    for artifact_path in RSTIM_VS_STIM_REQUIRED_ARTIFACTS:
        if artifact_path not in found_required_artifacts:
            add_error(errors, scope, f"required checked artifact {artifact_path} is missing from {RSTIM_VS_STIM_FAMILY_ID}")


def validate_rstim_vs_stim_seed_policy(scope: str, item: dict[str, Any], errors: list[str]) -> None:
    provenance = item.get("provenance")
    if not isinstance(provenance, dict):
        return
    seed_policy = provenance.get("seed_policy")
    if not isinstance(seed_policy, dict):
        add_error(errors, scope, "provenance.seed_policy must be an object for rstim-vs-stim checked evidence")
        return
    if seed_policy.get("status") != "recorded":
        add_error(errors, scope, "provenance.seed_policy must be recorded for rstim-vs-stim checked evidence")
        return
    value = seed_policy.get("value")
    if not isinstance(value, dict):
        add_error(errors, scope, "provenance.seed_policy recorded value must be an object")
        return
    missing = sorted(RSTIM_VS_STIM_REQUIRED_SEED_POLICY_FIELDS - set(value))
    if missing:
        add_error(
            errors,
            scope,
            "provenance.seed_policy missing required rstim-vs-stim seed fields: " + ", ".join(missing),
        )
    if "not recorded" in json.dumps(value, sort_keys=True).lower():
        add_error(
            errors,
            scope,
            "provenance.seed_policy recorded value must describe the actual seed policy instead of saying a seed is not recorded",
        )


def checked_artifact_paths_for_item(item: dict[str, Any]) -> list[str]:
    artifacts = item.get("artifacts")
    if not isinstance(artifacts, list):
        return []
    return [
        artifact["path"]
        for artifact in artifacts
        if isinstance(artifact, dict) and artifact.get("checked") is True and isinstance(artifact.get("path"), str)
    ]


def recorded_artifact_sha256(item: dict[str, Any], artifact_path: str) -> str | None:
    provenance = item.get("provenance")
    if not isinstance(provenance, dict):
        return None
    artifact_hashes = provenance.get("artifact_hashes")
    if not isinstance(artifact_hashes, dict) or artifact_hashes.get("status") != "recorded":
        return None
    value = artifact_hashes.get("value")
    if not isinstance(value, dict):
        return None
    entry = value.get(artifact_path)
    if not isinstance(entry, dict):
        return None
    digest = entry.get("sha256")
    return digest if isinstance(digest, str) else None


def validate_provenance_status_field(scope: str, provenance: dict[str, Any], field: str, errors: list[str]) -> None:
    if field not in provenance:
        add_error(errors, scope, f"provenance missing required field {field}")
        return

    entry = provenance[field]
    if not isinstance(entry, dict):
        add_error(errors, scope, f"provenance.{field} must be an object")
        return

    status = entry.get("status")
    if status == "recorded":
        if "value" not in entry:
            add_error(errors, scope, f"provenance.{field} recorded entry must include value")
        return

    if status == "not_recorded":
        if not is_non_empty_string(entry.get("reason")):
            add_error(errors, scope, f"provenance.{field} not_recorded entry must include non-empty reason")
        return

    add_error(errors, scope, f"provenance.{field} status must be 'recorded' or 'not_recorded'")


def validate_checked_artifact_hashes(
    repo_root: Path, scope: str, item: dict[str, Any], provenance: dict[str, Any], errors: list[str]
) -> None:
    artifact_paths = checked_artifact_paths_for_item(item)
    artifact_hashes = provenance.get("artifact_hashes")
    if not isinstance(artifact_hashes, dict):
        for artifact_path in artifact_paths:
            add_error(
                errors,
                scope,
                f"provenance.artifact_hashes for {artifact_path} must be an object with recorded sha256 entries",
            )
        return
    if artifact_hashes.get("status") != "recorded":
        for artifact_path in artifact_paths:
            add_error(
                errors,
                scope,
                f"provenance.artifact_hashes for {artifact_path} must be recorded for checked artifacts",
            )
        return

    value = artifact_hashes.get("value")
    if not isinstance(value, dict):
        for artifact_path in artifact_paths:
            add_error(
                errors,
                scope,
                f"provenance.artifact_hashes recorded entry value for {artifact_path} must be an object",
            )
        return

    expected_paths = set(artifact_paths)
    for unexpected_path in sorted(set(value) - expected_paths):
        add_error(
            errors,
            scope,
            f"provenance.artifact_hashes has unexpected hash entry for {unexpected_path}",
        )

    for artifact_path in artifact_paths:
        entry = value.get(artifact_path)
        if entry is None:
            add_error(errors, scope, f"provenance.artifact_hashes missing hash entry for {artifact_path}")
            continue
        if not isinstance(entry, dict):
            add_error(errors, scope, f"provenance.artifact_hashes entry for {artifact_path} must be an object with sha256")
            continue
        if set(entry) != {"sha256"}:
            add_error(
                errors,
                scope,
                f"provenance.artifact_hashes entry for {artifact_path} has unsupported hash shape; only sha256 is supported",
            )
            continue

        recorded_digest = entry.get("sha256")
        if not isinstance(recorded_digest, str) or SHA256_RE.fullmatch(recorded_digest) is None:
            add_error(
                errors,
                scope,
                f"provenance.artifact_hashes entry for {artifact_path} must include sha256 as 64 lowercase hex characters",
            )
            continue

        repo_file = repo_root / artifact_path
        if repo_file.is_file() and sha256_file(repo_file) != recorded_digest:
            add_error(errors, scope, f"artifact {artifact_path} sha256 digest does not match repository file")


def validate_checked_item_provenance(repo_root: Path, scope: str, item: dict[str, Any], errors: list[str]) -> None:
    if not item_has_checked_artifacts(item):
        return

    provenance = item.get("provenance")
    if not isinstance(provenance, dict):
        add_error(errors, scope, "provenance must be an object")
        return

    schema_version = provenance.get("schema_version")
    if type(schema_version) is not int or schema_version != PROVENANCE_SCHEMA_VERSION:
        add_error(errors, scope, f"provenance.schema_version must be {PROVENANCE_SCHEMA_VERSION}")

    for field in PROVENANCE_REQUIRED_FIELDS:
        if field == "schema_version":
            continue
        validate_provenance_status_field(scope, provenance, field, errors)
    validate_checked_artifact_hashes(repo_root, scope, item, provenance, errors)


def validate_string_list(scope: str, label: str, values: Any, errors: list[str], *, allow_empty: bool) -> None:
    if not isinstance(values, list):
        add_error(errors, scope, f"{label} must be a list")
        return
    if not values and not allow_empty:
        add_error(errors, scope, f"{label} must not be empty")
        return
    for value in values:
        if not isinstance(value, str):
            add_error(errors, scope, f"{label} entries must be strings")


def validate_path_list(
    repo_root: Path,
    scope: str,
    label: str,
    paths: Any,
    errors: list[str],
    *,
    allow_empty: bool = False,
) -> None:
    if not isinstance(paths, list):
        add_error(errors, scope, f"{label} must be a list")
        return
    if not paths and not allow_empty:
        add_error(errors, scope, f"{label} must not be empty")
        return
    for path in paths:
        if not isinstance(path, str):
            add_error(errors, scope, f"{label} entries must be strings")
            continue
        validate_repo_path(repo_root, path, scope, label, errors)


def validate_item(repo_root: Path, family_id: str, item: Any, errors: list[str]) -> None:
    if not isinstance(item, dict):
        add_error(errors, f"family {family_id}", "evidence item must be an object")
        return

    item_id = item.get("id", "<missing>")
    scope = f"evidence item {item_id}"

    for field in ITEM_REQUIRED_FIELDS:
        if field not in item:
            add_error(errors, scope, f"missing required field {field}")
    validate_non_empty_string(scope, "id", item.get("id"), errors)
    validate_non_empty_string(scope, "title", item.get("title"), errors)
    validate_non_empty_string(scope, "claims_limit", item.get("claims_limit"), errors)
    if not isinstance(item.get("status"), str) or item["status"] not in ALLOWED_STATUSES:
        add_error(errors, scope, f"invalid status {item.get('status')!r}")
    if not isinstance(item.get("tier"), str) or not item["tier"]:
        add_error(errors, scope, "tier must be a non-empty string")
    validate_string_list(scope, "commands", item.get("commands"), errors, allow_empty=True)
    validate_string_list(
        scope,
        "provenance_requirements",
        item.get("provenance_requirements"),
        errors,
        allow_empty=False,
    )
    if "caveats" in item:
        validate_string_list(scope, "caveats", item.get("caveats"), errors, allow_empty=False)

    if item.get("status") in {"local-only", "future"} and item.get("artifacts"):
        add_error(errors, scope, f"{item['status']} evidence item must not list checked artifacts")

    validate_path_list(repo_root, scope, "provenance_sources", item.get("provenance_sources"), errors)

    artifacts = item.get("artifacts")
    if isinstance(artifacts, list):
        for artifact in artifacts:
            if isinstance(artifact, dict):
                validate_artifact(repo_root, family_id, item_id, artifact, errors)
            else:
                add_error(errors, scope, "artifact entries must be objects")
    else:
        add_error(errors, scope, "artifacts must be a list")
    validate_checked_item_provenance(repo_root, scope, item, errors)


def validate_family(repo_root: Path, family: Any, errors: list[str]) -> str | None:
    if not isinstance(family, dict):
        add_error(errors, "manifest", "family entry must be an object")
        return None

    family_id = family.get("id", "<missing>")
    scope = f"family {family_id}"

    for field in FAMILY_REQUIRED_FIELDS:
        if field not in family:
            add_error(errors, scope, f"missing required field {field}")
    family_id_value = validate_non_empty_string(scope, "id", family.get("id"), errors)
    validate_non_empty_string(scope, "title", family.get("title"), errors)
    validate_non_empty_string(scope, "claims_limit", family.get("claims_limit"), errors)

    if not isinstance(family.get("status"), str) or family["status"] not in ALLOWED_STATUSES:
        add_error(errors, scope, f"invalid status {family.get('status')!r}")
    validate_family_status_policy(scope, family, errors)

    validate_path_list(repo_root, scope, "source_docs", family.get("source_docs"), errors)

    evidence_items = family.get("evidence_items")
    if isinstance(evidence_items, list):
        seen_items: set[str] = set()
        for item in evidence_items:
            if isinstance(item, dict) and isinstance(item.get("id"), str):
                item_id = item["id"]
                if item_id in seen_items:
                    add_error(errors, scope, f"duplicate evidence item id {item_id}")
                seen_items.add(item_id)
            validate_item(repo_root, family_id, item, errors)
    else:
        add_error(errors, scope, "evidence_items must be a list")

    return family_id_value


def validate_manifest(repo_root: Path, manifest_path: Path, site_root: Path | None = None) -> list[str]:
    errors: list[str] = []
    try:
        manifest = load_json(manifest_path)
    except FileNotFoundError:
        return [f"manifest does not exist: {manifest_path}"]
    except json.JSONDecodeError as exc:
        return [f"manifest JSON parse error: {exc.msg}"]

    if not isinstance(manifest, dict):
        return ["manifest must be a JSON object"]

    match = find_broad_rstim_vs_stim_claim(manifest)
    if match is not None:
        add_error(errors, "manifest", f"broad rstim-vs-Stim claim is not allowed: {match}")

    showcase_path = repo_root / "docs/showcases/rstim-vs-stim-simulator.md"
    if showcase_path.is_file():
        match = find_broad_rstim_vs_stim_claim(showcase_path.read_text(encoding="utf-8"))
        if match is not None:
            add_error(
                errors,
                "docs/showcases/rstim-vs-stim-simulator.md",
                f"broad rstim-vs-Stim claim is not allowed: {match}",
            )

    if manifest.get("schema_version") != 1:
        add_error(errors, "manifest", "schema_version must be 1")

    families = manifest.get("families")
    if not isinstance(families, list):
        add_error(errors, "manifest", "families must be a list")
        return errors

    seen: set[str] = set()
    seen_items: set[str] = set()
    family_ids: list[str] = []
    for family in families:
        family_id = validate_family(repo_root, family, errors)
        if family_id is None:
            continue
        family_ids.append(family_id)
        if family_id in seen:
            add_error(errors, "manifest", f"duplicate family id {family_id}")
        seen.add(family_id)
        if isinstance(family, dict) and isinstance(family.get("evidence_items"), list):
            for item in family["evidence_items"]:
                if not isinstance(item, dict) or not isinstance(item.get("id"), str):
                    continue
                item_id = item["id"]
                if item_id in seen_items:
                    add_error(errors, "manifest", f"duplicate evidence item id {item_id}")
                seen_items.add(item_id)

    missing = sorted(REQUIRED_FAMILY_IDS - set(family_ids))
    for family_id in missing:
        add_error(errors, "manifest", f"missing required family {family_id}")

    extra = sorted(set(family_ids) - (REQUIRED_FAMILY_IDS | OPTIONAL_FAMILY_IDS))
    for family_id in extra:
        add_error(errors, "manifest", f"unexpected family {family_id}")

    if site_root is not None and not errors:
        validate_site_paths(repo_root, site_root, manifest, errors)

    return errors


def validate_site_root(site_root: Path, manifest_path: Path) -> list[str]:
    errors: list[str] = []
    scope = "site root"
    evidence_page_names = (
        "benchmarks/simulation/index.html",
        "benchmarks/decoders/index.html",
        "css-codes/index.html",
        "validation/index.html",
    )
    evidence_paths = [site_root / relative for relative in evidence_page_names]
    benchmarks_js_path = site_root / "js/benchmarks.js"
    expected_manifest = site_root / "data/benchmark-site.json"

    for path, label in [
        *zip(evidence_paths, evidence_page_names),
        (benchmarks_js_path, "js/benchmarks.js"),
        (expected_manifest, "data/benchmark-site.json"),
    ]:
        if not path.is_file():
            add_error(errors, scope, f"missing built site file {label}")

    if manifest_path.resolve() != expected_manifest.resolve():
        add_error(errors, scope, "manifest path must be _site/data/benchmark-site.json when --site-root is used")

    benchmarks_js = benchmarks_js_path.read_text(encoding="utf-8") if benchmarks_js_path.is_file() else ""

    required_app_markers = [
        'fetch(ROOT + "/data/benchmark-site.json")',
        "evidenceContainers",
        "renderEvidenceContainers",
        "family.status",
        "family.claims_limit",
        "item.status",
        "item.claims_limit",
    ]
    missing_app_markers = [marker for marker in required_app_markers if marker not in benchmarks_js]
    if missing_app_markers:
        add_error(
            errors,
            scope,
            f"js/benchmarks.js missing manifest status and claims_limit wiring: {missing_app_markers}",
        )

    checked_result_markers = [
        "container.dataset.evidenceItems",
        "item.artifacts",
        "item.commands",
        "item.caveats",
        "artifact.checked",
        'artifact.kind === "image"',
    ]
    missing_checked_markers = [marker for marker in checked_result_markers if marker not in benchmarks_js]
    if missing_checked_markers:
        add_error(errors, scope, f"js/benchmarks.js missing checked result rendering: {missing_checked_markers}")

    provenance_markers = [
        "item.provenance",
        "renderProvenance",
        "renderProvenance(item.provenance)",
    ]
    missing_provenance_markers = [marker for marker in provenance_markers if marker not in benchmarks_js]
    if missing_provenance_markers:
        add_error(errors, scope, f"js/benchmarks.js missing provenance wiring: {missing_provenance_markers}")

    try:
        manifest = load_json(manifest_path)
    except (FileNotFoundError, json.JSONDecodeError):
        manifest = None
    if isinstance(manifest, dict):
        expected_item_ids = {
            item["id"]
            for family in manifest.get("families", [])
            if isinstance(family, dict)
            for item in family.get("evidence_items", [])
            if isinstance(item, dict) and isinstance(item.get("id"), str)
        }
        assignments: dict[str, list[str]] = {}
        for relative, path in zip(evidence_page_names, evidence_paths):
            if not path.is_file():
                continue
            page_text = path.read_text(encoding="utf-8")
            matches = re.findall(r'data-evidence-items="([^"]*)"', page_text)
            for value in matches:
                for item_id in value.split():
                    assignments.setdefault(item_id, []).append(relative)
        assigned_item_ids = set(assignments)
        missing_assignments = sorted(expected_item_ids - assigned_item_ids)
        unexpected_assignments = sorted(assigned_item_ids - expected_item_ids)
        duplicate_assignments = {
            item_id: pages for item_id, pages in assignments.items() if len(pages) > 1
        }
        if missing_assignments:
            add_error(errors, scope, f"benchmark evidence items are not assigned to a content page: {missing_assignments}")
        if unexpected_assignments:
            add_error(errors, scope, f"content pages reference unknown benchmark evidence items: {unexpected_assignments}")
        if duplicate_assignments:
            detail = ", ".join(
                f"{item_id} ({', '.join(pages)})"
                for item_id, pages in sorted(duplicate_assignments.items())
            )
            add_error(errors, scope, f"benchmark evidence items are assigned more than once: {detail}")
        validate_site_artifact_references(site_root, manifest, errors)

    return errors


def validate_site_artifact_references(site_root: Path, manifest: dict[str, Any], errors: list[str]) -> None:
    checked_paths = {artifact_path for _, artifact_path in iter_checked_artifact_paths(manifest)}
    for relative in (
        "index.html",
        "get-started/index.html",
        "support/index.html",
        "benchmarks/simulation/index.html",
        "benchmarks/decoders/index.html",
        "css-codes/index.html",
        "qp101/index.html",
        "qp101/protocol/index.html",
        "validation/index.html",
        "interactive/index.html",
        "interactive/local/index.html",
        "js/benchmarks.js",
        "js/docs.js",
        "js/qp101-browser.js",
    ):
        path = site_root / relative
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8")
        for match in sorted(set(CHECKED_ARTIFACT_REFERENCE_RE.findall(text))):
            if match not in checked_paths:
                add_error(
                    errors,
                    "site root",
                    f"{relative} references checked artifact {match} that is not listed as a checked manifest artifact",
                )


def make_fixture_repo() -> tuple[tempfile.TemporaryDirectory[str], Path, Path]:
    tmpdir = tempfile.TemporaryDirectory()
    root = Path(tmpdir.name)
    expanded_fixture_content = '{"status":"pass"}\n'
    expanded_fixture_artifacts = {
        artifact_path: artifact_kind
        for artifact_path, artifact_kind in RSTIM_VS_STIM_REQUIRED_ARTIFACTS.items()
        if artifact_path.startswith("benchmarks/rstim_vs_stim_simulator/results/")
        and not artifact_path.startswith("benchmarks/rstim_vs_stim_simulator/results/full/")
    }

    def fixture_sha256(content: str) -> str:
        return hashlib.sha256(content.encode("utf-8")).hexdigest()

    expanded_fixture_hashes = {
        artifact_path: {"sha256": fixture_sha256(expanded_fixture_content)}
        for artifact_path in expanded_fixture_artifacts
    }

    (root / ".gitignore").write_text("/benchmarks/out/\n", encoding="utf-8")
    (root / "docs/showcases").mkdir(parents=True)
    (root / "benchmarks/surface_decoder_compare/results/full").mkdir(parents=True)
    (root / "benchmarks/qec_code_random_window").mkdir(parents=True)
    (root / "benchmarks/rstim_vs_stim_simulator/results/full").mkdir(parents=True)
    (root / "benchmarks/rstim_vs_stim_simulator/fixtures").mkdir(parents=True)
    (root / ".github/workflows").mkdir(parents=True)
    (root / "site").mkdir(parents=True)
    (root / "benchmarks/out").mkdir(parents=True)

    (root / "docs/showcases/benchmark-evidence.md").write_text("# Benchmark Evidence\n", encoding="utf-8")
    (root / "docs/showcases/rstim-vs-stim-simulator.md").write_text("# rstim vs Stim\n", encoding="utf-8")
    (root / "benchmarks/surface_decoder_compare/results/full/results.csv").write_text("distance,shots\n", encoding="utf-8")
    (root / "benchmarks/qec_code_random_window/README.md").write_text("# Random Window\n", encoding="utf-8")
    (root / "benchmarks/rstim_vs_stim_simulator/README.md").write_text("# rstim fixtures\n", encoding="utf-8")
    (root / "benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json").write_text(
        '{"case":"d11"}\n', encoding="utf-8"
    )
    (root / "benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md").write_text(
        "# speed report\n", encoding="utf-8"
    )
    (root / "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json").write_text(
        '{"status":"PASS"}\n', encoding="utf-8"
    )
    (root / "benchmarks/rstim_vs_stim_simulator/cases.full.toml").write_text("[[cases]]\nid = 'd11'\n", encoding="utf-8")
    (root / "benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim").write_text(
        "M 0\n", encoding="utf-8"
    )
    for artifact_path in expanded_fixture_artifacts:
        path = root / artifact_path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(expanded_fixture_content, encoding="utf-8")
    (root / ".github/workflows/ci.yml").write_text("name: ci\n", encoding="utf-8")
    (root / "benchmarks/out/ignored.csv").write_text("ignored\n", encoding="utf-8")

    def fixture_provenance(commands: list[str], artifact_hashes: dict[str, dict[str, str]]) -> dict[str, Any]:
        return {
            "schema_version": 1,
            "artifact_date": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "source_commit": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "commands": {"status": "recorded", "value": commands},
            "os": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "cpu_model": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "rust_version": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "python_version": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "dependency_versions": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "external_repository_commits": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "seed_policy": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "build_profile": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "shots_or_error_budget": {"status": "not_recorded", "reason": "historical fixture predates canonical provenance capture"},
            "artifact_hashes": {
                "status": "recorded",
                "value": artifact_hashes,
            },
        }

    def rstim_fixture_provenance(commands: list[str], artifact_hashes: dict[str, dict[str, str]]) -> dict[str, Any]:
        provenance = fixture_provenance(commands, artifact_hashes)
        provenance["seed_policy"] = {
            "status": "recorded",
            "value": {
                "correctness_seeds": [12345],
                "speed_rstim_variants_seed": 1234,
                "speed_stim_cli_seed_policy": "Stim CLI speed variant is timed through the recorded perf runner command without a seed-bearing sampler output.",
            },
        }
        return provenance

    manifest = {
        "schema_version": 1,
        "families": [
            {
                "id": "surface-decoder-comparison",
                "title": "Surface Decoder Comparison",
                "status": "existing",
                "source_docs": ["docs/showcases/benchmark-evidence.md"],
                "claims_limit": "Checked full artifacts are committed-run evidence, not a general decoder ordering claim.",
                "evidence_items": [
                    {
                        "id": "surface-decoder-full",
                        "title": "Checked surface-decoder full artifacts",
                        "status": "existing",
                        "tier": "full",
                        "artifacts": [
                            {
                                "path": "benchmarks/surface_decoder_compare/results/full/results.csv",
                                "kind": "csv",
                                "checked": True,
                            }
                        ],
                        "commands": ["make surface-decoder-compare-full"],
                        "provenance": fixture_provenance(
                            ["make surface-decoder-compare-full"],
                            {
                                "benchmarks/surface_decoder_compare/results/full/results.csv": {
                                    "sha256": "5f99836718375eb522c7113382a65ebba0256e8ead0fe2c8c1f0a0aea86ff891"
                                }
                            },
                        ),
                        "provenance_requirements": ["command line", "date"],
                        "provenance_sources": ["docs/showcases/benchmark-evidence.md"],
                        "claims_limit": "Fixture claim limit.",
                    }
                ],
            },
            {
                "id": "bb-circuit-bposd-comparison",
                "title": "BB Circuit BP-OSD Comparison",
                "status": "partial",
                "source_docs": ["docs/showcases/benchmark-evidence.md"],
                "claims_limit": "BB72/BB144 only.",
                "evidence_items": [
                    {
                        "id": "bb-circuit-full",
                        "title": "Checked BB full artifacts",
                        "status": "existing",
                        "tier": "full",
                        "artifacts": [],
                        "commands": ["make bb-circuit-bposd-compare-full"],
                        "provenance": fixture_provenance(["make bb-circuit-bposd-compare-full"], {}),
                        "provenance_requirements": ["command line", "date"],
                        "provenance_sources": ["docs/showcases/benchmark-evidence.md"],
                        "claims_limit": "Fixture claim limit.",
                    }
                ],
            },
            {
                "id": "qec-code-random-window",
                "title": "qec-code Random Window",
                "status": "local-only",
                "source_docs": ["benchmarks/qec_code_random_window/README.md"],
                "claims_limit": "Generated outputs are ignored local evidence.",
                "evidence_items": [
                    {
                        "id": "qec-code-smoke",
                        "title": "Local smoke command",
                        "status": "local-only",
                        "tier": "smoke",
                        "artifacts": [],
                        "commands": ["make qec-code-random-window-bench-smoke"],
                        "provenance_requirements": ["command line", "date"],
                        "provenance_sources": ["benchmarks/qec_code_random_window/README.md"],
                        "claims_limit": "Local wiring check only.",
                    }
                ],
            },
            {
                "id": "rstim-vs-stim-simulator",
                "title": "rstim versus Stim Simulator",
                "status": "partial",
                "source_docs": [
                    "docs/showcases/rstim-vs-stim-simulator.md",
                    "benchmarks/rstim_vs_stim_simulator/README.md",
                ],
                "claims_limit": "Checked artifacts cover the recorded d11/r100 selected-case speed and full-manifest correctness evidence only; this family does not claim broad rstim-versus-Stim parity.",
                "evidence_items": [
                    {
                        "id": "rstim-vs-stim-full",
                        "title": "Checked rstim versus Stim simulator artifacts",
                        "status": "existing",
                        "tier": "full",
                        "artifacts": [
                            {
                                "path": "benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json",
                                "kind": "speed-summary",
                                "checked": True,
                            },
                            {
                                "path": "benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md",
                                "kind": "speed-report",
                                "checked": True,
                            },
                            {
                                "path": "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json",
                                "kind": "correctness-summary",
                                "checked": True,
                            },
                            {
                                "path": "benchmarks/rstim_vs_stim_simulator/cases.full.toml",
                                "kind": "fixture-manifest",
                                "checked": True,
                            },
                            {
                                "path": "benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim",
                                "kind": "stim-fixture",
                                "checked": True,
                            },
                            {
                                "path": "docs/showcases/rstim-vs-stim-simulator.md",
                                "kind": "showcase",
                                "checked": True,
                            },
                            *[
                                {"path": artifact_path, "kind": artifact_kind, "checked": True}
                                for artifact_path, artifact_kind in expanded_fixture_artifacts.items()
                            ],
                        ],
                        "commands": [
                            "python3 -m benchmarks.rstim_vs_stim_simulator.validate_cases benchmarks/rstim_vs_stim_simulator/cases.full.toml",
                            "python3 -m benchmarks.rstim_vs_stim_simulator.verify_correctness --cases benchmarks/rstim_vs_stim_simulator/cases.full.toml --shots 1024 --out /tmp/rstim-vs-stim-correctness.json",
                            "cargo run -p rstim --features cli --bin rstim -- perf ci --case stim-style-surface-sample-d11-r100-b1024 --warmup-rounds 0 --measure-rounds 1 --out-dir /tmp/rstim-vs-stim-perf-ci",
                            "cp /tmp/rstim-vs-stim-perf-ci/summary.json benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json",
                            "cp /tmp/rstim-vs-stim-perf-ci/report.md benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md",
                            "cp /tmp/rstim-vs-stim-correctness.json benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json",
                        ],
                        "provenance": rstim_fixture_provenance(
                            [
                                "python3 -m benchmarks.rstim_vs_stim_simulator.validate_cases benchmarks/rstim_vs_stim_simulator/cases.full.toml",
                                "python3 -m benchmarks.rstim_vs_stim_simulator.verify_correctness --cases benchmarks/rstim_vs_stim_simulator/cases.full.toml --shots 1024 --out /tmp/rstim-vs-stim-correctness.json",
                                "cargo run -p rstim --features cli --bin rstim -- perf ci --case stim-style-surface-sample-d11-r100-b1024 --warmup-rounds 0 --measure-rounds 1 --out-dir /tmp/rstim-vs-stim-perf-ci",
                                "cp /tmp/rstim-vs-stim-perf-ci/summary.json benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json",
                                "cp /tmp/rstim-vs-stim-perf-ci/report.md benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md",
                                "cp /tmp/rstim-vs-stim-correctness.json benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json",
                            ],
                            {
                                "benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json": {
                                    "sha256": "068c6cda6256254832b1f07979a475a1d747288cbdfaae6291e03697c2b3261d"
                                },
                                "benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md": {
                                    "sha256": "ad2ce5a1a049d02dc3ef15ec90609362b12e580c172fe8a13f6c16071c73a2f4"
                                },
                                "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json": {
                                    "sha256": "423b0a945a73ecb5ab748c7c796af9328a4639bf6921af982e71ad00924f46e9"
                                },
                                "benchmarks/rstim_vs_stim_simulator/cases.full.toml": {
                                    "sha256": "f86f77dff5135b7273d64aa8fd01a8d55901e2222a175ae97922db423cabccd6"
                                },
                                "benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim": {
                                    "sha256": "efb8217cc5ffbb305255ac47281b17964df5cf6cb2268e63450f06ce0e001fdb"
                                },
                                "docs/showcases/rstim-vs-stim-simulator.md": {
                                    "sha256": "382c8ba936ac311bfbf2b2d3da55618cd551f2840a4f284f12980986f992a72b"
                                },
                                **expanded_fixture_hashes,
                            },
                        ),
                        "provenance_requirements": list(RSTIM_VS_STIM_REQUIRED_PROVENANCE_REQUIREMENTS),
                        "provenance_sources": [
                            "docs/showcases/rstim-vs-stim-simulator.md",
                            "benchmarks/rstim_vs_stim_simulator/README.md",
                        ],
                        "claims_limit": "Checked artifacts document one recorded surface-code d11/r100 workload and its recorded environment only.",
                    }
                ],
            },
            {
                "id": "internal-regression-evidence",
                "title": "Internal Regression Evidence",
                "status": "partial",
                "source_docs": [".github/workflows/ci.yml"],
                "claims_limit": "Regression gate evidence only.",
                "evidence_items": [
                    {
                        "id": "rstim-perf-ci",
                        "title": "rstim perf CI",
                        "status": "partial",
                        "tier": "regression-gate",
                        "artifacts": [],
                        "commands": ["cargo run -p rstim --features cli --bin rstim -- perf ci --out-dir perf-artifacts"],
                        "provenance_requirements": ["command line", "date"],
                        "provenance_sources": [".github/workflows/ci.yml"],
                        "claims_limit": "Regression gate evidence only.",
                    }
                ],
            },
        ],
    }

    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    manifest_path = root / "site/benchmark-site.json"
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    subprocess.run(
        [
            "git",
            "add",
            ".gitignore",
            "docs/showcases/benchmark-evidence.md",
            "docs/showcases/rstim-vs-stim-simulator.md",
            "benchmarks/surface_decoder_compare/results/full/results.csv",
            "benchmarks/qec_code_random_window/README.md",
            "benchmarks/rstim_vs_stim_simulator/README.md",
            "benchmarks/rstim_vs_stim_simulator/results/full/speed-summary.json",
            "benchmarks/rstim_vs_stim_simulator/results/full/speed-report.md",
            "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json",
            "benchmarks/rstim_vs_stim_simulator/cases.full.toml",
            "benchmarks/rstim_vs_stim_simulator/fixtures/stim_surface_code_rotated_memory_z_d11_r100.stim",
            *expanded_fixture_artifacts,
            ".github/workflows/ci.yml",
            "site/benchmark-site.json",
        ],
        cwd=root,
        check=True,
    )
    return tmpdir, root, manifest_path


def run_self_test() -> list[str]:
    tmpdir, repo_root, manifest_path = make_fixture_repo()
    try:
        valid_errors = validate_manifest(repo_root, manifest_path)
        if valid_errors:
            return [f"self-test: unexpected errors for valid fixture: {valid_errors}"]

        base_manifest = load_json(manifest_path)
        mutations = [
            ("missing_artifact", "surface-decoder-full", "does not exist"),
            ("missing_claims_limit", "surface-decoder-full", "claims_limit"),
            ("ignored_artifact", "surface-decoder-full", "ignored"),
            ("missing_provenance", "surface-decoder-full", "provenance"),
            ("missing_provenance_cpu_model", "surface-decoder-full", "cpu_model"),
            ("provenance_cpu_model_missing_reason", "surface-decoder-full", "reason"),
            ("bad_provenance_schema_version", "surface-decoder-full", "schema_version"),
            ("bad_artifact_hash", "surface-decoder-full", "sha256"),
            ("missing_artifact_hash", "surface-decoder-full", "results.csv"),
            (
                "artifact_hash_extra_path",
                "surface-decoder-full",
                "benchmarks/surface_decoder_compare/results/full/unchecked.csv",
            ),
            (
                "rstim_missing_required_artifact",
                RSTIM_VS_STIM_FAMILY_ID,
                "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json",
            ),
            (
                "rstim_missing_stim_provenance_requirement",
                "rstim-vs-stim-full",
                "Stim version",
            ),
        ]

        for mutation, entry_id, rule in mutations:
            manifest = json.loads(json.dumps(base_manifest))
            if mutation == "missing_artifact":
                manifest["families"][0]["evidence_items"][0]["artifacts"][0]["path"] = "benchmarks/missing/results.csv"
            elif mutation == "missing_claims_limit":
                del manifest["families"][0]["evidence_items"][0]["claims_limit"]
            elif mutation == "ignored_artifact":
                manifest["families"][0]["evidence_items"][0]["artifacts"][0]["path"] = "benchmarks/out/ignored.csv"
            elif mutation == "missing_provenance":
                del manifest["families"][0]["evidence_items"][0]["provenance"]
            elif mutation == "missing_provenance_cpu_model":
                del manifest["families"][0]["evidence_items"][0]["provenance"]["cpu_model"]
            elif mutation == "provenance_cpu_model_missing_reason":
                manifest["families"][0]["evidence_items"][0]["provenance"]["cpu_model"] = {"status": "not_recorded"}
            elif mutation == "bad_provenance_schema_version":
                manifest["families"][0]["evidence_items"][0]["provenance"]["schema_version"] = 2
            elif mutation == "bad_artifact_hash":
                manifest["families"][0]["evidence_items"][0]["provenance"]["artifact_hashes"]["value"][
                    "benchmarks/surface_decoder_compare/results/full/results.csv"
                ]["sha256"] = "0" * 64
            elif mutation == "missing_artifact_hash":
                del manifest["families"][0]["evidence_items"][0]["provenance"]["artifact_hashes"]["value"][
                    "benchmarks/surface_decoder_compare/results/full/results.csv"
                ]
            elif mutation == "artifact_hash_extra_path":
                manifest["families"][0]["evidence_items"][0]["provenance"]["artifact_hashes"]["value"][
                    "benchmarks/surface_decoder_compare/results/full/unchecked.csv"
                ] = {"sha256": "a" * 64}
            elif mutation == "rstim_missing_required_artifact":
                manifest["families"][3]["evidence_items"][0]["artifacts"] = [
                    artifact
                    for artifact in manifest["families"][3]["evidence_items"][0]["artifacts"]
                    if artifact["path"] != "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json"
                ]
                del manifest["families"][3]["evidence_items"][0]["provenance"]["artifact_hashes"]["value"][
                    "benchmarks/rstim_vs_stim_simulator/results/full/correctness-summary.json"
                ]
            elif mutation == "rstim_missing_stim_provenance_requirement":
                manifest["families"][3]["evidence_items"][0]["provenance_requirements"] = [
                    requirement
                    for requirement in manifest["families"][3]["evidence_items"][0]["provenance_requirements"]
                    if requirement != "Stim version"
                ]

            manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
            mutated_errors = validate_manifest(repo_root, manifest_path)
            if not any(entry_id in error and rule in error for error in mutated_errors):
                return [f"self-test: mutation {mutation} did not reject {entry_id} with {rule}: {mutated_errors}"]

        return []
    finally:
        tmpdir.cleanup()


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Validate the benchmark site manifest.")
    parser.add_argument("--self-test", action="store_true", help="Run the validator self-test")
    parser.add_argument("--repo-root", type=Path, default=Path("."), help="Repository root for git checks")
    parser.add_argument(
        "--site-root",
        type=Path,
        help="Built site root for copied artifact and status/claims-limit wiring checks",
    )
    parser.add_argument("manifest", nargs="?", type=Path, help="Path to site/benchmark-site.json")
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    if args.self_test:
        if args.manifest is not None:
            print("error: --self-test does not accept a manifest path", file=sys.stderr)
            return 1
        errors = run_self_test()
        if errors:
            for error in errors:
                print(f"error: {error}", file=sys.stderr)
            return 1
        print("ok: self-test")
        return 0

    if args.manifest is None:
        print("error: manifest path is required unless --self-test is used", file=sys.stderr)
        return 1

    errors = validate_manifest(args.repo_root, args.manifest, site_root=args.site_root)
    if args.site_root is not None:
        errors.extend(validate_site_root(args.site_root, args.site_root / "data/benchmark-site.json"))
    if errors:
        for error in errors:
            print(f"error: {error}", file=sys.stderr)
        return 1

    manifest = load_json(args.manifest)
    for family in manifest.get("families", []):
        print(f"ok: family {family['id']} status={family['status']} items={len(family['evidence_items'])}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
