# DEM Extraction Speed Benchmark (full)

- **Timer scope**: `in_process_pre_parsed_dem_extraction_excluding_circuit_file_parse_and_serialization`
- **Build profile**: `release`
- **Warmup / measure rounds**: 2 / 7
- **All cases DEM-equivalent**: `True`

| Case | Family | d | r | Decompose | Detectors | Mechanisms | rstim median (ms) | Stim median (ms) | Stim / rstim | rstim RSS (MiB) | Stim RSS (MiB) | Max |Δp| | Equiv |
| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| surface-d5-r5-raw | surface_code_rotated_memory_z | 5 | 5 | false | 120 | 1,677 | 1.091 | 2.006 | 1.84x | 3.9 | 28.1 | 2.60e-18 | PASS |
| surface-d5-r5-decomposed | surface_code_rotated_memory_z | 5 | 5 | true | 120 | 1,741 | 1.648 | 2.764 | 1.68x | 4.3 | 28.6 | 2.60e-18 | PASS |
| surface-d11-r11-raw | surface_code_rotated_memory_z | 11 | 11 | false | 1,320 | 24,483 | 13.049 | 11.419 | 0.88x | 19.6 | 33.4 | 2.60e-18 | PASS |
| surface-d11-r11-decomposed | surface_code_rotated_memory_z | 11 | 11 | true | 1,320 | 24,823 | 19.012 | 16.269 | 0.86x | 24.2 | 35.2 | 2.60e-18 | PASS |
| surface-d17-r17-raw | surface_code_rotated_memory_z | 17 | 17 | false | 4,896 | 98,121 | 51.853 | 29.973 | 0.58x | 115.9 | 39.8 | 2.60e-18 | PASS |
| surface-d17-r17-decomposed | surface_code_rotated_memory_z | 17 | 17 | true | 4,896 | 98,953 | 77.790 | 40.219 | 0.52x | 138.8 | 47.7 | 2.60e-18 | PASS |
| surface-d25-r25-raw | surface_code_rotated_memory_z | 25 | 25 | false | 15,600 | 326,897 | 175.125 | 71.423 | 0.41x | 448.3 | 57.1 | 2.60e-18 | PASS |
| surface-d25-r25-decomposed | surface_code_rotated_memory_z | 25 | 25 | true | 15,600 | 328,721 | 260.519 | 94.184 | 0.36x | 557.7 | 63.3 | 2.60e-18 | PASS |
| bb144-r12-raw | bb144_memory_z | 12 | 12 | false | 1,728 | 67,104 | 35.546 | 35.497 | 1.00x | 84.1 | 50.7 | 8.67e-19 | PASS |

## Notes

- `bb144-r12-decomposed` skipped: non-graphlike qLDPC circuit: Stim detector_error_model(decompose_errors=True) rejects weight-3+ hyperedges that cannot decompose into graphlike components
