/hamcache:grill-with-docs

Continue the effort in .claude/history/2026-12/release-0-3-5/plan/ — keep writing to this folder; don't open a new one.
Where it stands: spec.html is draft — 5 decisions, 35 recommendations (R1 to R35) awaiting the maintainer, no tests.html yet. The maintainer asked for recommendations to read instead of one question at a time (D5): take their answers on Q0 to Q4, record each confirmed or changed item as its own adr.html entry, then write tests.html and bring the spec to ready-to-build.

Read in this order:
1. spec.html — the recommendations, grouped A to H, the build order and Open questions.
2. adr.html — already decided, don't re-open: #d1 scope (performance plus every gap) · #d2 ease of use is the constraint · #d3 complete docs · #d4 adoption · #d5 recommendations written for review.
3. experiments/README.md — the prototypes and benches behind every measured number.
4. CONTEXT.md — vocabulary (Document, Inference, Finish, Documented route).

Open questions blocking ready-to-build, in the order to ask them:
1. Q0: accept R1 to R35 as written? — my recommendation: yes, all.
2. Q1: R17 nbf validation in 0.3.5 as a security fix? — my recommendation: yes, named under Security in the changelog.
3. Q2: R14 enable more axum-extra features to document every type? — my recommendation: no, document the reachable ones and list the rest.
4. Q3: R13 changes compile-error text in a patch? — my recommendation: yes, it only adds help.
5. Q4: R33 disclose AI assistance in the README? — my recommendation: say how the crate is proven; the disclosure is the maintainer's call.
Testing gaps: no tests.html yet · the startup bound (R24) and allocation counts (R23) need their measurement rows.
