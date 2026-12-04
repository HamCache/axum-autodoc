# Experiments behind spec.html

Throwaway prototypes and benchmarks from the research of 2026-12-03, kept so the build can rerun them. None is production code; the build rewrites each change test-first.

| File | What it is | Spec item |
| --- | --- | --- |
| `startup-document-axum-autodoc.diff` | The faster TypeScript reviver loop and the schema registry index, behind the env switches `AUTODOC_FAST_REVIVERS=1\|2` and `AUTODOC_FAST_REGISTRY=1`, plus phase timers (`AUTODOC_PHASES=1`) | R1, R3 |
| `startup-bench/` | Generates 10 to 1,000 routes (`gen.py` writes `src/routes.rs`) and times `finish()`, `document()` and the TS export with a counting allocator. Run: `target/release/autodoc-startup-bench 10,100,1000 7 [flat\|nested]`; `DUMP=<prefix>` writes the `.json` and `.ts` for `cmp` | R1 to R5, R24 |
| `request-path-axum-autodoc.diff` | `Headers<T>` name lookup and `Auth<C>` borrowed decode | R6, R7, R8 |
| `request-path-bench/` | Router-level bench (plain `axum::Router` against `ApiRouter::finish()`) and `src/bin/micro.rs` (each extractor on request `Parts`), with allocation counts | R6 to R9, R23 |
| `compile-time-generic-axum-autodoc.diff` | Non-generic route registration and `describe_moved` split | R10 |
| `compile-time-syn3-macros.diff` | The two edits that port the macros crate to syn 3 | R11 |
| `compile-time/` | `gen.py` writes a 50-route downstream crate (plain, autodoc, no `#[api]`); `bench.sh` times clean and incremental builds; `bench.log` holds the measured run | R10, R11 |

Each bench depends on a path copy of the workspace with its diff applied (`patch -p1 < {file}.diff` from the root of a copy of the repository). Timings were taken on a shared 4-core machine with other builds running: medians of 5 to 9 runs, noisy. Allocation counts and byte comparisons are exact.
