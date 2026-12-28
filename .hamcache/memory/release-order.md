---
name: release-order
description: Open before releasing 0.3.6, 0.3.7 or 0.4.0, or removing a deprecated item
type: decision
---

**Rule:** 0.3.6 is published on crates.io before 0.4.0. There is no fixed waiting time between them: 0.4.0 goes out when it is finished.

**Means:** 0.4.0 may remove only what a published release already marks deprecated. The six items are listed in `docs/guide/upgrading-from-0-3.md` under "What 0.4 removes". `route_method` is only deprecated in 0.4.0 and is removed in 0.5. An urgent fix after 0.3.6 is a 0.3.7 cut from the tag `v0.3.6`, not from a branch that already holds 0.4.0 work.

All 0.4.0 work collects on the branch `release-0.4.0` and reaches `main` in one merge at release time. The Docs workflow deploys the site on every push to `main`, so an earlier merge would show 0.4.0 docs while crates.io still has 0.3.6. Tag and publish right after that merge.

**Why:** Users must see the deprecation warning in a release they can install before the item disappears.

**How to apply:** Commit each unit of 0.4.0 on `release-0.4.0`. Before merging a removal, check that the item is `#[deprecated]` at the tag `v0.3.6`, in the normal and the disabled build.
