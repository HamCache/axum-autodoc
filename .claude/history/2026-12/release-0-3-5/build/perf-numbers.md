# Measured numbers for the Performance page (R28) and the changelog

Startup, from the startup-bench piece (bench/, release build of axum-autodoc, median; machine of 4 CPUs at load 11 to 13 with other builds running, so absolute times are inflated). Run A 9 runs per cell, run B 15 runs, ms:

| routes | shape | finish A | finish B | document A | document B |
| --- | --- | --- | --- | --- | --- |
| 10 | flat | 1.04 | 0.96 | 0.35 | 0.34 |
| 100 | flat | 13.19 | 11.43 | 3.32 | 4.07 |
| 1,000 | flat | 159.29 | 122.36 | 55.86 | 48.30 |
| 10 | nested | 1.10 | 1.00 | 0.33 | 0.32 |
| 100 | nested | 8.94 | 9.35 | 3.10 | 3.11 |
| 1,000 | nested | 205.74 | 144.77 | 65.14 | 60.66 |

Before the fixes (0.3.4 code, same bench, 1 run): finish() at 1,000 routes 45,352 ms flat, 41,524 ms nested; document() 170.71 ms flat, 91.23 ms nested.

Per request (counting allocator on prepared request parts, release build): Headers<T> of two fields 16 allocations, 1,143 B before; 7 allocations, 418 B after. Auth<Claims> 9 allocations, 388 B before; 7, 243 B after (equal to calling jsonwebtoken::decode directly).

Compile time: generic-registration cut the LLVM lines of a 50-route crate from 201,118 to 181,609 (-9.7 %), measured with cargo llvm-lines; syn 3 for the macros left syn 2 out of the default dependency tree (clean default build 52.7 s to 44.2 s, one noisy run each).

Run it: `cargo run --release --manifest-path bench/Cargo.toml -- --sizes 10,100,1000`. CI (perf.yml) fails when finish() at 1,000 routes reaches 2 s.
