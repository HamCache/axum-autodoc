---
title: "axum-autodoc performance: start-up time, per-request cost and compile time"
description: "Measured start-up time of finish() for 10 to 1,000 routes, per-request allocation counts of Headers and Auth, and compile time, with the bench to run on your own machine."
---

# Performance

axum-autodoc does its work once, when the router is finished. After that, a request to one of your routes goes through axum as it always did, and a request to a docs route returns text that was already built.

Every number below was measured on a busy machine, so read it as an order of magnitude and run the bench on yours ([Run it yourself](#run-it-yourself)).

::: warning How these were measured
Measured on a 4-CPU machine at a load of 11 to 13, with other builds running at the same time, so the absolute times are inflated. The comparison between two columns of one run is the useful part, and the 0.3.4 figures are one run each. They are not a benchmark of your hardware.
:::

## Start-up

`finish` builds the document, the docs page and the client, once. The bench generates a router of 10, 100 and 1,000 routes. Each route has its own request and response types, which hold a nested type, an enum and a date, in four handler shapes. The routes come in two layouts: flat, in groups of ten on one router, or nested, as ten routers of 100 routes mounted with `nest`. It times `finish` and `document` separately, in a release build, and takes the median.

| Routes | Shape  | `finish` (ms) | `document` (ms) |
| -----: | ------ | ------------: | --------------: |
| 10     | flat   | 1.0           | 0.3             |
| 100    | flat   | 11 to 13      | 3 to 4          |
| 1,000  | flat   | 122 to 159    | 48 to 56        |
| 10     | nested | 1.0 to 1.1    | 0.3             |
| 100    | nested | 9             | 3.1             |
| 1,000  | nested | 145 to 206    | 61 to 65        |

Each cell is the range of two runs of the same bench (9 runs a cell, then 15), so a range is the noise of a loaded machine, not a spread across inputs. `finish` includes `document`, the serialization of the document and the client, and the routes.

For comparison, the same bench on 0.3.4, one run:

| Routes | Shape  | `finish` (ms) | `document` (ms) |
| -----: | ------ | ------------: | --------------: |
| 1,000  | flat   | 45,352        | 171             |
| 1,000  | nested | 41,524        | 91              |

0.3.4 took about 45 seconds to finish 1,000 routes. A loop in the finish step was quadratic, and 0.3.5 removed it. From these numbers, inferred: a large API finishes in a fraction of a second and a small one in a few milliseconds.

## Per request

Your handlers run as plain axum handlers. The extractors axum-autodoc adds to a request are `Headers<T>`, `Cookies<T>`, `Auth<C>`, `Body<T>`, `Query<T>` and `Params<T>`. The cost of the first three was counted with a counting allocator on prepared request parts, in a release build:

| Extractor           | 0.3.4                    | 0.3.5                    |
| ------------------- | ------------------------ | ------------------------ |
| `Headers<T>`, two fields | 16 allocations, 1,143 B | 7 allocations, 418 B    |
| `Auth<Claims>`      | 9 allocations, 388 B     | 7 allocations, 243 B     |

The 0.3.5 `Auth<Claims>` count equals calling `jsonwebtoken::decode` by hand, so the extractor adds nothing on top of the library. `axum-autodoc/tests/allocations.rs` holds the 0.3.5 counts, and the `Cookies<T>` and docs route counts, exactly, so CI fails when one grows:

```sh
cargo test -p axum-autodoc --all-features --test allocations
```

A request to `/openapi`, `/openapi/json` or `/client.ts` is a static response: the text is built when the router is finished, not on each request.

## Compile time

Measured, one run each:

- The generic registration cut the LLVM lines of a 50-route crate from 201,118 to 181,609 (9.7 % fewer), counted with `cargo llvm-lines`.
- Moving the macros crate to syn 3 left syn 2 out of the default dependency tree. A clean default build went from 52.7 s to 44.2 s, on a noisy machine.

`AXUM_AUTODOC_ENABLED=false` leaves the engine out of a build altogether ([Compile-time switch](/guide/compile-time-switch)); these two figures were measured with it on.

## Run it yourself

The bench is its own crate in `bench/`, outside the published packages:

```sh
cargo run --release --manifest-path bench/Cargo.toml -- --sizes 10,100,1000
```

It prints one row for each shape and size: `shape routes finish_ms document_ms`. `--runs` sets the number of runs a cell takes the median of (7 by default), and `--sizes` takes up to 1,000 routes.

CI runs it in `perf.yml` on every pull request and push to `main`, with a limit:

```sh
cargo run --release --manifest-path bench/Cargo.toml -- --max-finish-ms 2000
```

The job fails when `finish` at 1,000 routes reaches 2 seconds. That limit is generous on purpose: about ten times the slowest 1,000-route time above and a twentieth of the 0.3.4 time, so it catches the quadratic loop coming back and not a noisy runner.

## What to do about a slow start-up

- Measure in a release build, as the bench does.
- If a router with a few hundred routes takes seconds to finish, run the bench and [open an issue](https://github.com/HamCache/axum-autodoc/issues) with the output.
- `OpenApi::enabled(false)` skips the build entirely at run time, and `AXUM_AUTODOC_ENABLED=false` removes it at compile time ([Production](/guide/production)).
