# End-to-End Multi-Core `rsinter` vs. Python `Sinter` Benchmark (full)

Paired end-to-end parallel sampling-and-decoding sweep comparing release `rsinter`
(`rstim` + `rmatching`, Rayon thread pool) against Python `Sinter` (`stim` + `pymatching`,
`multiprocessing` worker pool) on identical pinned rotated surface-code memory-X `.stim` circuits.

## Environment

- **Date (UTC):** `2026-12-31T02:55:14Z`
- **Source commit:** `feb53f60c4289ca92cd4324a86a76cd1dbee31fb`
- **OS:** `macOS 27.3.1 (build 26C91)`
- **CPU:** `Apple M4`
- **Rust:** `rustc 1.93.1 (01f6ddf75 2026-02-11) (Homebrew)`
- **Python:** `Python 3.14.7`
- **Workload:** `surface_code:rotated_memory_x` (8 circuits x 100,000 shots = 800,000 shots/sweep)

## Multi-Core Scaling & Peak RSS

| Workers | rsinter wall (s) | rsinter shots/s | rsinter RSS (MB) | Sinter wall (s) | Sinter shots/s | Sinter RSS* (MB) | rsinter/Sinter throughput | Sinter/rsinter RSS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5.457 | 146,588 | 29.3 | 5.736 | 139,478 | 88.1 | 1.05x | 3.00x |
| 4 | 2.636 | 303,530 | 43.4 | 1.839 | 435,008 | 89.2 | 0.70x | 2.06x |
| 8 | 2.419 | 330,774 | 46.4 | 1.527 | 523,748 | 90.6 | 0.63x | 1.95x |

*Note on RSS: `/usr/bin/time -l` measures peak resident set size of the main process. `rsinter` runs all worker threads inside a single process (full RSS), whereas `Sinter` spawns `num_workers` separate Python worker subprocesses, so the recorded Sinter RSS is a lower bound on its total multi-process memory footprint.

## Logical Error Rate Agreement (Fisher Exact Test)

| Circuit | d | r | p | rsinter LER (errors/shots) | Sinter LER (errors/shots) | Fisher p | Consistent |
| --- | ---: | ---: | ---: | --- | --- | ---: | --- |
| `surface_d5_r5_p0.002.stim` | 5 | 5 | 0.002 | 0.00112 (336/300000) | 0.00118 (355/300000) | 0.4933 | `True` |
| `surface_d5_r5_p0.003.stim` | 5 | 5 | 0.003 | 0.00360 (1081/300000) | 0.00369 (1106/300000) | 0.6072 | `True` |
| `surface_d5_r5_p0.005.stim` | 5 | 5 | 0.005 | 0.01620 (4860/300000) | 0.01623 (4868/300000) | 0.9430 | `True` |
| `surface_d5_r5_p0.007.stim` | 5 | 5 | 0.007 | 0.04038 (12114/300000) | 0.03994 (11981/300000) | 0.3854 | `True` |
| `surface_d9_r9_p0.002.stim` | 9 | 9 | 0.002 | 0.00008 (24/300000) | 0.00008 (24/300000) | 1.0000 | `True` |
| `surface_d9_r9_p0.003.stim` | 9 | 9 | 0.003 | 0.00071 (212/300000) | 0.00068 (203/300000) | 0.6945 | `True` |
| `surface_d9_r9_p0.005.stim` | 9 | 9 | 0.005 | 0.00906 (2717/300000) | 0.00876 (2629/300000) | 0.2320 | `True` |
| `surface_d9_r9_p0.007.stim` | 9 | 9 | 0.007 | 0.04098 (12293/300000) | 0.04098 (12293/300000) | 1.0000 | `True` |

- All paired circuits pass Fisher exact consistency (`p >= 0.01` or both zero errors): `True`.

## Claims Limit

Recorded metrics apply only to the pinned rotated surface-code memory-X `.stim` fixtures,
shot budgets, worker counts, and hardware/software environment captured in `provenance.json`.
