from contextlib import redirect_stdout
from copy import deepcopy
from importlib.util import find_spec
from io import StringIO
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from benchmarks.bb_circuit_bposd_compare.audit_fixed_bb144_reference import (
    check_shard,
    group_columns,
)


class FixedBb144PureAuditTests(unittest.TestCase):
    def test_replay_requires_the_audited_models_and_explicit_ldpc_method(self):
        audited = {'x_model': {'channel_probs': [0.003]}, 'z_model': {}}
        shard = dict(deepcopy(audited), code_id='bb144', num_cycles=12, physical_error_rate=0.003,
                     max_bp_iterations=10000, osd_order=7, osd_method='ldpc_osd_cs')
        check_shard(shard, audited)
        shard['x_model']['channel_probs'] = [0.002]
        with self.assertRaisesRegex(ValueError, 'replay model differs'):
            check_shard(shard, audited)
        shard['x_model'] = audited['x_model']
        for method in ('legacy_combination_sweep', None):
            shard['osd_method'] = method
            with self.assertRaisesRegex(ValueError, 'expected .* LDPC OSD-CS'):
                check_shard(shard, audited)

    def test_group_columns_rejects_off_grid_probability_and_bad_zero_column_count(self):
        with self.assertRaisesRegex(ValueError, 'outside the BB144 fault probability grid'):
            group_columns([[0], []], [0.0001, 1.0], checks=2)
        with self.assertRaisesRegex(ValueError, 'expected one all-zero augmented column'):
            group_columns([[0]], [0.003 / 15], checks=2)
        with self.assertRaisesRegex(ValueError, 'expected one all-zero augmented column'):
            group_columns([[], []], [1.0, 1.0], checks=2)

    @unittest.skipUnless(find_spec('numpy') is not None, 'requires numpy for wrapper CLI')
    def test_run_bravyi_reference_shard_validates_and_rewrites_num_trials(self):
        cmd_base = [sys.executable, '-m', 'benchmarks.bb_circuit_bposd_compare.run_bravyi_reference_shard']
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            upstream = root / 'upstream'
            upstream.mkdir()
            (upstream / 'TMP').mkdir()
            (upstream / 'TMP' / 'mydata_144_12_p_0.003_cycles_12').write_bytes(b'stub')
            (upstream / 'decoder_run.py').write_text(
                'import numpy as np\n'
                'num_trials = 50000\n'
                'val = float(np.random.uniform())\n'
                'with open("CODE_144_12_12/result", "w", encoding="utf-8") as f:\n'
                '    f.write(f"{num_trials}:{val:.12f}\\n")\n',
                encoding='utf-8',
            )

            # Reject nonpositive trials and negative seed.
            bad_trials = subprocess.run(
                cmd_base + [str(upstream), str(root / 'bad1'), '0', '7'],
                capture_output=True, text=True, check=False,
            )
            self.assertNotEqual(bad_trials.returncode, 0)
            bad_seed = subprocess.run(
                cmd_base + [str(upstream), str(root / 'bad2'), '10', '-1'],
                capture_output=True, text=True, check=False,
            )
            self.assertNotEqual(bad_seed.returncode, 0)

            # Rewrites num_trials and seeds NumPy deterministically.
            out_a = root / 'out_a'
            out_b = root / 'out_b'
            for out_dir in (out_a, out_b):
                proc = subprocess.run(
                    cmd_base + [str(upstream), str(out_dir), '17', '42'],
                    capture_output=True, text=True, check=False,
                )
                self.assertEqual(proc.returncode, 0, proc.stderr)
            result_a = (out_a / 'CODE_144_12_12' / 'result').read_text(encoding='utf-8')
            result_b = (out_b / 'CODE_144_12_12' / 'result').read_text(encoding='utf-8')
            self.assertTrue(result_a.startswith('17:'))
            self.assertEqual(result_a, result_b)

            # Reject modified upstream default num_trials.
            (upstream / 'decoder_run.py').write_text('num_trials = 100\n', encoding='utf-8')
            bad_default = subprocess.run(
                cmd_base + [str(upstream), str(root / 'bad3'), '17', '42'],
                capture_output=True, text=True, check=False,
            )
            self.assertNotEqual(bad_default.returncode, 0)
            self.assertIn('50,000 trials', bad_default.stderr)

            # Reject missing TMP model file.
            (upstream / 'decoder_run.py').write_text('num_trials = 50000\n', encoding='utf-8')
            (upstream / 'TMP' / 'mydata_144_12_p_0.003_cycles_12').unlink()
            missing_tmp = subprocess.run(
                cmd_base + [str(upstream), str(root / 'bad4'), '17', '42'],
                capture_output=True, text=True, check=False,
            )
            self.assertNotEqual(missing_tmp.returncode, 0)
            self.assertIn('decoder_setup.py', missing_tmp.stderr)


@unittest.skipUnless(all(find_spec(name) for name in ('numpy', 'scipy')),
                     'requires numpy and scipy')
class FixedBb144AuditTests(unittest.TestCase):
    def test_decoder_matrices_are_checked_in_native_column_order(self):
        from scipy.sparse import csc_matrix

        from benchmarks.bb_circuit_bposd_compare.audit_fixed_bb144_reference import audit_decoder_matrices

        rust = {'num_checks': 2, 'num_bits': 3, 'first_logical_row': 2,
                'augmented_columns': [[0, 2], [1], []], 'sparse_rows': [[0], [1]]}
        augmented = csc_matrix([[1, 0, 0], [0, 1, 0], [1, 0, 0]])
        decoder = augmented[:2, :]
        audit_decoder_matrices(rust, decoder, augmented, 'X')
        with self.assertRaisesRegex(ValueError, 'upstream decoder matrix differs'):
            audit_decoder_matrices(rust, decoder[:, [1, 0, 2]], augmented, 'X')
        rust['sparse_rows'] = [[1], [0]]
        with self.assertRaisesRegex(ValueError, 'Rust decoder matrix differs'):
            audit_decoder_matrices(rust, decoder, augmented, 'X')

    def test_augmented_alignment_uses_numeric_binary_support(self):
        from scipy.sparse import csc_matrix

        from benchmarks.bb_circuit_bposd_compare.audit_fixed_bb144_reference import audit_model

        checks = 1008
        logical_rows = list(range(checks, checks + 12))
        probabilities = [0.003 * i / 15 for i in range(1, 13)] + [1.0]
        rust = {'num_checks': checks, 'num_bits': 13, 'first_logical_row': checks,
                'augmented_columns': [[row] for row in logical_rows] + [[]],
                'sparse_rows': [[] for _ in range(checks)], 'channel_probs': probabilities}
        decoder = csc_matrix((checks, 13))

        def audit(rows, columns, data):
            augmented = csc_matrix((data, (rows, columns)), shape=(checks + 12, 13))
            with redirect_stdout(StringIO()):
                audit_model(rust, {'HX': augmented, 'HdecX': decoder, 'probX': probabilities}, 'X')

        columns = list(range(12))
        with self.subTest('ignore a stored zero in a valid matrix'):
            audit(logical_rows + [0], columns + [0], [1] * 12 + [0])
        with self.subTest('reject a missing logical bit stored as zero'):
            with self.assertRaisesRegex(ValueError, 'expected one all-zero augmented column'):
                audit(logical_rows, columns, [0] + [1] * 11)
        with self.subTest('reject a nonbinary logical coefficient'):
            with self.assertRaisesRegex(ValueError, 'augmented matrix must be binary'):
                audit(logical_rows, columns, [2] + [1] * 11)

    def test_audit_model_handles_nontrivial_basis_multi_groups_and_rank_errors(self):
        from scipy.sparse import csc_matrix

        from benchmarks.bb_circuit_bposd_compare.audit_fixed_bb144_reference import audit_model

        checks = 1008
        unit = 0.003 / 15
        # Build 12 logical-basis columns with distinct syndromes, 12 pure-syndrome anchors,
        # 2 multi-column group entries sharing (syndrome=(0,), units=2), and 1 all-zero column.
        rust_cols = (
            [[i, checks + i] for i in range(12)]
            + [[i] for i in range(12)]
            + [[0, checks + 0], [0, checks + 1]]
            + [[]]
        )
        # Reconstruct sparse_rows for rust_cols.
        sparse_rows = [[] for _ in range(checks)]
        for col_idx, support in enumerate(rust_cols):
            for row in support:
                if row < checks:
                    sparse_rows[row].append(col_idx)
        probabilities = [unit] * 12 + [4 * unit] * 12 + [2 * unit, 2 * unit] + [1.0]
        rust = {
            'num_checks': checks,
            'num_bits': len(rust_cols),
            'first_logical_row': checks,
            'augmented_columns': rust_cols,
            'sparse_rows': sparse_rows,
            'channel_probs': probabilities,
        }

        def build_upstream(logical_transform):
            rows, cols, data = [], [], []
            for col_idx, support in enumerate(rust_cols):
                syn = [r for r in support if r < checks]
                log_mask = sum(1 << (r - checks) for r in support if r >= checks)
                mapped_log = logical_transform(syn, log_mask)
                for r in syn:
                    rows.append(r)
                    cols.append(col_idx)
                    data.append(1)
                for bit in range(12):
                    if (mapped_log >> bit) & 1:
                        rows.append(checks + bit)
                        cols.append(col_idx)
                        data.append(1)
            augmented = csc_matrix((data, (rows, cols)), shape=(checks + 12, len(rust_cols)))
            return {'HX': augmented, 'HdecX': augmented[:checks, :], 'probX': probabilities}

        # Non-identity invertible logical map: cyclic bit rotation plus syndrome-0 shift.
        def invertible_map(syn, log_mask):
            rotated = ((log_mask << 1) | (log_mask >> 11)) & 0xFFF
            if 0 in syn:
                rotated ^= 0b101
            return rotated

        with self.subTest('accepts non-identity full-rank basis and multi-column groups'):
            with redirect_stdout(StringIO()):
                audit_model(rust, build_upstream(invertible_map), 'X')

        # Rank-deficient logical map (zeroes logical bit 0 across all columns).
        def rank_deficient_map(syn, log_mask):
            return log_mask & ~1

        with self.subTest('rejects rank-deficient logical basis map'):
            with self.assertRaisesRegex(ValueError, 'logical basis map does not have rank 12'):
                with redirect_stdout(StringIO()):
                    audit_model(rust, build_upstream(rank_deficient_map), 'X')

        # Inconsistent linear map: break linearity on a dependent column.
        inconsistent_upstream = build_upstream(invertible_map)
        # Add an extra unique column equal to col 0 XOR col 1 (syndromes (0,1), logicals 0^1)
        # whose upstream logical bit disagrees with the linear sum.
        rust_inc = deepcopy(rust)
        rust_inc['augmented_columns'].append([0, 1, checks + 0, checks + 1])
        rust_inc['sparse_rows'][0].append(len(rust_cols))
        rust_inc['sparse_rows'][1].append(len(rust_cols))
        rust_inc['num_bits'] += 1
        rust_inc['channel_probs'].append(3 * unit)

        rows, cols, data = [], [], []
        for col_idx, support in enumerate(rust_inc['augmented_columns']):
            syn = [r for r in support if r < checks]
            log_mask = sum(1 << (r - checks) for r in support if r >= checks)
            mapped = invertible_map(syn, log_mask)
            if col_idx == len(rust_cols):
                mapped ^= 1  # Break GF(2) consistency!
            for r in syn:
                rows.append(r)
                cols.append(col_idx)
                data.append(1)
            for bit in range(12):
                if (mapped >> bit) & 1:
                    rows.append(checks + bit)
                    cols.append(col_idx)
                    data.append(1)
        aug_inc = csc_matrix((data, (rows, cols)), shape=(checks + 12, rust_inc['num_bits']))
        with self.subTest('rejects inconsistent logical basis map'):
            with self.assertRaisesRegex(ValueError, 'inconsistent logical basis map'):
                with redirect_stdout(StringIO()):
                    audit_model(
                        rust_inc,
                        {'HX': aug_inc, 'HdecX': aug_inc[:checks, :], 'probX': rust_inc['channel_probs']},
                        'X',
                    )
