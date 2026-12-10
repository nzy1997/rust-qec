from fractions import Fraction
from itertools import combinations, product
from pathlib import Path
import tempfile
import unittest

from rp2_d5_stratum import CHANNEL_UNITS, MovableClosure, check_receipt


def exact_physical_and_proposal_probs(signatures, count):
    """Brute-force physical and proposal probabilities over all K-site patterns."""
    num_sites = len(signatures)
    proposal = MovableClosure(signatures)
    site_choose_prefix = Fraction(1, math_comb(num_sites, count - 2))
    tail_pair_choose = Fraction(1, math_comb(num_sites - count + 2, 2))
    physical = {}
    proposed = {}
    for sites in combinations(range(num_sites), count):
        base_prob = Fraction(1, math_comb(num_sites, count))
        for channels in product(*(range(len(signatures[s])) for s in sites)):
            faults = tuple(zip(sites, channels))
            prob = base_prob
            for s, c in faults:
                prob *= Fraction(1, len(signatures[s]))
            physical[faults] = prob
            proposed[faults] = Fraction(0)

    for prefix_sites in combinations(range(num_sites), count - 2):
        prefix_site_prob = site_choose_prefix
        excluded = tuple(prefix_sites)
        eligible = [s for s in range(num_sites) if s not in excluded]
        for prefix_channels in product(*(range(len(signatures[s])) for s in prefix_sites)):
            prefix = tuple(zip(prefix_sites, prefix_channels))
            prefix_prob = prefix_site_prob
            for s, c in prefix:
                prefix_prob *= Fraction(1, len(signatures[s]))
            parity = proposal.parity(prefix)
            mass, _ = proposal.candidates(parity, excluded)
            for left_site, right_site in combinations(eligible, 2):
                for left_ch, right_ch in product(
                    range(len(signatures[left_site])),
                    range(len(signatures[right_site])),
                ):
                    tail_weight = (
                        (CHANNEL_UNITS // len(signatures[left_site]))
                        * (CHANNEL_UNITS // len(signatures[right_site]))
                    )
                    ordinary = tail_pair_choose * Fraction(
                        1, len(signatures[left_site]) * len(signatures[right_site])
                    )
                    if mass:
                        closing = (
                            Fraction(tail_weight, mass)
                            if (signatures[left_site][left_ch] ^ signatures[right_site][right_ch]) == parity
                            else Fraction(0)
                        )
                        tail_prob = Fraction(1, 20) * ordinary + Fraction(19, 20) * closing
                    else:
                        tail_prob = ordinary
                    faults = tuple(sorted((*prefix, (left_site, left_ch), (right_site, right_ch))))
                    proposed[faults] += prefix_prob * tail_prob
    return physical, proposed


def math_comb(n, k):
    result = 1
    for i in range(1, k + 1):
        result = result * (n - k + i) // i
    return result


class Rp2StratumTests(unittest.TestCase):
    def test_tail_pair_mass_matches_distinct_site_enumeration(self):
        signatures = [[0, 1, 2], [0], [1, 2, 0], [1], [2]]
        proposal = MovableClosure(signatures)
        for excluded in ((), (0,), (2, 3)):
            eligible = [site for site in range(len(signatures)) if site not in excluded]
            for parity in range(4):
                expected = sum(
                    (CHANNEL_UNITS // len(signatures[i])) * (CHANNEL_UNITS // len(signatures[j]))
                    for i, j in combinations(eligible, 2)
                    for left in signatures[i] for right in signatures[j] if left ^ right == parity
                )
                with self.subTest(excluded=excluded, parity=parity):
                    self.assertEqual(proposal.candidates(parity, excluded)[0], expected)

    def test_positive_likelihood_marginalizes_every_closing_pair(self):
        proposal = MovableClosure([[0], [0], [1], [1]])
        self.assertEqual(proposal.positive_likelihood(((0, 0), (2, 0), (3, 0))),
                         Fraction(20, 39))

    def test_rejects_channel_counts_not_dividing_channel_units(self):
        with self.assertRaises(ValueError):
            MovableClosure([[0, 1]])

    def test_positive_likelihood_rejects_non_closing_pattern(self):
        proposal = MovableClosure([[0], [1], [2], [3]])
        with self.assertRaises(ValueError):
            proposal.positive_likelihood(((0, 0), (1, 0), (2, 0)))

    def test_positive_likelihood_matches_exact_ratio_heterogeneous_count4(self):
        # Mix 1, 3, 5, and 15 alternatives per site with duplicate signatures.
        signatures = [
            [0],
            [0, 1, 1],
            [0, 1, 2, 2, 3],
            [1, 2, 3],
            [i % 4 for i in range(15)],
        ]
        proposal = MovableClosure(signatures)
        physical, proposed = exact_physical_and_proposal_probs(signatures, count=4)
        checked = 0
        for faults, phys in physical.items():
            if proposal.parity(faults) == 0:
                checked += 1
                self.assertEqual(
                    proposal.positive_likelihood(faults),
                    phys / proposed[faults],
                )
        self.assertGreater(checked, 0)

    def test_sample_distinct_sites_classification_and_unbiased_estimator(self):
        signatures = [
            [0],
            [0, 1, 1],
            [0, 1, 2, 2, 3],
            [1, 2, 3],
            [2, 3, 0],
        ]
        proposal = MovableClosure(signatures)
        physical, _ = exact_physical_and_proposal_probs(signatures, count=4)
        exact_closing_prob = float(
            sum(prob for faults, prob in physical.items() if proposal.parity(faults) == 0)
        )

        draws = 4000
        cases, passing, controls = proposal.sample(count=4, seed=20261210, draws=draws)
        self.assertEqual(len(cases), len(set(cases)))
        for faults in cases:
            self.assertEqual(len(faults), 4)
            sites = [s for s, _ in faults]
            self.assertEqual(sites, sorted(set(sites)))
            for s, ch in faults:
                self.assertTrue(0 <= ch < len(signatures[s]))
        for _, idx in passing:
            self.assertEqual(proposal.parity(cases[idx]), 0)
        for idx in controls:
            self.assertNotEqual(proposal.parity(cases[idx]), 0)

        estimate = sum(float(proposal.positive_likelihood(cases[idx])) for _, idx in passing) / draws
        self.assertAlmostEqual(estimate, exact_closing_prob, delta=0.025)

    def test_sample_falls_back_when_no_closing_pair_exists(self):
        # Every 3-site subset has nonzero parity (1^2^4=7, etc.), so mass == 0 always.
        proposal = MovableClosure([[1], [2], [4], [8]])
        cases, passing, controls = proposal.sample(count=3, seed=7, draws=2000)
        self.assertEqual(passing, [])
        self.assertGreater(len(controls), 0)
        self.assertEqual(len(cases), len(controls))

    def test_check_receipt_validates_and_rejects_mismatches(self):
        header = 'faults,seed,draws,positive,weighted_sum,weighted_sum_squares,largest_weighted_score\n'
        row = '4,101,1000,2,1.5,1.25,1.0\n'
        result = {
            'faults': 4,
            'seed': 101,
            'draws': 1000,
            'positive': 2,
            'weighted_sum': 1.5,
            'weighted_sum_squares': 1.25,
            'largest_weighted_score': 1.0,
        }
        with tempfile.TemporaryDirectory() as tmp:
            csv_path = Path(tmp) / 'strata.csv'
            csv_path.write_text(header + row, encoding='utf-8')
            check_receipt(csv_path, result)

            with self.assertRaisesRegex(ValueError, 'no benchmark receipt row matched'):
                check_receipt(csv_path, {**result, 'seed': 999})

            with self.assertRaisesRegex(ValueError, 'positive hit count differs'):
                check_receipt(csv_path, {**result, 'positive': 3})

            with self.assertRaisesRegex(ValueError, 'weighted_sum differs'):
                check_receipt(csv_path, {**result, 'weighted_sum': 1.6})

            csv_path.write_text(header + row + row, encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'multiple'):
                check_receipt(csv_path, result)


if __name__ == '__main__':
    unittest.main()
