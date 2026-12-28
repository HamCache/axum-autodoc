---
name: docs-page-link
description: Open before changing how the docs page links to its document, or its path handling
type: decision
---

**Rule:** The docs page links to its document with a link relative to the page (`DocsPage::spec_href`), except for a page on a wildcard path, which keeps the configured spec path. `DocsPage::spec_url` stays the configured path.

**Means:** The relative link works when the app is nested under a prefix and behind a proxy that strips one. It does not reach the document when the page or the document is at `/` in a nested app, when the page is opened with a trailing slash its path does not have, when a proxy serves the page at another depth, or for a wildcard page under a prefix. These limits are accepted, listed in the guide, and the ones a test can reach are pinned in `tests/docs_under_prefix.rs`.

**Why:** The router does not know the prefix it is mounted under, so an absolute link is always wrong there. A wildcard page (`/docs/{*page}`) has no fixed depth, and a relative link broke it even without a prefix, where 0.3.5 worked.

**How to apply:** Keep `spec_url` unchanged for custom renderers. A test that follows the link must check the content type too: on a wildcard path the wrong address also answers 200, with the HTML page.
