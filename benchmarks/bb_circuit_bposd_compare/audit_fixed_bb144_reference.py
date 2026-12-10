"""Align the native fixed BB144 models and replay optional Rust shot exports."""

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import pickle


def group_columns(columns, probabilities, checks):
    grouped = defaultdict(list)
    invisible_weights = []
    unit = 0.003 / 15
    for support, probability in zip(columns, probabilities, strict=True):
        syndrome = tuple(int(i) for i in support if i < checks)
        logical = sum(1 << (int(i) - checks) for i in support if i >= checks)
        if not syndrome and not logical:
            invisible_weights.append(probability)
            continue
        units = round(probability / unit)
        if abs(probability - unit * units) >= 1e-12:
            raise ValueError('channel weight is outside the BB144 fault probability grid')
        grouped[syndrome, units].append(logical)
    if len(invisible_weights) != 1:
        raise ValueError('expected one all-zero augmented column')
    return grouped, invisible_weights[0]


def reduce_label(vector, label, pivots):
    while vector:
        pivot = vector.bit_length() - 1
        if pivot not in pivots:
            break
        basis, value = pivots[pivot]
        vector ^= basis
        label ^= value
    return vector, label


def map_label(vector, pivots):
    remainder, label = reduce_label(vector, 0, pivots)
    if remainder:
        raise ValueError('augmented vector is outside the fitted BB144 column span')
    return label


def positions_to_mask(positions):
    return sum(1 << int(i) for i in positions)


def audit_decoder_matrices(rust, upstream_decoder, matrix, axis):
    checks = rust['num_checks']
    decoder = upstream_decoder.tocsr(copy=True)
    decoder.sum_duplicates()
    decoder.eliminate_zeros()
    decoder.sort_indices()
    prefix = matrix[:checks, :].tocsr()
    if decoder.shape != (checks, rust['num_bits']) or (decoder != prefix).nnz:
        raise ValueError(f'{axis}: upstream decoder matrix differs from the augmented detector rows')

    expected = [[] for _ in range(checks)]
    for column, support in enumerate(rust['augmented_columns']):
        for row in support:
            if row < checks:
                expected[row].append(column)
    if rust['sparse_rows'] != expected or rust['first_logical_row'] != checks:
        raise ValueError(f'{axis}: Rust decoder matrix differs from the augmented detector rows')


def audit_model(rust, upstream, axis):
    import numpy as np

    checks = rust['num_checks']
    matrix = upstream[f'H{axis}'].tocsc(copy=True)
    if checks != 1008 or matrix.shape != (checks + 12, rust['num_bits']):
        raise ValueError(f'{axis}: unexpected BB144 model dimensions')
    matrix.sum_duplicates()
    matrix.eliminate_zeros()
    matrix.sort_indices()
    if np.any(matrix.data != 1):
        raise ValueError(f'{axis}: augmented matrix must be binary')
    audit_decoder_matrices(rust, upstream[f'Hdec{axis}'], matrix, axis)
    column_indices = np.split(matrix.indices, matrix.indptr[1:-1])
    left, rust_zero = group_columns(rust['augmented_columns'], rust['channel_probs'], checks)
    right, upstream_zero = group_columns(column_indices, upstream[f'prob{axis}'], checks)
    if {key: len(v) for key, v in left.items()} != {key: len(v) for key, v in right.items()}:
        raise ValueError(f'{axis}: syndrome support or grouped channel weight mismatch')

    pivots = {}
    for (syndrome, units), labels in left.items():
        if len(labels) == 1:
            vector = positions_to_mask(syndrome) | (labels[0] << checks)
            remainder, label = reduce_label(vector, right[syndrome, units][0], pivots)
            if remainder:
                pivots[remainder.bit_length() - 1] = remainder, label
            elif label:
                raise ValueError(f'{axis}: inconsistent logical basis map')

    for (syndrome, units), labels in left.items():
        base = positions_to_mask(syndrome)
        aligned = Counter(map_label(base | (label << checks), pivots) for label in labels)
        if aligned != Counter(right[syndrome, units]):
            raise ValueError(f'{axis}: augmented columns differ after logical alignment')

    logical_pivots = {}
    for i in range(12):
        image = map_label(1 << (checks + i), pivots)
        remainder, _ = reduce_label(image, 0, logical_pivots)
        if not remainder:
            raise ValueError(f'{axis}: logical basis map does not have rank 12')
        logical_pivots[remainder.bit_length() - 1] = remainder, 0
    print(json.dumps({'axis': axis, 'aligned_columns': rust['num_bits'] - 1, 'logical_rank': 12,
                      'rust_all_zero_weight': rust_zero, 'upstream_all_zero_weight': upstream_zero}),
          flush=True)
    return checks, pivots


def upstream_succeeds(trial, axis, model, decoder, transform):
    import numpy as np

    checks, pivots = transform
    syndrome = np.asarray(trial[f'{axis.lower()}_syndrome'], dtype=np.uint8)
    logical = trial[f'{axis.lower()}_logical']
    vector = positions_to_mask(syndrome.nonzero()[0]) | (
        positions_to_mask(i for i, bit in enumerate(logical) if bit) << checks)
    decoder.decode(syndrome)
    corrected = (model[f'H{axis}'] @ decoder.osdw_decoding) % 2
    if not np.array_equal(corrected[:checks], syndrome):
        raise ValueError(f'{axis}: upstream correction does not satisfy the syndrome')
    return positions_to_mask(corrected[checks:checks + 12].nonzero()[0]) == map_label(vector, pivots)


def build_upstream_decoders(upstream):
    from ldpc import bposd_decoder

    return {
        axis: bposd_decoder(upstream[f'Hdec{axis}'], channel_probs=upstream[f'prob{axis}'],
                            max_iter=10000, bp_method='ms', ms_scaling_factor=0,
                            osd_method='osd_cs', osd_order=7)
        for axis in ('Z', 'X')
    }


def replay(data, upstream, transforms, decoders=None):
    if decoders is None:
        decoders = build_upstream_decoders(upstream)
    outcomes = Counter()
    for trial in data['trials']:
        rust_success = (trial['z_logical_prediction'] == trial['z_logical']
                        and trial['x_logical_prediction'] == trial['x_logical'])
        upstream_success = all(upstream_succeeds(trial, axis, upstream, decoders[axis], transforms[axis])
                               for axis in ('Z', 'X'))
        outcomes[int(rust_success), int(upstream_success)] += 1
    if sum(outcomes.values()) != data['num_trials']:
        raise ValueError('trial records do not match the shard trial count')
    if outcomes[0, 0] + outcomes[0, 1] != data['rust_result']['num_failed_trials']:
        raise ValueError('Rust trial records do not match the reported failures')
    print(json.dumps({'seed': data['seed'], 'trials': data['num_trials'],
                      'both_failed': outcomes[0, 0], 'rust_only_failed': outcomes[0, 1],
                      'upstream_only_failed': outcomes[1, 0], 'both_succeeded': outcomes[1, 1]}),
          flush=True)


def check_point(data):
    if (data['code_id'], data['num_cycles'], data['physical_error_rate']) != ('bb144', 12, 0.003):
        raise ValueError('expected the BB144 fixed reproduction point')


def check_shard(shard, audited):
    check_point(shard)
    if (shard['max_bp_iterations'], shard.get('osd_method'), shard['osd_order']) != (
        10000, 'ldpc_osd_cs', 7
    ):
        raise ValueError('expected 10000 BP iterations and LDPC OSD-CS order 7 in the Rust export')
    for axis in ('x', 'z'):
        if shard[f'{axis}_model'] != audited[f'{axis}_model']:
            raise ValueError(f'{axis.upper()}: Rust replay model differs from the audited model')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('upstream_model', type=Path, help='local decoder_setup.py pickle')
    parser.add_argument('rust_model', type=Path, help='Rust --json-model-audit JSON')
    parser.add_argument('rust_shards', type=Path, nargs='*', help='Rust --json-compare-case JSON')
    args = parser.parse_args()
    with args.upstream_model.open('rb') as stream:
        upstream = pickle.load(stream)
    rust = json.loads(args.rust_model.read_bytes())
    check_point(rust)
    transforms = {axis: audit_model(rust[f'{axis.lower()}_model'], upstream, axis)
                  for axis in ('X', 'Z')}
    decoders = build_upstream_decoders(upstream) if args.rust_shards else None
    for path in args.rust_shards:
        shard = json.loads(path.read_bytes())
        check_shard(shard, rust)
        replay(shard, upstream, transforms, decoders=decoders)


if __name__ == '__main__':
    main()
