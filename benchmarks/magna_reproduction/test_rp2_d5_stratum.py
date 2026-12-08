from fractions import Fraction
from itertools import combinations
import unittest

from rp2_d5_stratum import CHANNEL_UNITS, MovableClosure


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


if __name__ == '__main__':
    unittest.main()
