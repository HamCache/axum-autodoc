---
name: router-merge-fallback
description: Open before changing how `finish` merges the docs routes into the app, or layers them
type: gotcha
---

**Rule:** Merge the app and the docs as `self.router.merge(docs_router.merge(Router::new().without_v07_checks()))`, after the docs hooks have run.

**Means:** While docs are served, an unknown path gets the answer the app alone would give, and no layer from `map_docs` or the `add_openapi` closure answers it. It does not cover an app that serves no docs: there nothing is merged, so a layer on the `ApiRouter` does reach axum's default 404. The guide says so in `docs/guide/composition.md`.

**Why:** axum hides three effects of `Router::merge` and `Router::layer`:

- `layer` also wraps the default fallback, and `a.merge(b)` keeps the default fallback of `b`. A docs router with a login on it therefore answered `401` to every unknown path of the app. Merging a new router into it brings the plain `404` back and keeps the layers on the docs routes.
- Merging the other way, the app into the docs router, checks every app path again and lets a layer on a merged part of the app answer unknown paths.
- `merge` turns the 0.7 path checks on when either side has them on, and `Router::new()` has them on. Without `without_v07_checks()` an app that switched them off on both routers panics at start.

**How to apply:** `tests/multiple_documents.rs` holds a test for each of these. Run it against axum 0.8.4 too, the oldest version supported (`cargo +nightly update -Z direct-minimal-versions` in a clone).
