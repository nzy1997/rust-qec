# Surface-Code MWPM Decoder Comparison (full)

Paired `rmatching` (Rust) versus `PyMatching` (Python/C++) comparison on identical
Stim-generated rotated surface-code memory-X `.dem` and bit-packed syndrome streams.

## Environment

- **Date (UTC):** `2026-12-28T01:28:16Z`
- **Source commit:** `85f1f479c4ca7a1cd444ab65383be881887ef772`
- **OS:** `macOS 27.3.1 (build 26C91)`
- **CPU:** `Apple M4`
- **Rust:** `rustc 1.93.1 (01f6ddf75 2026-02-11) (Homebrew)`
- **Python:** `Python 3.14.7`
- **Build profile:** `release`

## Speed and Logical Error Rate Summary

| d | r | p | rmatching LER | PyMatching LER | Fisher p | rmatching us/shot | rmatching shots/s | PyMatching us/shot | PyMatching shots/s |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3 | 3 | 0.002 | 0.00130 (13/10000) | 0.00130 (13/10000) | 1.0000 | 0.123 | 8,145,783 | 0.173 | 5,791,796 |
| 3 | 3 | 0.005 | 0.00570 (57/10000) | 0.00570 (57/10000) | 1.0000 | 0.249 | 4,018,151 | 0.256 | 3,900,537 |
| 3 | 3 | 0.010 | 0.02243 (201/8960) | 0.02243 (201/8960) | 1.0000 | 0.467 | 2,139,406 | 0.452 | 2,213,643 |
| 5 | 5 | 0.002 | 0.00040 (4/10000) | 0.00040 (4/10000) | 1.0000 | 0.728 | 1,373,233 | 0.567 | 1,763,799 |
| 5 | 5 | 0.005 | 0.00440 (44/10000) | 0.00440 (44/10000) | 1.0000 | 1.534 | 651,967 | 1.016 | 984,050 |
| 5 | 5 | 0.010 | 0.03234 (207/6400) | 0.03234 (207/6400) | 1.0000 | 2.065 | 484,359 | 1.722 | 580,876 |
| 7 | 7 | 0.002 | 0.00010 (1/10000) | 0.00010 (1/10000) | 1.0000 | 0.952 | 1,050,599 | 0.887 | 1,126,909 |
| 7 | 7 | 0.005 | 0.00290 (29/10000) | 0.00290 (29/10000) | 1.0000 | 3.931 | 254,399 | 2.459 | 406,718 |
| 7 | 7 | 0.010 | 0.03640 (205/5632) | 0.03640 (205/5632) | 1.0000 | 9.990 | 100,102 | 5.999 | 166,693 |

## Statistical Agreement

- All paired cases pass Fisher exact consistency (`p >= 0.01` or both zero errors): `True`.

## Claims Limit

Recorded metrics apply only to the stated rotated surface-code memory-X circuits,
shot/error budgets, seed policy, and hardware/software environment captured in `provenance.json`.
