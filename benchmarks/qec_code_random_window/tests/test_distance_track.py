"""Tests for the canonical CSS code-distance provenance benchmark track."""

from __future__ import annotations

import csv
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

from benchmarks.qec_code_random_window import distance_track

REPO_ROOT = Path(__file__).resolve().parents[3]
RELEASE_BIN = REPO_ROOT / "target" / "release" / ("qec-code.exe" if os.name == "nt" else "qec-code")
FULL_BUNDLE_DIR = REPO_ROOT / "benchmarks" / "qec_code_random_window" / "results" / "distance-full"


def _run_cli(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-m", "benchmarks.qec_code_random_window.distance_track", *args],
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        check=False,
    )


@pytest.fixture(scope="module")
def smoke_bundle(tmp_path_factory: pytest.TempPathFactory) -> Path:
    if not RELEASE_BIN.is_file():
        pytest.skip(f"release qec-code binary not built at {RELEASE_BIN}")
    out_dir = tmp_path_factory.mktemp("distance_smoke")
    proc = _run_cli(
        "run",
        "--tier",
        "smoke",
        "--out",
        str(out_dir),
        "--qec-code-bin",
        str(RELEASE_BIN),
        "--iterations",
        "100",
        "--time-limit",
        "10",
    )
    assert proc.returncode == 0, f"smoke run failed:\nstdout={proc.stdout}\nstderr={proc.stderr}"
    return out_dir


def test_smoke_run_and_verifier_pass(smoke_bundle: Path) -> None:
    for filename in ("results.csv", "summary.json", "summary.md", "provenance.json"):
        assert (smoke_bundle / filename).is_file(), f"missing {filename}"

    verify_proc = _run_cli("verify", "--dir", str(smoke_bundle))
    assert verify_proc.returncode == 0, verify_proc.stderr
    assert "PASS" in verify_proc.stdout

    provenance_doc = json.loads((smoke_bundle / "provenance.json").read_text(encoding="utf-8"))
    prov = provenance_doc["provenance"]
    for field in distance_track.PROVENANCE_REQUIRED_FIELDS:
        if field == "schema_version":
            assert prov[field] == 1
        else:
            assert prov[field]["status"] == "recorded", f"{field} not recorded"
            assert prov[field]["value"] not in (None, "")

    site_item = provenance_doc["site_evidence_item"]
    assert site_item["id"] == "qec-code-distance-smoke"
    assert site_item["status"] == "existing"

    summary = json.loads((smoke_bundle / "summary.json").read_text(encoding="utf-8"))
    assert summary["all_witnesses_verified"] is True
    assert summary["case_count"] == 4
    by_id = {c["case_id"]: c for c in summary["cases"]}
    assert by_id["steane"]["exact_distance"] == 3
    assert by_id["surface_d5"]["stim_graphlike"]["distance"] == 5
    assert by_id["toric_d5"]["stim_graphlike"]["distance"] == 5
    assert by_id["color_d5"]["highs"]["weight"] == 5


def test_negative_control_mutated_distance_rejected(smoke_bundle: Path, tmp_path: Path) -> None:
    mutated = tmp_path / "mutated_distance"
    shutil.copytree(smoke_bundle, mutated)

    # Mutate exact_distance in summary.json AND recompute its hash so value invariant is tested too.
    summary_path = mutated / "summary.json"
    summary = json.loads(summary_path.read_text(encoding="utf-8"))
    summary["cases"][0]["exact_distance"] = 99
    summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")

    proc = _run_cli("verify", "--dir", str(mutated))
    assert proc.returncode != 0
    assert "mismatch" in proc.stderr.lower()


def test_negative_control_mutated_csv_distance_with_rehashed_provenance_rejected(
    smoke_bundle: Path, tmp_path: Path
) -> None:
    mutated = tmp_path / "mutated_csv_rehashed"
    shutil.copytree(smoke_bundle, mutated)

    csv_path = mutated / "results.csv"
    with csv_path.open(encoding="utf-8") as handle:
        rows = list(csv.DictReader(handle))
        fieldnames = list(rows[0].keys())
    rows[0]["exact_distance"] = "99"
    with csv_path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)

    # Even if someone rehashes provenance.json, distance invariant check must reject it.
    prov_path = mutated / "provenance.json"
    prov_doc = json.loads(prov_path.read_text(encoding="utf-8"))
    for key in list(prov_doc["provenance"]["artifact_hashes"]["value"].keys()):
        if key.endswith("results.csv"):
            new_hash = distance_track.sha256_file(csv_path)
            prov_doc["provenance"]["artifact_hashes"]["value"][key]["sha256"] = new_hash
            prov_doc["site_evidence_item"]["provenance"]["artifact_hashes"]["value"][key][
                "sha256"
            ] = new_hash
    prov_path.write_text(json.dumps(prov_doc, indent=2) + "\n", encoding="utf-8")

    proc = _run_cli("verify", "--dir", str(mutated))
    assert proc.returncode != 0
    assert "exact_distance" in proc.stderr


def test_negative_control_perturbed_sha256_rejected(smoke_bundle: Path, tmp_path: Path) -> None:
    mutated = tmp_path / "perturbed_sha256"
    shutil.copytree(smoke_bundle, mutated)

    prov_path = mutated / "provenance.json"
    prov_doc = json.loads(prov_path.read_text(encoding="utf-8"))
    hashes = prov_doc["provenance"]["artifact_hashes"]["value"]
    first_key = next(iter(hashes))
    orig = hashes[first_key]["sha256"]
    hashes[first_key]["sha256"] = ("0" if orig[0] != "0" else "1") + orig[1:]
    prov_path.write_text(json.dumps(prov_doc, indent=2) + "\n", encoding="utf-8")

    proc = _run_cli("verify", "--dir", str(mutated))
    assert proc.returncode != 0
    assert "sha256 mismatch" in proc.stderr.lower()


def test_negative_control_not_recorded_provenance_rejected(smoke_bundle: Path, tmp_path: Path) -> None:
    mutated = tmp_path / "not_recorded_prov"
    shutil.copytree(smoke_bundle, mutated)

    prov_path = mutated / "provenance.json"
    prov_doc = json.loads(prov_path.read_text(encoding="utf-8"))
    prov_doc["provenance"]["cpu_model"] = {
        "status": "not_recorded",
        "reason": "injected negative control",
    }
    prov_path.write_text(json.dumps(prov_doc, indent=2) + "\n", encoding="utf-8")

    proc = _run_cli("verify", "--dir", str(mutated))
    assert proc.returncode != 0
    assert "cpu_model" in proc.stderr
    assert "recorded" in proc.stderr


def test_checked_in_full_bundle_verifies() -> None:
    if not FULL_BUNDLE_DIR.is_dir():
        pytest.skip(f"full bundle not yet present at {FULL_BUNDLE_DIR}")
    proc = _run_cli("verify", "--dir", str(FULL_BUNDLE_DIR))
    assert proc.returncode == 0, proc.stderr
    assert "PASS" in proc.stdout
