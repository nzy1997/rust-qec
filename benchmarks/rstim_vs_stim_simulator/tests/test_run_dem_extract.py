from __future__ import annotations

import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from benchmarks.rstim_vs_stim_simulator import run_dem_extract


ROOT = Path(__file__).resolve().parents[3]
RELEASE_RESULTS_DIR = (
    ROOT / "benchmarks" / "rstim_vs_stim_simulator" / "results" / "dem-extract-release"
)


def _sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _refresh_provenance_hashes(target_dir: Path) -> None:
    prov_path = target_dir / "provenance.json"
    prov = json.loads(prov_path.read_text(encoding="utf-8"))
    for name in run_dem_extract.HASHED_ARTIFACT_FILES:
        digest = _sha256(target_dir / name)
        prov["artifact_hashes"]["value"][name]["sha256"] = digest
        site_hashes = prov["site_evidence_item"]["provenance"]["artifact_hashes"]["value"]
        for key in list(site_hashes.keys()):
            if key == name or key.endswith(f"/{name}"):
                site_hashes[key]["sha256"] = digest
    prov_path.write_text(json.dumps(prov, indent=2, sort_keys=True) + "\n", encoding="utf-8")


class RunDemExtractTest(unittest.TestCase):
    def _require_stim_1_15_0(self) -> None:
        try:
            import stim
        except ImportError:
            self.skipTest("stim is unavailable")
        if stim.__version__ != "1.15.0":
            self.skipTest(f"requires stim==1.15.0, got {stim.__version__}")

    def test_smoke_run_verify_and_negative_controls(self) -> None:
        self._require_stim_1_15_0()
        with tempfile.TemporaryDirectory(prefix="test-dem-extract-") as temp_dir:
            smoke_dir = Path(temp_dir) / "smoke"
            run_proc = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                    "run",
                    "--tier",
                    "smoke",
                    "--out",
                    str(smoke_dir),
                    "--warmup-rounds",
                    "1",
                    "--measure-rounds",
                    "2",
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(run_proc.returncode, 0, run_proc.stderr + run_proc.stdout)

            for filename in run_dem_extract.REQUIRED_ARTIFACT_FILES:
                self.assertTrue((smoke_dir / filename).is_file(), f"missing {filename}")

            verify_proc = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                    "verify",
                    "--dir",
                    str(smoke_dir),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(verify_proc.returncode, 0, verify_proc.stderr + verify_proc.stdout)
            self.assertIn("PASS dem-extract verify", verify_proc.stdout)
            self.assertIn("not_recorded=0", verify_proc.stdout)

            # Negative control 1: mutated fixture SHA-256 in summary.json (even with refreshed artifact hash)
            mutated_sha_dir = Path(temp_dir) / "mutated-sha"
            shutil.copytree(smoke_dir, mutated_sha_dir)
            summary_path = mutated_sha_dir / "summary.json"
            summary = json.loads(summary_path.read_text(encoding="utf-8"))
            summary["cases"][0]["fixture_sha256"] = "0" * 64
            summary_path.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            _refresh_provenance_hashes(mutated_sha_dir)

            neg_sha = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                    "verify",
                    "--dir",
                    str(mutated_sha_dir),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(neg_sha.returncode, 0)
            self.assertIn("fixture_sha256 mismatch", neg_sha.stderr)

            # Negative control 2: mismatched detector count in summary.json (even with refreshed artifact hash)
            mutated_det_dir = Path(temp_dir) / "mutated-det"
            shutil.copytree(smoke_dir, mutated_det_dir)
            summary_path = mutated_det_dir / "summary.json"
            summary = json.loads(summary_path.read_text(encoding="utf-8"))
            summary["cases"][0]["rstim_num_detectors"] = int(summary["cases"][0]["rstim_num_detectors"]) + 1
            summary_path.write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n", encoding="utf-8")
            _refresh_provenance_hashes(mutated_det_dir)

            neg_det = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                    "verify",
                    "--dir",
                    str(mutated_det_dir),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(neg_det.returncode, 0)
            self.assertIn("rstim_num_detectors", neg_det.stderr)

            # Negative control 3: not_recorded provenance field
            mutated_prov_dir = Path(temp_dir) / "mutated-prov"
            shutil.copytree(smoke_dir, mutated_prov_dir)
            prov_path = mutated_prov_dir / "provenance.json"
            prov = json.loads(prov_path.read_text(encoding="utf-8"))
            prov["cpu_model"] = {"status": "not_recorded", "reason": "simulated missing field"}
            prov_path.write_text(json.dumps(prov, indent=2, sort_keys=True) + "\n", encoding="utf-8")

            neg_prov = subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                    "verify",
                    "--dir",
                    str(mutated_prov_dir),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(neg_prov.returncode, 0)
            self.assertIn("not_recorded", neg_prov.stderr)

    def test_checked_in_release_results_verify(self) -> None:
        self.assertTrue(RELEASE_RESULTS_DIR.is_dir(), f"missing {RELEASE_RESULTS_DIR}")
        verify_proc = subprocess.run(
            [
                sys.executable,
                "-m",
                "benchmarks.rstim_vs_stim_simulator.run_dem_extract",
                "verify",
                "--dir",
                str(RELEASE_RESULTS_DIR),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(verify_proc.returncode, 0, verify_proc.stderr + verify_proc.stdout)
        self.assertIn("tier=full", verify_proc.stdout)
        self.assertIn("not_recorded=0", verify_proc.stdout)


if __name__ == "__main__":
    unittest.main()
