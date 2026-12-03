import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from benchmarks.qec_code_random_window.compare_tropidist import (
    ROOT,
    require_solver_success,
    summarize_tropidist,
    verify_tropidist_witnesses,
)


class TropidistComparisonTests(unittest.TestCase):
    def test_witness_validation_lifts_reduced_columns_to_original_qubits(self):
        # Qubits 0 and 1 have identical check and logical columns. Qubit 2
        # carries the logical, so reduced column 1 represents qubit 2.
        checks = ([0b011], [0b011])
        logicals = ([0b100], [0b100])
        record = {"witness": [1], "upper_bound": 1}
        results = {"X": [(record, 1)], "Z": [(record, 1)]}
        qubit_maps = {"X": [0, 2], "Z": [0, 2]}
        verify_tropidist_witnesses(results, qubit_maps, checks, logicals, 3)

        qubit_maps["X"] = [0, 1]
        with self.assertRaises(AssertionError):
            verify_tropidist_witnesses(results, qubit_maps, checks, logicals, 3)

    def test_solver_failure_reports_stderr_and_run_log(self):
        proc = subprocess.CompletedProcess(
            ["qec-code"], 1, stdout="", stderr="solver options require an ILP-enabled build\n"
        )
        with self.assertRaises(SystemExit) as error:
            require_solver_success(proc, "benchmark-output/runs.jsonl")
        self.assertIn("exit 1", str(error.exception))
        self.assertIn("solver options require an ILP-enabled build", str(error.exception))
        self.assertIn("benchmark-output/runs.jsonl", str(error.exception))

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
