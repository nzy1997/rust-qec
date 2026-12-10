"""Reproduce a fixed-count RP2 d5-T batch with movable detector closure."""

import argparse
from bisect import bisect_right
from collections import Counter, defaultdict
import csv
from fractions import Fraction
from functools import lru_cache
from itertools import accumulate, combinations
import json
import math
from pathlib import Path
from random import Random
import subprocess
import sys
from types import SimpleNamespace

from cultivation_statistics import as_float, real_field

CHANNEL_UNITS = 15
MAGNA_COMMIT = '56847478c840395735146ef1e1ccdc3d8aedc10f'


class WeightedBin:
    def __init__(self, channels):
        self.channels = [(site, alternative) for site, alternative, _ in channels]
        self.cumulative = (0, *accumulate(weight for _, _, weight in channels))

    def choose(self, rng):
        position = rng.randrange(self.cumulative[-1])
        return self.channels[bisect_right(self.cumulative, position) - 1]


class MovableClosure:
    def __init__(self, signatures):
        self.signatures = signatures
        self.site_weights = []
        self.overlap = Counter()
        bins = defaultdict(list)
        for site, alternatives in enumerate(signatures):
            weight, remainder = divmod(CHANNEL_UNITS, len(alternatives))
            if remainder:
                raise ValueError('channel count must divide the 15 physical-channel units')
            masses = Counter()
            for alternative, signature in enumerate(alternatives):
                masses[signature] += weight
                bins[signature].append((site, alternative, weight))
            self.site_weights.append(masses)
            for left, right in combinations(sorted(masses), 2):
                self.overlap[left, right] += masses[left] * masses[right]
            for signature, mass in masses.items():
                self.overlap[signature, signature] += mass * mass
        # Insertion order is part of the seeded draw stream.
        self.bins = {signature: WeightedBin(rows) for signature, rows in bins.items()}

    @lru_cache(maxsize=16384)
    def matching(self, parity):
        if not parity:
            return tuple((signature, signature) for signature in self.bins)
        return tuple((left, right) for left in self.bins
                     if left < (right := left ^ parity) and right in self.bins)

    def candidates(self, parity, excluded):
        removed = Counter()
        for site in excluded:
            removed.update(self.site_weights[site])
        total = 0
        groups = []
        for left, right in self.matching(parity):
            first, second = self.bins[left], self.bins[right]
            first_mass = first.cumulative[-1] - removed[left]
            second_mass = second.cumulative[-1] - removed[right]
            if not first_mass or not second_mass:
                continue
            diagonal = self.overlap[left, right]
            if diagonal and removed[left] and removed[right]:
                diagonal -= sum(self.site_weights[site][left] * self.site_weights[site][right]
                                for site in excluded)
            mass = first_mass * second_mass - diagonal
            if left == right:
                if mass % 2 != 0:
                    raise ValueError(f'expected even self-pair mass, got {mass}')
                mass //= 2
            if mass:
                total += mass
                groups.append((total, first, second))
        return total, groups

    def parity(self, faults):
        result = 0
        for site, alternative in faults:
            result ^= self.signatures[site][alternative]
        return result

    def positive_likelihood(self, faults):
        """Physical/proposal ratio conditional on K, for a passing pattern."""
        if self.parity(faults) != 0:
            raise ValueError('positive_likelihood requires a detector-closing fault pattern')
        count = len(faults)
        denominator = math.comb(len(self.signatures) - count + 2, 2) * CHANNEL_UNITS**2
        mixture = Fraction(0)
        for first, second in combinations(range(count), 2):
            prefix_sites = tuple(site for i, (site, _) in enumerate(faults) if i not in (first, second))
            # The full pattern closes, so prefix and tail have the same parity.
            parity = self.parity((faults[first], faults[second]))
            mass, _ = self.candidates(parity, prefix_sites)
            mixture += Fraction(1, 20) + Fraction(19 * denominator, 20 * mass)
        return math.comb(count, 2) / mixture

    def sample(self, count, seed, draws):
        rng = Random(seed)
        tail_rng = Random(seed ^ 0x69ba539)
        sites = range(len(self.signatures))
        cases = {}
        passing = []
        controls = set()
        for draw in range(draws):
            occupied = rng.sample(sites, count)
            excluded = tuple(occupied[:-2])
            prefix = tuple((site, rng.randrange(len(self.signatures[site]))) for site in excluded)
            parity = self.parity(prefix)
            mass, groups = self.candidates(parity, excluded)
            if mass and tail_rng.randrange(20):
                index = bisect_right(groups, tail_rng.randrange(mass), key=lambda row: row[0])
                _, first, second = groups[index]
                while True:
                    left, right = first.choose(tail_rng), second.choose(tail_rng)
                    if left[0] != right[0] and left[0] not in excluded and right[0] not in excluded:
                        tail = left, right
                        break
            else:
                tail = tuple((site, tail_rng.randrange(len(self.signatures[site])))
                             for site in occupied[-2:])
            faults = tuple(sorted((*prefix, *tail)))
            if self.parity(tail) == parity:
                passing.append((draw, cases.setdefault(faults, len(cases))))
            elif draw % 997 == 0:
                controls.add(cases.setdefault(faults, len(cases)))
        return list(cases), passing, controls


def public_scorer(input_dir, catalog):
    """Use the installed native extension from the same public Magna checkout."""
    repo = input_dir.parents[1]
    commit = subprocess.check_output(['git', '-C', str(repo), 'rev-parse', 'HEAD'], text=True)
    if commit.strip() != MAGNA_COMMIT:
        raise ValueError('public Magna replay requires the pinned source checkout')
    sys.path.insert(0, str(repo / 'core'))
    from magna import _native, compile_circuit

    compiled = compile_circuit(input_dir / 'physical.magna', task=input_dir / 'task.json',
                               options={'history_sampler': 'affine_support',
                                        'max_path_bits': 65536, 'max_doubled_path_bits': 131072,
                                        'max_quotient_rank': 12, 'max_terms': 4096})
    native = _native.file_noise_actions(compiled.noise_schedule._native_plan)
    actions = {}
    for category, group in zip(catalog, native, strict=True):
        for channel, (operation, paulis) in zip(category['alternatives'], group, strict=True):
            if operation == 'report' or sorted(map(tuple, channel['pauli'])) != sorted(paulis):
                raise ValueError('public Magna and Rust disagree on a catalogued fault action')
        actions[category['site']] = group

    def verify(faults, rust_score):
        noise = SimpleNamespace(_actions=tuple(actions[site][channel] for site, channel in faults),
                                report_flips=(), likelihood_ratio=(1, 1))
        exact = compiled.sample(Random(123), noise=noise)['exact']
        for field in ('acceptance', 'error'):
            score = exact[field]
            actual = [Fraction(c) * Fraction(2)**score['power'] for c in score['coefficients']]
            key = 'accepted' if field == 'acceptance' else field
            if actual != list(map(Fraction, rust_score[key])):
                raise ValueError(f'public Magna score differs on {faults}: {field}')
    return verify


def run(binary, input_dir, count, seed, draws, verify_magna):
    command = [str(binary), str(input_dir)]
    catalog = json.loads(subprocess.check_output(command + ['catalog']))['categories']
    sites = [entry['site'] for entry in catalog]
    if sites != sorted(set(sites)) or len(sites) != 2405:
        raise ValueError('unexpected RP2 d5-T catalog')
    signatures = [[sum(1 << d for d in channel['detectors']) for channel in site['alternatives']]
                  for site in catalog]
    proposal = MovableClosure(signatures)
    cases, passing, controls = proposal.sample(count, seed, draws)
    prescribed = [[(sites[site], channel) for site, channel in faults] for faults in cases]
    inputs = ''.join(json.dumps(faults) + '\n' for faults in prescribed)
    scores = [json.loads(line) for line in subprocess.check_output(
        command + ['score'], input=inputs, text=True).splitlines()]
    if len(scores) != len(cases):
        raise ValueError('the Rust scorer returned a different number of cases')
    if any(any(map(Fraction, scores[i]['accepted'] + scores[i]['error'])) for i in controls):
        raise ValueError('a detector-rejected control had nonzero full-T mass')

    verify = public_scorer(input_dir, catalog) if verify_magna else None
    weighted = {}
    hits = []
    for draw, index in passing:
        if index not in weighted:
            error = as_float(real_field(scores[index]['error']))
            if error < 0:
                raise ValueError('the Rust scorer returned a negative full-T error mass')
            weighted[index] = error * float(proposal.positive_likelihood(cases[index])) if error else 0
            if error and verify:
                verify(prescribed[index], scores[index])
        if weighted[index]:
            hits.append({'draw': draw, 'faults': prescribed[index], **scores[index],
                         'weighted_score': weighted[index]})
    values = [hit['weighted_score'] for hit in hits]
    return {'faults': count, 'seed': seed, 'draws': draws, 'positive': len(hits),
            'weighted_sum': math.fsum(values), 'weighted_sum_squares': math.fsum(v*v for v in values),
            'largest_weighted_score': max(values, default=0.0), 'hits': hits}


def check_receipt(path, result):
    identity = ('faults', 'seed', 'draws')
    with path.open(newline='') as stream:
        matches = [row for row in csv.DictReader(stream)
                   if all(int(row[key]) == result[key] for key in identity)]
    if not matches:
        raise ValueError(
            f'no benchmark receipt row matched faults={result["faults"]}, '
            f'seed={result["seed"]}, draws={result["draws"]}'
        )
    if len(matches) > 1:
        raise ValueError(
            f'multiple ({len(matches)}) benchmark receipt rows matched '
            f'faults={result["faults"]}, seed={result["seed"]}, draws={result["draws"]}'
        )
    expected_positive = int(matches[0]['positive'])
    if expected_positive != result['positive']:
        raise ValueError(
            f'the benchmark receipt positive hit count differs: '
            f'expected {expected_positive}, got {result["positive"]}'
        )
    for key in ('weighted_sum', 'weighted_sum_squares', 'largest_weighted_score'):
        expected_value = float(matches[0][key])
        if not math.isclose(result[key], expected_value, rel_tol=1e-12):
            raise ValueError(
                f'the benchmark receipt {key} differs: expected {expected_value}, got {result[key]}'
            )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scorer', type=Path, help='built paper_cultivation_rp2_replay binary')
    parser.add_argument('input', type=Path, help='public Magna examples/rp2-d5 directory')
    parser.add_argument('count', type=int, choices=range(4, 27))
    parser.add_argument('seed', type=int)
    parser.add_argument('draws', type=int)
    parser.add_argument('--verify-magna', action='store_true', help='replay positive scores with public Magna')
    parser.add_argument('--check-receipt', type=Path, help='check the moments against the per-seed CSV')
    args = parser.parse_args()
    if not 1 <= args.draws <= 1 << 20:
        parser.error('draws must be in 1..1048576')
    result = run(args.scorer.resolve(), args.input.resolve(), args.count, args.seed,
                 args.draws, args.verify_magna)
    if args.check_receipt:
        check_receipt(args.check_receipt, result)
    print(json.dumps(result))


if __name__ == '__main__':
    main()
