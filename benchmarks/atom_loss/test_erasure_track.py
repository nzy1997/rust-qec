"""Unit tests and negative controls for the atom-loss & delayed-erasure benchmark track."""

import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path

from benchmarks.atom_loss.erasure_track import (
    PROVENANCE_REQUIRED_FIELDS,
    sha256_file,
    verify_erasure_track,
)


CHECKED_BUNDLE = Path("benchmarks/atom_loss/results/erasure-track")


def _reseal_bundle(bundle_dir: Path) -> None:
    prov_path = bundle_dir / "provenance.json"
    payload = json.loads(prov_path.read_text(encoding="utf-8"))
    hashes = payload["provenance"]["artifact_hashes"]["value"]
    updated = {}
    for rel_path in hashes:
        name = Path(rel_path).name
        updated[name] = {"sha256": sha256_file(bundle_dir / name)}
    payload["provenance"]["artifact_hashes"]["value"] = updated
    prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


class ErasureTrackTest(unittest.TestCase):
    def _copy_checked_bundle(self, tmpdir: str) -> Path:
        if not CHECKED_BUNDLE.is_dir():
            self.skipTest("checked erasure-track bundle not yet generated")
        dest = Path(tmpdir) / "erasure-track"
        shutil.copytree(CHECKED_BUNDLE, dest)
        _reseal_bundle(dest)
        return dest

    def test_checked_bundle_passes_with_zero_not_recorded_fields(self) -> None:
        if not CHECKED_BUNDLE.is_dir():
            self.skipTest("checked erasure-track bundle not yet generated")
        errors = verify_erasure_track(CHECKED_BUNDLE)
        self.assertEqual(errors, [])

        payload = json.loads(
            (CHECKED_BUNDLE / "provenance.json").read_text(encoding="utf-8")
        )
        prov = payload["provenance"]
        for field in PROVENANCE_REQUIRED_FIELDS:
            self.assertIn(field, prov)
            if field != "schema_version":
                self.assertEqual(prov[field]["status"], "recorded")

    def test_negative_control_erasure_stripped_decoder_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._copy_checked_bundle(tmpdir)
            summary_path = bundle / "summary.json"
            summary = json.loads(summary_path.read_text(encoding="utf-8"))
            # Replace conditioned native decoder at p_loss=0.01 with erasure-unaware baseline.
            for case in summary["midswap_decoding"]:
                if case["loss_probability"] >= 0.01:
                    fixed = copy.deepcopy(case["decoders"]["pymatching-fixed"])
                    fixed["disagreements_with_native"] = 0
                    fixed["paired_native_only_wrong"] = 0
                    fixed["paired_python_only_wrong"] = 0
                    case["decoders"]["pymatching-fixed"] = fixed
                    case["decoders"]["envelope-matching"]["prediction_sha256"] = fixed["prediction_sha256"]
                    case["decoders"]["envelope-matching"]["errors"] = fixed["errors"]
                    case["decoders"]["envelope-matching"]["logical_error_rate"] = fixed["logical_error_rate"]
                    case["decoders"]["envelope-matching"]["wilson_95"] = fixed["wilson_95"]
                    case["decoders"]["envelope-matching-offline"]["prediction_sha256"] = fixed["prediction_sha256"]
                    case["decoders"]["envelope-matching-offline"]["errors"] = fixed["errors"]
                    case["decoders"]["envelope-matching-offline"]["logical_error_rate"] = fixed["logical_error_rate"]
                    case["decoders"]["envelope-matching-offline"]["wilson_95"] = fixed["wilson_95"]
            summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
            _reseal_bundle(bundle)

            errors = verify_erasure_track(bundle, repo_root=bundle)
            self.assertTrue(
                any("erasure-stripped decoder detected" in err for err in errors),
                f"expected erasure-stripped rejection, got: {errors}",
            )

    def test_negative_control_broken_workload_contract_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._copy_checked_bundle(tmpdir)
            summary_path = bundle / "summary.json"
            summary = json.loads(summary_path.read_text(encoding="utf-8"))
            summary["workload_contract"]["midswap_sampling_distances"] = [3]
            summary_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
            _reseal_bundle(bundle)

            errors = verify_erasure_track(bundle, repo_root=bundle)
            self.assertTrue(any("workload contract mismatch" in err for err in errors))

    def test_negative_control_perturbed_hash_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._copy_checked_bundle(tmpdir)
            prov_path = bundle / "provenance.json"
            payload = json.loads(prov_path.read_text(encoding="utf-8"))
            payload["provenance"]["artifact_hashes"]["value"]["summary.json"]["sha256"] = "0" * 64
            prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")

            errors = verify_erasure_track(bundle, repo_root=bundle)
            self.assertTrue(any("sha256 mismatch" in err for err in errors))

    def test_negative_control_not_recorded_provenance_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            bundle = self._copy_checked_bundle(tmpdir)
            prov_path = bundle / "provenance.json"
            payload = json.loads(prov_path.read_text(encoding="utf-8"))
            payload["provenance"]["cpu_model"] = {
                "status": "not_recorded",
                "reason": "test",
            }
            prov_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")

            errors = verify_erasure_track(bundle, repo_root=bundle)
            self.assertTrue(any("provenance.cpu_model" in err for err in errors))


if __name__ == "__main__":
    unittest.main()
