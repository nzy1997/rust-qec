import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from benchmarks.qec_code_random_window.compare_tropidist import ROOT, summarize_tropidist


class TropidistComparisonTests(unittest.TestCase):
    def test_summary_maps_memory_basis_to_opposite_error_sector(self):
        phase = {"status": "exact", "lower_bound": 7}
        bit = {"status": "exact", "lower_bound": 3}
        summary = summarize_tropidist({
            "X": [(phase, 100), (phase, 1), (phase, 4), (phase, 2)],
            "Z": [(bit, 100), (bit, 2), (bit, 2), (bit, 2)],
        })
        self.assertEqual(summary, {
            "tropidist_dz": 7, "tropidist_dx": 3,
            "tropidist_dz_certified_runs": 3, "tropidist_dx_certified_runs": 3,
            "tropidist_wall_median_s": 4,
        })

    def test_optimized_mode_fails_before_creating_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / "comparison"
            result = subprocess.run([
                sys.executable, "-O", "-m", "benchmarks.qec_code_random_window.compare_tropidist",
                "--tropidist", tmp, "--out", str(output),
            ], cwd=ROOT, capture_output=True, text=True)
            self.assertEqual(result.returncode, 2)
            self.assertIn("run without Python optimization", result.stderr)
            self.assertFalse(output.exists())
