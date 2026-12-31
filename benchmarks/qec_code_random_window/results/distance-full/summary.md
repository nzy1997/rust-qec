# CSS Code-Distance Benchmark (full)

Live release `qec-code` (random-window upper-bound search and exact HiGHS ILP)
compared against live `stim.DetectorErrorModel.shortest_graphlike_error` (on
graphlike surface/toric codes) and the pinned `tropidist` reference baseline from
`qec-code/doc/distance_benchmark.md` (commit `1b33fa56`).

## Environment

- **Date (UTC):** `2026-12-31T02:55:07Z`
- **Source commit:** `feb53f60c4289ca92cd4324a86a76cd1dbee31fb`
- **OS:** `macOS 27.3.1 (build 26C91)`
- **CPU:** `Apple M4`
- **Rust:** `rustc 1.93.1 (01f6ddf75 2026-02-11) (Homebrew)`
- **Python:** `Python 3.14.7`
- **Build profile:** `release`

## Results

| CSS code | `(n, k)` | Exact `d` | `qec-code` random-window (best, hits, median) | `qec-code` HiGHS ILP (result, wall) | Stim `shortest_graphlike_error` (live) | `tropidist` ref (`1b33fa56`, pinned) |
| --- | ---: | ---: | --- | --- | --- | --- |
| Steane | 7, 1 | 3 | <= 3, 3/3, 0.0030 s | exact 3, 0.0128 s | N/A (col deg 3) | 3/3, 0.186 s (pinned) |
| Rotated surface d=5 | 25, 1 | 5 | <= 5, 3/3, 0.0050 s | exact 5, 0.0372 s | exact 5, 0.025 ms | 5/5, 0.198 s (pinned) |
| Rotated surface d=9 | 81, 1 | 9 | <= 9, 3/3, 0.0189 s | exact 9, 1.5880 s | exact 9, 0.118 ms | 9/9, 0.183 s (pinned) |
| Toric d=5 | 50, 2 | 5 | <= 5, 3/3, 0.0102 s | exact 5, 1.7432 s | exact 5, 0.311 ms | 5/5, 0.183 s (pinned) |
| Toric d=9 | 162, 2 | 9 | <= 9, 3/3, 0.0652 s | exact 9, 14.2094 s | exact 9, 3.267 ms | 9/9, 0.207 s (pinned) |
| 6.6.6 color d=5 | 19, 1 | 5 | <= 5, 3/3, 0.0041 s | exact 5, 0.2059 s | N/A (col deg 3) | 5/5, 0.181 s (pinned) |
| 6.6.6 color d=9 | 61, 1 | 9 | <= 9, 3/3, 0.0130 s | exact 9, 8.8835 s | N/A (col deg 3) | 9/9, 0.189 s (pinned) |
| BB72 | 72, 12 | 6 | <= 6, 3/3, 0.0193 s | <= 6 at limit (30.01 s) | N/A (col deg 3) | 6/6, 0.198 s (pinned) |
| BB90 | 90, 8 | 10 | <= 10, 3/3, 0.0314 s | <= 10 at limit (30.02 s) | N/A (col deg 3) | 10/10, 0.200 s (pinned) |
| BB108 | 108, 8 | 10 | <= 10, 3/3, 0.0414 s | <= 12 at limit (30.04 s) | N/A (col deg 3) | 10/10, 0.213 s (pinned) |
| BB144 (gross) | 144, 12 | 12 | <= 12, 3/3, 0.0754 s | <= 12 at limit (30.05 s) | N/A (col deg 3) | 12/12, 0.252 s (pinned) |
| BB288 (two-gross) | 288, 12 | 18 | <= 18, 3/3, 0.3719 s | <= 18 at limit (30.46 s) | N/A (col deg 3) | 18/18, 1.909 s (pinned) |

## Verification Summary

- Cases evaluated: `12`
- Random-window exact-distance seed hits: `36/36`
- HiGHS ILP exact certifications within time limit: `7/12`
- Live Stim graphlike certifications: `4/4` applicable graphlike cases
- Pauli witnesses verified (exact weight, zero syndrome, nontrivial logical action): `56` (`all_witnesses_verified=True`)

## Claims Limit

Live timings apply only to the recorded `qec-code` release binary, `stim` wheel,
and hardware/software environment captured in `provenance.json`. Pinned `tropidist`
timings are reproduced from `qec-code/doc/distance_benchmark.md` (`1b33fa56`)
as a reference baseline and were not re-executed during this run.
