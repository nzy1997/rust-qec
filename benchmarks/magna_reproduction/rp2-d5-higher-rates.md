# RP2 d5-T conditional error at higher physical rates

Issue [#1345](https://github.com/nzy1997/rust-qec/issues/1345) records an
approximately 7.5-standard-error discrepancy at `p=0.0015` and an unresolved
Rust estimate at `p=0.002`. The historical Rust proposal misses a known
contribution at both rates. Exact enumeration gives that contribution and
quantifies how likely the historical proposal was to miss it.

## Same input and same estimand

The physical circuit, task and T target in the [sealed Rust v1 bundle][rust]
are byte-identical to the `examples/rp2-d5` files at public Magna commit
[`56847478c840395735146ef1e1ccdc3d8aedc10f`][magna]. Both independent-batch
estimates use `C = J / A`, with joint accepted-error mass `J` and physical-law
acceptance `A`. The two v1 acceptance estimates agree within 0.06 combined
standard errors at both rates. Each has 16,777,216 physical draws.

| Physical rate | Rust v1 acceptance | Author v1 acceptance | Rust v1 joint error | Author v1 joint error |
| --- | ---: | ---: | ---: | ---: |
| 0.0015 | 0.02914473 ± 0.00004103 | 0.02914136 ± 0.00004103 | (0.0144 ± 0.0144) × 10⁻¹⁰ | (1.430 ± 0.188) × 10⁻¹⁰ |
| 0.002 | 0.00898734 ± 0.00002301 | 0.00898886 ± 0.00002301 | Unresolved | (2.252 ± 0.384) × 10⁻¹⁰ |

We reproduced the full Rust histograms of the 1,048,576-draw block containing
the sole sealed Rust positive at `p=0.0015` and the first block at `p=0.002`.
The archived seeds and starting draw indices were `2026101532 / 45088768`
and `2026101542 / 0`. Exact unweighted acceptance and error agreed with the
public Magna scorer for 146 and 133 traced configurations, respectively.
The only positive, draw `45405911`, has faults `(site, channel)` equal to
`[(1267,2), (1482,1), (1740,1), (1898,0), (2033,12), (2381,0)]` in zero-based
Rust coordinates. Both engines scored acceptance and joint error as `1/256`.
The zero-fault control has zero error.

## Exact three-fault contribution and detection probability

There are 1,840 positive three-fault configurations on the pinned circuit.
The [previous exact search](rp2-d5-rare-events.md#three-fault-exact-result) gives
`J₃ = (10439/13500) p³ (1−p)²⁴⁰²`. The physical probability of an occupied set
with three categories is independent of its location. Its channel choices are
uniform within each category.

The historical Rust sampler raises the occupancy rate to `q = p + 3/2405`
and changes only the Pauli alternatives of the final two occupied categories
in circuit order. With `m` possibilities at those two categories and `t`
passing the signed detector constraints, a passing pattern receives a
probability boost of `(t + 19m)/(20t)` over the baseline channel law. Summing
that probability over the exact positive list gives
`Q(positive | K=3) = 37310111/937793218050000`, about `3.979e-8`. The unconditional
positive rate multiplies this by the binomial `Q(K=3)`.

| Physical rate | Exact joint error `J₃` | Expected three-fault positives in 67,108,864 Rust v1 draws | Probability of zero |
| --- | ---: | ---: | ---: |
| 0.0015 | 7.09024 × 10⁻¹¹ | 0.1730 | 84.12% |
| 0.002 | 5.04633 × 10⁻¹¹ | 0.0856 | 91.79% |

The exact three-fault term alone is 49.1 times the archived Rust joint point
estimate at `p=0.0015`. Its omission is expected under the archived proposal
and explains part of the difference to the author estimate. The author deposit
publishes aggregate counts and moments. The historical author driver and its
per-draw faults remain unavailable, so the exact replay compares with public
Magna and leaves the historical author sampling law unverified. [Author v1 deposit][author]

## Stratified follow-up

Using the [movable-site proposal](rp2-d5-rare-events.md#experimental-provenance-and-stratum-estimates),
we sampled conditional on each occupied count from 4 through 26. Each draw
chooses a uniformly random occupied set, a random designation of two closing
sites, and uniform Pauli alternatives within each physical noise category.
The 19/20 closing branch can replace the two designated sites with any eligible
pair. The ordinary branch preserves support. We sum proposal probabilities over
all possible designations before calculating each likelihood ratio. Every
positive draw was scored with the complete T task and replayed independently
with public Magna.

The [per-seed moments](paper/rp2-d5-higher-rates-strata.csv) retain the draw
counts and the sums of `Y` and `Y²`. Here `Y` is the full-T joint error mass
multiplied by the physical-to-proposal probability ratio conditional on the
occupied count `K`. The same conditional samples apply at both physical rates
because changing `p` changes only the occupancy law. For each `k`, pool the
sums and draw counts, then multiply the mean and standard error of `Y` by the
binomial probability of `K=k` out of 2,405 sites. The sealed Rust estimate of
`A` is independent of these draws. The primary results use fresh seeds disjoint
across strata. Their subtotal combines observed strata with the exact terms
for counts 0 through 3. The prior runs in the CSV provide a sensitivity
comparison. Their initial four- and five-fault batches shared seed IDs.

The fresh campaign completed 8,912,896 conditional draws in 93 batches and
found 506 positive scores. Public Magna agreed exactly on every positive.

| Physical rate | Measured joint subtotal | Conditional subtotal | Author v1 conditional error | Difference in combined SE | 95% upper bound on unresolved joint mass |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.0015 | (1.727 ± 0.253) × 10⁻¹⁰ | (5.927 ± 0.870) × 10⁻⁹ | (4.906 ± 0.647) × 10⁻⁹ | +0.94 | 8.51 × 10⁻¹⁰ |
| 0.002 | (1.732 ± 0.315) × 10⁻¹⁰ | (1.927 ± 0.351) × 10⁻⁸ | (2.506 ± 0.427) × 10⁻⁸ | −1.05 | 7.00 × 10⁻⁹ |

The table uses one standard error. Differences to the deposited estimates
combine the reported uncertainties in quadrature and are descriptive. The
five-fault contribution dominates the sampling variance and has an
error-contribution effective sample size of 7.72 despite 392 positives. The
subtotals include strata with observed errors plus the exact low-count terms.
For zero-hit strata, the bound uses only independent extension draws, since
the pilot informed the extension allocation. The family contains all 23
screened counts from 4 through 26. For a zero-hit stratum, the one-sided
binomial upper bound on its hit frequency at risk `0.05/23` is multiplied by
the maximum conditional weight and the physical binomial mass. The total
also includes the full physical mass above count 26. These bounds remain too
wide to certify the all-strata figures at the reported standard errors.

## Reproduction

Run the [pinned input command](rp2-d5-rare-events.md#reproduce-the-exact-check)
and use its `rp2-d5-exact3.json` output to check both physical rates.

```sh
python3 - <<'PY'
import json
from fractions import Fraction
from math import comb, exp, log1p

with open('rp2-d5-exact3.json') as stream:
    result = json.load(stream)
assert result['status'] == 'complete'
assert result['positive_configurations'] == 1840
assert result['joint_error_multiplier'] == ['10439/13500', '0', '0', '0']
hit = Fraction(result['fixed_site_positive_probability_given_three_faults'])
assert hit == Fraction(37310111, 937793218050000)
sites = result['noise_categories']
for p in (Fraction(3, 2000), Fraction(1, 500)):
    q = p + Fraction(3, sites)
    joint = Fraction(10439, 13500) * p**3 * (1 - p)**(sites - 3)
    hit_per_draw = float(comb(sites, 3) * q**3 * (1 - q)**(sites - 3) * hit)
    print(float(p), float(joint), (1 << 26) * hit_per_draw,
          exp((1 << 26) * log1p(-hit_per_draw)))
PY
```

Appending a newline to a copy of `physical.magna` must cause the Rust example
to exit nonzero before enumeration because the circuit digest changed.

### Recompute the reported subtotals and bounds

The CSV supports the reweighting calculation below. The sealed release
contains the original physical acceptance batches and the author's summaries.
The experimental sampler, replay drivers, and per-fault records reside in
local experiment artifacts. The checkout provides their per-seed moments for
reweighting and the exact three-fault enumerator.

```sh
python3 - <<'PY'
import csv
from math import comb, expm1, fsum, hypot, log, sqrt

path = 'benchmarks/magna_reproduction/paper/rp2-d5-higher-rates-strata.csv'
with open(path, newline='') as stream:
    rows = [r for r in csv.DictReader(stream) if r['campaign'] != 'prior']
assert len(rows) == 93
assert sum(int(r['draws']) for r in rows) == 8912896
assert sum(int(r['positive']) for r in rows) == 506

sites = 2405
for p, acceptance, acceptance_se in (
    (0.0015, 0.02914472675183788, 4.102934129112314e-5),
    (0.002, 0.008987337350845337, 2.300833660495743e-5),
):
    def physical_mass(k):
        return comb(sites, k) * p**k * (1 - p)**(sites - k)

    joint = (10439/13500) * p**3 * (1 - p)**(sites - 3)
    variance = 0.0
    tail_term = upper = physical_mass(27)
    for k in range(28, sites + 1):
        tail_term *= (sites - k + 1)/k * p/(1-p)
        upper += tail_term

    for k in range(4, 27):
        layer = [r for r in rows if int(r['faults']) == k]
        n = sum(int(r['draws']) for r in layer)
        mass = physical_mass(k)
        if any(int(r['positive']) for r in layer):
            scores = fsum(float(r['weighted_sum']) for r in layer)
            squares = fsum(float(r['weighted_sum_squares']) for r in layer)
            joint += mass * scores/n
            variance += mass**2 * (squares - scores*scores/n)/(n*(n-1))
        else:
            n_extension = sum(int(r['draws']) for r in layer
                              if r['campaign'] == 'extension')
            eligible = sites - k + 2
            # Sum of squared channel-signature multiplicities in units of 1/15.
            z = min(1, 26183137 / (eligible*(eligible-1)*15**2))
            upper += mass * z/(0.95 + 0.05*z) * (-expm1(log(0.05/23)/n_extension))
    conditional = joint/acceptance
    conditional_se = hypot(sqrt(variance), conditional*acceptance_se)/acceptance
    print(p, joint, sqrt(variance), conditional, conditional_se, upper)
PY
```

[author]: https://doi.org/10.5281/zenodo.23386778
[magna]: https://github.com/itpyi/magna/tree/56847478c840395735146ef1e1ccdc3d8aedc10f/examples/rp2-d5
[rust]: https://github.com/nzy1997/rust-qec/releases/tag/magna-paper-2610.22315-v1
