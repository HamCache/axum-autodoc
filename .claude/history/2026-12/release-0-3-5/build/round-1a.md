# Round 1, area a: reviewer reply (saved by the lead)

Verdict: ship. No correctness, security or spec-gap finding in R1, R3, R5, R15, R19 and publish_service's half of R2/R4.

- R15 (measured): the reviewer downloaded swagger-ui-dist 5.35.0 and @scalar/api-reference 1.79.0 from registry.npmjs.org and computed sha384 of standalone.js, swagger-ui.css and swagger-ui-bundle.js: all three equal the constants in docs_page.rs:8-12. Custom CDN or version keeps the old markup. Not checked: the CDN serves the same bytes, and jsdelivr sends Access-Control-Allow-Origin for the Scalar script now loaded with crossorigin="anonymous" (unpkg's is cited by the old page's working crossorigin bundle). sri.yml's first run checks the bytes; `curl -sI {url} | grep -i access-control-allow-origin` checks CORS.
- R1 (traced): client.rs:312-355 reaches the same revivers in the same order; output deterministic. One inferred difference: 0.3.4 could leave a reviver undefined when a reviver ending in `revive_X` was glued to the next; the new loop has no such case.
- R19 (traced): literal_key at every object-literal site of a user name (client.rs:191, 269, 493, 587); property_key only in type positions. runtime reviveObject's `key in value` stays open as recorded.
- R3, R5 (traced): index keeps first name like the old find; names never change after SchemaRegistry::new; take_components safe since localize needs names only; claim counts equal the old scan.
- R2/R4 (traced into router.rs:1100-1156): embedded spec is the served spec string; client rendered once and only when needed; Disabled still returned.

Cleanup: publish_service.rs:84 export_rendered_client takes a Result<&str, ClientDisabled>, forcing router.rs:1152's `rendered.as_deref().map_err(Clone::clone)`; take &str and map the error in finish.

Scaffolding: none. Not reached: nothing. guard: same.
