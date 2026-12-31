"""Tests for the end-to-end multi-core rsinter vs. Python Sinter benchmark."""

from __future__ import annotations

import json
import shutil
import tempfile
import unittest
from pathlib import Path

from benchmarks.rsinter_vs_sinter.run import (
    REPO_ROOT,
    fisher_exact_two_sided,
    main,
    sha256_file,
    verify_bundle,
)


def _refresh_hash(bundle_dir: Path, filename: str) -> None:
    prov_path = bundle_dir / "provenance.json"
    payload = json.loads(prov_path.read_text(encoding="utf-8"))
    hashes = payload["provenance"]["artifact_hashes"]["value"]
    for key in list(hashes):
        if Path(key).name == filename:
            hashes[key]["sha256"] = sha256_file(bundle_dir / filename)
    prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


class TestRsinterVsSinterBenchmark(unittest.TestCase):
    def test_fisher_exact_two_sided_sanity(self) -> None:
        self.assertAlmostEqual(fisher_exact_two_sided(10, 990, 10, 990), 1.0, places=6)
        self.assertAlmostEqual(fisher_exact_two_sided(0, 1000, 0, 1000), 1.0, places=6)
        self.assertLess(fisher_exact_two_sided(5, 995, 100, 900), 1e-10)

    def test_smoke_run_verify_and_negative_controls(self) -> None:
        with tempfile.TemporaryDirectory(prefix="rsinter_vs_sinter_test_") as tmp_name:
            smoke_dir = Path(tmp_name) / "smoke"
            rc = main(["--tier", "smoke", "--out", str(smoke_dir)])
            self.assertEqual(rc, 0)

            for expected in (
                "results.csv",
                "summary.json",
                "summary.md",
                "rsinter_vs_sinter.png",
                "provenance.json",
            ):
                self.assertTrue((smoke_dir / expected).is_file(), f"missing {expected}")

            self.assertEqual(main(["verify", "--dir", str(smoke_dir)]), 0)

            # Negative control 1: Perturb results.csv -> SHA-256 mismatch
            bad_hash_dir = Path(tmp_name) / "bad_hash"
            shutil.copytree(smoke_dir, bad_hash_dir)
            csv_path = bad_hash_dir / "results.csv"
            csv_path.write_text(csv_path.read_text(encoding="utf-8") + "\n", encoding="utf-8")
            errors = verify_bundle(bad_hash_dir)
            self.assertTrue(any("sha256 mismatch" in err for err in errors), errors)
            self.assertNotEqual(main(["verify", "--dir", str(bad_hash_dir)]), 0)

            # Negative control 2: Inject mismatched LER count into summary.json
            # (even after recomputing summary.json SHA-256 so Fisher check is directly exercised)
            bad_ler_dir = Path(tmp_name) / "bad_ler"
            shutil.copytree(smoke_dir, bad_ler_dir)
            summary_path = bad_ler_dir / "summary.json"
            summary = json.loads(summary_path.read_text(encoding="utf-8"))
            summary["ler_agreement"][0]["rsinter_errors"] = (
                summary["ler_agreement"][0]["rsinter_shots"] // 2
            )
            summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
            _refresh_hash(bad_ler_dir, "summary.json")
            errors = verify_bundle(bad_ler_dir)
            self.assertTrue(
                any("Fisher exact LER mismatch" in err for err in errors), errors
            )
            self.assertNotEqual(main(["verify", "--dir", str(bad_ler_dir)]), 0)

            # Negative control 3: Set a provenance field status to 'not_recorded'
            bad_prov_dir = Path(tmp_name) / "bad_prov"
            shutil.copytree(smoke_dir, bad_prov_dir)
            prov_path = bad_prov_dir / "provenance.json"
            prov = json.loads(prov_path.read_text(encoding="utf-8"))
            prov["provenance"]["cpu_model"] = {"status": "not_recorded", "value": None}
            prov_path.write_text(json.dumps(prov, indent=2) + "\n", encoding="utf-8")
            errors = verify_bundle(bad_prov_dir)
            self.assertTrue(any("not_recorded" in err for err in errors), errors)
            self.assertNotEqual(main(["verify", "--dir", str(bad_prov_dir)]), 0)

    def test_checked_in_full_bundle_verifies(self) -> None:
        full_dir = REPO_ROOT / "benchmarks/rsinter_vs_sinter/results/full"
        if not full_dir.is_dir():
            self.skipTest("checked-in full results bundle not present")
        errors = verify_bundle(full_dir)
        self.assertEqual(errors, [])


if __name__ == "__main__":
    unittest.main()
