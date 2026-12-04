# Piece scalar-theme

The maintainer asked: can the Scalar docs page get soft, good-looking colors like Elysia's openapi page, in both light and dark? Lead's decision (team.html question 10): yes, as the default.

## What to build

- `ScalarRenderer::render` (axum-autodoc/src/adapters/outbound/docs_page.rs) passes a soft palette to Scalar for both light and dark modes, through Scalar's own configuration (expected: `theme: "none"` plus `customCss` setting the `--scalar-color-*`, `--scalar-background-*`, `--scalar-border-color` and similar variables under `.light-mode` and `.dark-mode`). Read Scalar 1.79.0's real config keys and CSS variable names from its package, never from memory: `npm pack @scalar/api-reference@1.79.0` (and `@scalar/themes` at the version it depends on) into a fresh folder under your scratchpad and read the types and theme CSS there.
- Applied only when the user's configuration sets neither `theme` nor `customCss`: a user who chose a Scalar theme or their own CSS gets exactly what they asked for, unchanged. Nothing new for a user to learn (adr D2): no new method, flag or option. Keep the CSS in its own file, `axum-autodoc/src/adapters/outbound/scalar-theme.css`, read with `include_str!`, so it stays readable; it must survive `script_json` escaping inside the page.
- Palette: design it yourself, soft and calm, a muted accent (Elysia's page is a reference for the feel, not a source to copy; you may read `npm pack @elysiajs/openapi` for the feel, cite what you read in your reply). Load the companion skill `impeccable:impeccable` (Skill tool) before choosing colours and follow it for contrast and harmony: body text at least WCAG AA 4.5:1 on its background in both modes, the accent readable as link text, and HTTP method colours (GET, POST, PUT, PATCH, DELETE) distinct but soft in both modes. Respect the user's system preference: Scalar's light/dark toggle keeps working.
- Docs: docs/guide/documentation-page.md, section "Scalar or Swagger UI", says the default page uses a soft light and dark palette and that `.config("theme", "…")` or `.config("customCss", "…")` replaces it. Also add the one CHANGELOG.md entry under `## [0.3.5]` → Changed (you may edit CHANGELOG.md for this piece; the changelog piece has merged).

## Tests (test-first)

- A test in axum-autodoc/tests/features.rs (or the test file that already checks the Scalar page) that the default page's configuration carries `"theme":"none"` and the palette's custom CSS, and that `.config("theme", "purple")` or `.config("customCss", "…")` leaves the user's value and adds no palette. See it red first.
- Compat fixtures for the OpenAPI document and TypeScript clients must stay byte-identical; if any test pins the docs page HTML, update it and say so.
- Screenshots: serve Scalar 1.79.0's `dist/browser/standalone.js` (from your npm pack) locally, point `.cdn(..)` at it in a tiny example router (examples/hello.rs's shape, in your scratchpad, not the repo), and take Playwright screenshots (Chromium is preinstalled; `require('playwright')`, deviceScaleFactor 2) of the page with `colorScheme: 'light'` and `colorScheme: 'dark'`. Save them to /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/scalar-theme/light.png and dark.png. Look at both yourself and fix what reads badly before replying. The CDN is unreachable from here (proxy 403), so local serving is the only way.

## Shared rules

Read /home/user/axum-autodoc/.claude/history/2026-12/release-0-3-5-finish/build/brief-shared.md and follow it, except its CHANGELOG rule (this piece writes its own entry).
