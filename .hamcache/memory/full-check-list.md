---
name: full-check-list
description: Open before saying a change is fully tested, or before a release
type: gotcha
---

**Rule:** The five commands in `CLAUDE.md` are the check for a change under way. A claim that everything is tested needs every job in `.github/workflows/ci.yml`, plus `perf.yml` and `sri.yml`.

**Means:** The five commands leave out the default features, each of nine single features, the disabled build without default features, the examples, minimal versions, the docs.rs build, end-to-end, Redocly for three OpenAPI versions and the package dry run. Linux results come only from CI on a pull request.

**Why:** For 0.3.6 the work was reported as nearly fully tested while nine single-feature runs and the examples job had not been run.

**How to apply:** Read the job list, mark what ran on the final files, and name what did not. `cargo package` refuses uncommitted changes, so run it in a clone that has the work committed when the repository is not to be committed yet.
