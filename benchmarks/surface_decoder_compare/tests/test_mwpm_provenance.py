import json
import shutil
import tempfile
import unittest
from pathlib import Path

from benchmarks.surface_decoder_compare.mwpm_provenance import (
    PROVENANCE_REQUIRED_FIELDS,
    build_provenance_record,
    summarize_mwpm_rows,
    verify_mwpm_bundle,
)
from benchmarks.surface_decoder_compare.run_compare import write_results
from benchmarks.surface_decoder_compare.schema import ResultRow, TIER_CONFIGS


def _sample_rows() -> list[ResultRow]:
    return [
        ResultRow(
            tier="smoke",
            decoder="rmatching",
            backend="native",
            distance=3,
            rounds=3,
            p=0.005,
            seed=12345,
            num_dets=24,
            num_obs=1,
            shots_budget=2000,
            errors_budget=20,
            shots_used=2000,
            logical_errors=10,
            logical_error_rate=0.005,
            compile_us=250.0,
            total_decode_us=900.0,
            decode_us_per_shot=0.45,
            status="ok",
            error="",
        ),
        ResultRow(
            tier="smoke",
            decoder="pymatching",
            backend="native",
            distance=3,
            rounds=3,
            p=0.005,
            seed=12345,
            num_dets=24,
            num_obs=1,
            shots_budget=2000,
            errors_budget=20,
            shots_used=2000,
            logical_errors=11,
            logical_error_rate=0.0055,
            compile_us=210.0,
            total_decode_us=300.0,
            decode_us_per_shot=0.15,
            status="ok",
            error="",
        ),
    ]


class MwpmProvenanceTest(unittest.TestCase):
    def _make_valid_bundle(self, root: Path) -> Path:
        rows = _sample_rows()
        csv_path = root / "results.csv"
        write_results(rows, csv_path)
        summary = summarize_mwpm_rows(rows)
        summary_path = root / "summary.json"
        summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
        md_path = root / "summary.md"
        md_path.write_text("# Summary\n", encoding="utf-8")
        record = build_provenance_record(
            tier_name="smoke",
            tier=TIER_CONFIGS["smoke"],
            distances=(3,),
            p_values=(0.005,),
            seed=12345,
            batch_size=256,
            commands=["python3 -m benchmarks.surface_decoder_compare.mwpm_provenance run --tier smoke"],
            artifact_paths=[csv_path, summary_path, md_path],
            repo_root=root,
        )
        (root / "provenance.json").write_text(
            json.dumps(record, indent=2) + "\n", encoding="utf-8"
        )
        return root

    def test_valid_bundle_passes_with_zero_not_recorded_fields(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._make_valid_bundle(Path(tmpdir))
            errors = verify_mwpm_bundle(bundle, repo_root=bundle)
            self.assertEqual(errors, [])

            payload = json.loads((bundle / "provenance.json").read_text(encoding="utf-8"))
            prov = payload["provenance"]
            for field in PROVENANCE_REQUIRED_FIELDS:
                self.assertIn(field, prov)
                if field != "schema_version":
                    self.assertEqual(prov[field]["status"], "recorded")

    def test_negative_control_perturbed_hash_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._make_valid_bundle(Path(tmpdir))
            prov_path = bundle / "provenance.json"
            payload = json.loads(prov_path.read_text(encoding="utf-8"))
            payload["provenance"]["artifact_hashes"]["value"]["results.csv"]["sha256"] = "0" * 64
            prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")

            errors = verify_mwpm_bundle(bundle, repo_root=bundle)
            self.assertTrue(any("sha256 mismatch" in err for err in errors))

    def test_negative_control_missing_cpu_model_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._make_valid_bundle(Path(tmpdir))
            prov_path = bundle / "provenance.json"
            payload = json.loads(prov_path.read_text(encoding="utf-8"))
            del payload["provenance"]["cpu_model"]
            prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")

            errors = verify_mwpm_bundle(bundle, repo_root=bundle)
            self.assertTrue(any("cpu_model" in err for err in errors))

    def test_negative_control_not_recorded_field_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._make_valid_bundle(Path(tmpdir))
            prov_path = bundle / "provenance.json"
            payload = json.loads(prov_path.read_text(encoding="utf-8"))
            payload["provenance"]["os"] = {
                "status": "not_recorded",
                "reason": "test",
            }
            prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")

            errors = verify_mwpm_bundle(bundle, repo_root=bundle)
            self.assertTrue(any("provenance.os" in err for err in errors))

    def test_checked_in_mwpm_full_bundle_if_present_is_valid(self) -> None:
        full_dir = Path("benchmarks/surface_decoder_compare/results/mwpm-full")
        if full_dir.is_dir():
            self.assertEqual(verify_mwpm_bundle(full_dir), [])


if __name__ == "__main__":
    unittest.main()
