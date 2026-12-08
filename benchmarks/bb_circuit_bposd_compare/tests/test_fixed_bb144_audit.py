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
