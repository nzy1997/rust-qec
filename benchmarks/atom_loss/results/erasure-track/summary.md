# Atom-Loss and Delayed-Erasure Benchmark Track (full)

Quantifies (1) steady-state sampling overhead of native atom-loss and persistent
dual-rail delayed-erasure simulation versus Pauli-only sampling, and (2) logical
error rate and throughput of erasure-conditioned versus erasure-unaware decoding.

## Environment

- **Date (UTC):** `2026-12-28T01:31:50Z`
- **Source commit:** `d8343400c71f41593ee7a13d6b4aed2f7358490f`
- **OS:** `macOS 27.3.1 (build 26C91)`
- **CPU:** `Apple M4`
- **Rust:** `rustc 1.93.1 (01f6ddf75 2026-02-11) (Homebrew)`
- **Python:** `Python 3.14.7`
- **Build profile:** `release`

## 1. Steady-State Sampling Overhead

| Track | Workload | Shots | Pauli-only shots/s | Erasure shots/s | Overhead (erasure/Pauli) |
| --- | --- | --- | --- | --- | --- |
| midswap-atom-loss | `surface_code:rotated_memory_z_midswap_d3_r3` | 1024 | 47,582 | 37,718 | 1.26x |
| midswap-atom-loss | `surface_code:rotated_memory_z_midswap_d5_r5` | 1024 | 5,316 | 4,624 | 1.15x |
| midswap-atom-loss | `surface_code:rotated_memory_z_midswap_d7_r7` | 1024 | 1,094 | 987 | 1.11x |
| dual-rail-delayed-erasure | `dual_rail_cavity:rotated_memory_z_si1000_d3_r3:paper` | 1024 | 24,660 | 23,654 | 1.04x |
| dual-rail-delayed-erasure | `dual_rail_cavity:rotated_memory_z_si1000_d3_r3:erasure-stress` | 1024 | 24,660 | 23,720 | 1.04x |

## 2. Erasure-Conditioned vs. Erasure-Unaware Decoding

| Track | Case | Decoder | Conditioned | LER (errors/shots) | 95% Wilson CI | Throughput (shots/s) |
| --- | --- | --- | --- | --- | --- | --- |
| midswap-atom-loss | `midswap_d3_p0.003` | `envelope-matching` | true | 0.00320 (16/5000) | [0.00197, 0.00519] | 241,512 |
| midswap-atom-loss | `midswap_d3_p0.003` | `envelope-matching-offline` | true | 0.00320 (16/5000) | [0.00197, 0.00519] | 365,397 |
| midswap-atom-loss | `midswap_d3_p0.003` | `pymatching-envelope` | true | 0.00320 (16/5000) | [0.00197, 0.00519] | 188,204 |
| midswap-atom-loss | `midswap_d3_p0.003` | `pymatching-fixed` | false | 0.00620 (31/5000) | [0.00437, 0.00879] | 505,561 |
| midswap-atom-loss | `midswap_d3_p0.010` | `envelope-matching` | true | 0.02420 (121/5000) | [0.02029, 0.02884] | 69,230 |
| midswap-atom-loss | `midswap_d3_p0.010` | `envelope-matching-offline` | true | 0.02420 (121/5000) | [0.02029, 0.02884] | 150,447 |
| midswap-atom-loss | `midswap_d3_p0.010` | `pymatching-envelope` | true | 0.02400 (120/5000) | [0.02011, 0.02862] | 62,839 |
| midswap-atom-loss | `midswap_d3_p0.010` | `pymatching-fixed` | false | 0.04900 (245/5000) | [0.04336, 0.05534] | 421,082 |
| midswap-atom-loss | `midswap_d5_p0.003` | `envelope-matching` | true | 0.00120 (6/5000) | [0.00055, 0.00262] | 6,142 |
| midswap-atom-loss | `midswap_d5_p0.003` | `envelope-matching-offline` | true | 0.00120 (6/5000) | [0.00055, 0.00262] | 14,156 |
| midswap-atom-loss | `midswap_d5_p0.003` | `pymatching-envelope` | true | 0.00120 (6/5000) | [0.00055, 0.00262] | 8,464 |
| midswap-atom-loss | `midswap_d5_p0.003` | `pymatching-fixed` | false | 0.00340 (17/5000) | [0.00212, 0.00544] | 119,617 |
| midswap-atom-loss | `midswap_d5_p0.010` | `envelope-matching` | true | 0.00780 (39/5000) | [0.00571, 0.01064] | 4,394 |
| midswap-atom-loss | `midswap_d5_p0.010` | `envelope-matching-offline` | true | 0.00780 (39/5000) | [0.00571, 0.01064] | 9,324 |
| midswap-atom-loss | `midswap_d5_p0.010` | `pymatching-envelope` | true | 0.00780 (39/5000) | [0.00571, 0.01064] | 5,319 |
| midswap-atom-loss | `midswap_d5_p0.010` | `pymatching-fixed` | false | 0.05200 (260/5000) | [0.04618, 0.05851] | 88,675 |
| dual-rail-delayed-erasure | `dual_rail_paper_d3` | `dual-rail-conditioned` | true | 0.00586 (24/4096) | [0.00394, 0.00870] | 4,944,865 |
| dual-rail-delayed-erasure | `dual_rail_paper_d3` | `dual-rail-unconditioned` | false | 0.00586 (24/4096) | [0.00394, 0.00870] | 15,827,383 |
| dual-rail-delayed-erasure | `dual_rail_erasure-stress_d3` | `dual-rail-conditioned` | true | 0.05322 (218/4096) | [0.04676, 0.06053] | 5,425,467 |
| dual-rail-delayed-erasure | `dual_rail_erasure-stress_d3` | `dual-rail-unconditioned` | false | 0.05322 (218/4096) | [0.04676, 0.06053] | 15,086,556 |

## Claims Limit

Recorded timings and error rates apply strictly to the stated Mid-SWAP and
dual-rail cavity workloads, seeds, shot budgets, and hardware/software
environment captured in `provenance.json`. No threshold fit or universal
decoder ranking is claimed.
