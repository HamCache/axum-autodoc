---
title: "axum-autodoc performance: start-up time, per-request cost and compile time"
description: "Measured start-up time of finish() for 10 to 1,000 routes, per-request allocation counts of Headers and Auth, and compile time, with the bench to run on your own machine."
---

# Performance

axum-autodoc does its work once, when the router is finished. After that, a request to one of your routes goes through axum as it always did, and a request to a docs route returns text that was already built.

Start-up times below come from one run of CI's `startup` job on a GitHub `ubuntu-latest` runner. The comparison of 0.4 with 0.3.6 was measured on one Mac. The 0.3.4 comparison, the other per-request times and the compile times were measured on a shared 4-CPU machine that other builds were using. Read every time as an order of magnitude and run the bench on yours ([Run it yourself](#run-it-yourself)). Counts of allocations and sizes in bytes are exact and do not depend on load.

::: warning How these were measured
The main start-up table is one run of the `startup` job in `perf.yml` on a GitHub `ubuntu-latest` runner, at commit `c89da75` (2026-12-04), quoted from the job log ([run 47284673713](https://github.com/HamCache/axum-autodoc/actions/runs/47284673713)). Each cell is the median of the bench's runs. A hosted runner is shared with other jobs, so one run is not a spread and the times are not a benchmark of your hardware. The 0.3.4 table is one run on a 4-CPU machine at a load of 11 to 13, with other builds running, so those times are inflated. The per-request and compile-time tables below say their load next to each figure.
:::

## Start-up

`finish` builds the document, the docs page and the client, once. The bench generates a router of 10, 100 and 1,000 routes. Each route has its own request and response types, which hold a nested type, an enum and a date, in four handler shapes. The routes come in two layouts: flat, in groups of ten on one router, or nested, as ten routers of 100 routes mounted with `nest`. It times `finish` and `document` separately, in a release build, and takes the median.

| Routes | Shape  | `finish` (ms) | `document` (ms) |
| -----: | ------ | ------------: | --------------: |
| 10     | flat   | 0.92          | 0.29            |
| 100    | flat   | 7.37          | 2.20            |
| 1,000  | flat   | 67.14         | 21.58           |
| 10     | nested | 0.92          | 0.28            |
| 100    | nested | 7.27          | 2.29            |
| 1,000  | nested | 87.36         | 34.09           |

Measured: one run on the runner above, each cell the bench's median. `finish` includes `document`, the serialization of the document and the client, and the routes.

For comparison, the same bench on 0.3.4, one run on the loaded machine described above, so its times are inflated and the ratio to the table above is not exact:

| Routes | Shape  | `finish` (ms) | `document` (ms) |
| -----: | ------ | ------------: | --------------: |
| 1,000  | flat   | 45,352        | 171             |
| 1,000  | nested | 41,524        | 91              |

0.3.4 took about 45 seconds to finish 1,000 routes. A loop in the finish step was quadratic, and 0.3.5 removed it. Measured with a phase timer on 0.3.4, 42,154 ms of the 42,170 ms spent rendering the TypeScript client at 1,000 routes went to the loop that revives types in the generated client, so that one loop was the start-up time. From these numbers, inferred: a large API finishes in a fraction of a second and a small one in a few milliseconds.

### 0.4 against 0.3.6

0.4 adds features, and an app that uses none of them should pay close to nothing for them. Both versions were built in release mode from the same lock file and measured in turns on one Apple M5 Mac (rustc 1.100.1, a 1-minute load of about 3 on 10 cores; commits `7ab442e` and `9e08640`), so compare the two columns with each other and not with the other tables on this page.

| What | 0.3.6 | 0.4 |
| ---- | ----: | --: |
| `finish` for 1,000 flat routes | 43 to 46 ms | 44 ms |
| `finish` for 1,000 nested routes | 48 ms | 48 ms |
| `GET` with `Path<u32>`, a whole request | 410 ns, 18 allocations | 405 ns, 18 allocations |
| `Body<T>` with garde | 647 ns, 23 allocations, 2,503 B | 652 ns, 23 allocations, 2,711 B |
| `Query<T>` | 584 ns, 21 allocations | 586 ns, 21 allocations |
| `Headers<T>` | 500 ns, 19 allocations | 514 ns, 19 allocations |
| `Cookies<T>` | 491 ns, 19 allocations | 511 ns, 19 allocations |
| `Auth<Claims>`, HS256 | 876 ns, 20 allocations | 887 ns, 20 allocations |
| Clean release build of the `hello` example, 3 jobs | 15.3 to 15.9 s | 15.8 to 16.5 s |
| Its binary, stripped | 2.32 MB | 2.37 MB |

Measured: `finish` is the range of 2 runs. Each request time is the lowest of 6 runs, and each run keeps the best of 25 rounds of 4,000 requests. The build was timed twice. The allocation counts are exact and the same in every run. `Cookies<T>` is about 20 ns slower in all 6 runs. `Body<T>` asks for 208 bytes more per request in the same number of allocations. The binary grew by 50 KB, or 2 %. The other request times differ by less than the runs differ among themselves.

## Per request

Your handlers run as plain axum handlers. The extractors axum-autodoc adds to a request are `Headers<T>`, `Cookies<T>`, `Auth<C>`, `Body<T>`, `Query<T>`, `Params<T>` and `ApiKey<T>`, which is new in 0.4 and was not measured. Two things were measured on 0.3.5, both in a release build with rustc 1.100.1 on `x86_64-unknown-linux-gnu`, a 4-CPU machine shared with other builds: the extractor alone on prepared request parts (commit `a33e873`, whose code is the same as `a97d928` where the bench was built, apart from `CHANGELOG.md`), and a whole request through the router (commit `ad85b39`, re-run after the docs page changed). The one later change, commit `50d329a`, touches TypeScript client generation, which runs at `finish()` and not per request; inferred, it does not affect the per-request numbers.

### One extractor, by hand against axum-autodoc

Each extractor is called on request parts with no router, and compared with the same work written by hand (reading the header, calling `jsonwebtoken::decode`, or axum's own `Query` followed by `validate()`). Time is the median of 9 rounds of 50,000 to 200,000 calls, and the cell is the lowest and highest of those medians from 3 separate runs, at a 1-minute load of 4.2 on 4 CPUs, so it is a range and not a precise figure. Allocations and bytes are counted with a counting allocator, per call, and were the same in all 3 runs.

| Extractor | axum-autodoc | By hand |
| --------- | ------------ | ------- |
| `Headers<T>`, two fields | 372 to 544 ns, 7 allocations, 418 B | 73 to 125 ns, 2 allocations, 11 B |
| `Headers<T>` with a `#[serde(flatten)]` map | 3.4 to 4.1 µs, 43 allocations, 5,359 B | not measured |
| `Cookies<T>`, two cookies of three | 336 to 563 ns, 7 allocations, 404 B | not measured |
| `Query<T>`, two fields | 210 to 293 ns, 3 allocations, 247 B | 239 to 326 ns, 5 allocations, 15 B (axum `Query` and `validate()`) |
| `Auth<Claims>`, HS256 | 985 to 1,251 ns, 7 allocations, 243 B | 949 to 1,132 ns, 7 allocations, 243 B (`jsonwebtoken::decode`) |

Measured. Read from it:

- `Headers<T>` costs about 250 to 470 ns more than reading two headers by hand. In 0.3.4 the same extractor took 592 ns, 16 allocations and 1,143 B against 68 ns and 2 allocations by hand, one run on the loaded machine of the other tables, so the allocation count fell by more than half and the bytes by about 63 %. The time ratio to that run is not exact.
- `Auth<Claims>` allocates exactly what `jsonwebtoken::decode` does, and its time is inside the spread of the by-hand call, so the extractor adds nothing measurable on top of the library.
- `Query<T>` was not slower than axum's `Query` followed by `validate()` in these runs, and allocates 3 against 5 times.
- `Headers<T>` with a flattened map is the slow shape, because every header is copied into the map. Name the fields you want when you can.
- `Body<T>` and `Params<T>` were not measured on their own. They run in the router bench below.

`axum-autodoc/tests/allocations.rs` pins the counts for the plain case, exactly, so CI fails when one grows:

| Call | Allocations |
| ---- | ----------: |
| `Headers<T>`, two fields | 7 |
| `Cookies<T>`, two fields (`sid=ab; theme=2`) | 6 |
| `Auth<Claims>`, HS256 | 7 |
| a request to `/openapi/json` | 13 |

```sh
cargo test -p axum-autodoc --all-features --test allocations
```

The `Cookies<T>` count is 6 in the test and 7 in the table above because the bench sends a third cookie that the type ignores.

### A whole request through the router

Five routes are served by an `ApiRouter` finished with `finish()` and by a plain `axum::Router` with handlers that do the same work by hand (JSON body and `garde` validation, a path and a query with validation, an HS256 token, the headers, a 1 MiB multipart upload). Each request is sent with `tower`'s `oneshot` on a current-thread runtime, with no network. Each pair is interleaved, the order alternating each round, 7 rounds, the median of the rounds. The cells are the two runs of the bench, at a 1-minute load of 8.1 and 7.8 (above the 3 that a quiet measurement wants, so the times are inflated and noisy), with the lowest and highest of the two medians. "Request alone" is the time to build and drop the request, which both sides pay.

| Request | Plain axum | axum-autodoc | Allocations, plain / autodoc | Request alone |
| ------- | ---------: | -----------: | ---------------------------: | ------------: |
| `Body<T>`, JSON and `garde` | 1,529 to 1,538 ns | 1,571 to 1,829 ns | 30 / 30 | 244 to 268 ns |
| `Params<T>` and `Query<T>` | 1,237 to 1,278 ns | 1,179 to 1,349 ns | 25 / 23 | 122 to 131 ns |
| `Auth<Claims>` | 1,912 to 2,080 ns | 1,922 to 2,073 ns | 26 / 26 | 254 to 292 ns |
| `Headers<T>`, two of six headers | 1,820 to 2,026 ns | 1,884 to 2,083 ns | 38 / 33 | 599 to 663 ns |
| 1 MiB `Upload<T>` | 749 to 781 µs | 780 to 784 µs | 62 / 70 | 261 to 300 ns |
| `GET /openapi/json`, 8,695 B | 813 to 977 ns | 958 to 1,224 ns | 16 / 15 | 123 to 125 ns |
| `GET /openapi`, 3,476 B | 802 to 989 ns | 930 to 1,273 ns | 16 / 15 | 121 to 153 ns |

Measured at commit `ad85b39`. The plain router serves the spec and the docs page as stored bytes, the ones the finished `ApiRouter` returned in the same run (the page is the current default Scalar page, 3,476 B, not an earlier one), so the last two rows compare the static handler only. The differences are of the size of the run-to-run spread, except the two docs rows (130 to 290 ns more in both runs) and the upload (0.4 % and 4 % more, and 8 more allocations); the other rows show no measurable difference. Inferred: the router layer `finish()` adds per request is a fraction of a microsecond, and a handler that touches a database or the network is not changed by it.

A request to `/openapi`, `/openapi/json` or `/client.ts` is a static response: the text is built when the router is finished, not on each request.

### What the `ETag` saves on a reload

The docs page, the document and the client each answer with a strong `ETag` ([Caching](/guide/documentation-page#caching)). A reload sends `If-None-Match`, gets `304 Not Modified` with no body, and so skips downloading the document and the client. Measured by requesting each route twice with the `ETag` of the first answer, on the finished router (0.3.5 at commit `ad85b39`, no `Content-Encoding`):

| Router | `/openapi/json` | `/client.ts` | `/openapi` | Body of each `304` |
| ------ | --------------: | -----------: | ---------: | -----------------: |
| the `hello` example, 2 routes | 1,885 B | 15,016 B | 3,476 B | 0 B |
| bench router, 1,000 flat routes | 3,356,498 B | 899,941 B | 3,476 B | 0 B |
| bench router, 1,000 nested routes | 3,359,498 B | 915,041 B | 3,476 B | 0 B |

So a reload of the docs for a 1,000-route API skips about 4.26 MB (3.36 MB of document and 0.90 MB of client) and sends headers only. The bench router is the generated one of the start-up section. The saving is in bytes: the time of a `304` was not measured, since it depends on your network.

## Compile time

### A 50-route downstream crate

A downstream crate with 50 routes (10 resources of 5 routes, each resource with its own types, a `DocError` enum and `#[api(..)]` attributes, generated by a script) was built three ways, in a release build with rustc 1.100.1 on a 4-CPU machine shared with other builds, on the integration branch before the Scalar palette merged, at a commit that was not recorded (the binary sizes of the same session were taken at `a33e873`; the Scalar page and client changes after it were not re-measured here): plain axum 0.8 with the same handlers, axum-autodoc, and axum-autodoc with `AXUM_AUTODOC_ENABLED=false` ([Compile-time switch](/guide/compile-time-switch)). A clean build deletes the target folder first. An incremental build changes one string in one handler and rebuilds. Times are seconds, the lowest and highest of 2 clean builds and of 3 incremental builds, at a 1-minute load of 4.2 to 6.8 (above the 3 that a quiet measurement wants, so they are inflated and noisy; the plan's earlier run was at 11 to 13). Stripped sizes are the release binary after `strip`.

| Build | Clean release (s) | Incremental release (s) | Stripped binary |
| ----- | ----------------: | ----------------------: | --------------: |
| plain axum | 20.7 to 25.3 | 4.4 to 5.9 | 1,658,680 B (1.58 MiB) |
| axum-autodoc | 38.7 to 39.5 | 6.6 to 7.2 | 3,091,760 B (2.95 MiB) |
| axum-autodoc, `AXUM_AUTODOC_ENABLED=false` | 25.9 to 28.5 | 4.7 | 1,693,176 B (1.61 MiB) |

Measured. A clean build with docs on took about 1.5 to 1.9 times the plain one, and an incremental one about 1.1 to 1.6 times. With the switch off the build is close to plain axum. The binary with docs on is 1,433,080 B (1.37 MiB, 86 %) larger than plain axum, and 34,496 B (0.03 MiB) larger with the switch off. The size depends on the code, not the load, but two builds of the same code differed by 16 B after an incremental rebuild. One earlier run of the clean build under a load of 12 to 14 took 105 to 107 s with docs on and 60 s with the switch off: a loaded machine multiplies these times, which is why they are given with a load.

The plan's measurement on 0.3.4, on the same kind of shared machine at a load of 11 to 13, was 21.5 s clean for plain axum and 34 to 51 s for axum-autodoc (stripped, 1.67 MB and 3.08 MB, and 1.71 MB with the switch off).

### Where the time went

Measured, one run each, on a noisy machine, with docs on:

- The generic registration cut the LLVM lines of a 50-route crate from 201,118 to 181,609 (9.7 % fewer), counted with `cargo llvm-lines`.
- Moving the macros crate to syn 3 left syn 2 out of the default dependency tree. A clean default build went from 52.7 s to 44.2 s.

## Binary size

Measured, one build each (the docs-on row at commit `50d329a`, the `AXUM_AUTODOC_ENABLED=false` row again at `f90cb8b`, whose code is the same as `50d329a`'s and gave the same 1,343,704 B; the plain axum row builds a crate of its own with no axum-autodoc in it, so it does not depend on this repository's commit), stripped (`CARGO_PROFILE_RELEASE_STRIP=true`), with rustc 1.100.1 on `x86_64-unknown-linux-gnu`, the default release profile and the default features:

| Binary | Bytes | MiB |
| ------ | ----: | --: |
| `hello` example, docs on | 2,592,224 | 2.47 |
| `hello` example, `AXUM_AUTODOC_ENABLED=false` | 1,343,704 | 1.28 |
| the same two routes on plain axum 0.8.9, no axum-autodoc | 1,327,064 | 1.27 |

The `hello` example is two routes returning `Json` with one `Path` extractor, built with `cargo build --release -p axum-autodoc --example hello`. The plain axum binary has the same two handlers and the same tokio features, with `Router::route` in place of `ApiRouter`. It is a crate of its own with `axum = "=0.8.9"`, `serde` and `tokio` with the `full` feature, built with `CARGO_PROFILE_RELEASE_STRIP=true cargo build --release`.

- With docs on, the binary holds the engine: the schema generation, the OpenAPI document and the docs page and client builders. It is 1.21 MiB (1,265,160 B) larger than plain axum.
- With `AXUM_AUTODOC_ENABLED=false`, the engine is not in the binary: it holds no `openapi` or `schemars` text, and it is 16,640 B (0.016 MiB) larger than plain axum, inferred to be the thin `ApiRouter` layer that remains. The docs routes are not served.
- The figures are for a two-route example. The generated schemas and handler wrappers grow with your routes and types, so the difference for a real API is larger than the fixed engine cost shown here. That growth was not measured.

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

The job fails when `finish` at 1,000 routes reaches 2 seconds. That limit is generous on purpose: about 23 times the slowest 1,000-route time above (87 ms) and about a twenty-third of the 0.3.4 time, so it catches the quadratic loop coming back and not a noisy runner.

## What to do about a slow start-up

- Measure in a release build, as the bench does.
- If a router with a few hundred routes takes seconds to finish, run the bench and [open an issue](https://github.com/HamCache/axum-autodoc/issues) with the output.
- `OpenApi::enabled(false)` skips the build entirely at run time, and `AXUM_AUTODOC_ENABLED=false` removes it at compile time ([Production](/guide/production)).
