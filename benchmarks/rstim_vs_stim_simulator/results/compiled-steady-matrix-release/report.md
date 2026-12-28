# Steady-State Precompiled Sampling Matrix (full)

| Case | Family | d | r | Workload | Batch | Threads | rstim median (ms) | rstim shots/s | Stim median (ms) | Stim shots/s | rstim vs Stim |
| --- | --- | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| surface-d5-r5-sample-b1024-t1 | surface_code_rotated_memory_z | 5 | 5 | sample | 1,024 | 1 | 0.196 | 5,215,602.0 | 0.175 | 5,865,371.4 | 0.89x |
| surface-d11-r11-sample-b1024-t1 | surface_code_rotated_memory_z | 11 | 11 | sample | 1,024 | 1 | 0.552 | 1,855,771.7 | 1.642 | 623,629.7 | 2.98x |
| surface-d17-r17-sample-b1024-t1 | surface_code_rotated_memory_z | 17 | 17 | sample | 1,024 | 1 | 1.867 | 548,620.4 | 6.096 | 167,980.1 | 3.27x |
| surface-d25-r25-sample-b1024-t1 | surface_code_rotated_memory_z | 25 | 25 | sample | 1,024 | 1 | 6.077 | 168,505.4 | 20.116 | 50,904.1 | 3.31x |
| bb144-r12-sample-b1024-t1 | bb144_memory_z | 12 | 12 | sample | 1,024 | 1 | 0.868 | 1,179,780.6 | 2.491 | 411,059.4 | 2.87x |
| surface-d5-r5-sample-b100000-t1 | surface_code_rotated_memory_z | 5 | 5 | sample | 100,000 | 1 | 5.140 | 19,456,354.4 | 16.211 | 6,168,476.6 | 3.15x |
| surface-d5-r5-sample-b100000-t4 | surface_code_rotated_memory_z | 5 | 5 | sample | 100,000 | 4 | 2.489 | 40,180,813.7 | 5.476 | 18,260,811.1 | 2.20x |
| surface-d11-r11-detect-b1024-t1 | surface_code_rotated_memory_z | 11 | 11 | detect | 1,024 | 1 | 0.609 | 1,682,594.4 | 1.691 | 605,484.0 | 2.78x |
| surface-d5-r5-sample-dem-b1024-t1 | surface_code_rotated_memory_z | 5 | 5 | sample-dem | 1,024 | 1 | 0.066 | 15,447,044.1 | 0.296 | 3,463,847.8 | 4.46x |
| surface-d11-r11-sample-dem-b1024-t1 | surface_code_rotated_memory_z | 11 | 11 | sample-dem | 1,024 | 1 | 0.793 | 1,291,774.5 | 3.731 | 274,457.2 | 4.71x |
| surface-d11-r100-sample-b1024-t1 | surface_code_rotated_memory_z | 11 | 100 | sample | 1,024 | 1 | 4.115 | 248,838.1 | 13.998 | 73,154.8 | 3.40x |
| surface-d11-r11-sample-b100000-t1 | surface_code_rotated_memory_z | 11 | 11 | sample | 100,000 | 1 | 48.312 | 2,069,882.7 | 163.887 | 610,177.4 | 3.39x |
| surface-d11-r11-sample-b100000-t4 | surface_code_rotated_memory_z | 11 | 11 | sample | 100,000 | 4 | 15.539 | 6,435,403.6 | 52.861 | 1,891,768.8 | 3.40x |
| surface-d5-r5-sample-b1000000-t4 | surface_code_rotated_memory_z | 5 | 5 | sample | 1,000,000 | 4 | 17.403 | 57,460,809.1 | 52.428 | 19,073,807.6 | 3.01x |
| surface-d17-r17-detect-b1024-t1 | surface_code_rotated_memory_z | 17 | 17 | detect | 1,024 | 1 | 2.257 | 453,599.3 | 6.367 | 160,817.7 | 2.82x |
| bb144-r12-detect-b1024-t1 | bb144_memory_z | 12 | 12 | detect | 1,024 | 1 | 0.962 | 1,064,771.1 | 2.517 | 406,786.5 | 2.62x |
| bb144-r12-sample-b100000-t4 | bb144_memory_z | 12 | 12 | sample | 100,000 | 4 | 27.402 | 3,649,324.2 | 75.113 | 1,331,322.3 | 2.74x |
| surface-d11-r11-sample-dem-b100000-t1 | surface_code_rotated_memory_z | 11 | 11 | sample-dem | 100,000 | 1 | 17.104 | 5,846,457.8 | 156.510 | 638,935.1 | 9.15x |

Total rows: 36
