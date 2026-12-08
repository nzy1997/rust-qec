from copy import deepcopy
from importlib.util import find_spec
import unittest


@unittest.skipUnless(all(find_spec(name) for name in ('numpy', 'scipy', 'ldpc')),
                     'requires the native comparison environment')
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
        from contextlib import redirect_stdout
        from io import StringIO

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

    def test_replay_requires_the_audited_models_and_explicit_ldpc_method(self):
        from benchmarks.bb_circuit_bposd_compare.audit_fixed_bb144_reference import check_shard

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
