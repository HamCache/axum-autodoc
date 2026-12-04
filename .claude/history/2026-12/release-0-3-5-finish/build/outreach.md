# axum-autodoc 0.3.5: outreach drafts (R35)

The maintainer posts these after the release, in this order; nothing here has been sent. Each claim is one the repository proves: the numbers come from the 0.3.5 CHANGELOG and the CI `startup` job on a GitHub `ubuntu-latest` runner at `c89da75`. Check the version on crates.io and the links before posting.

## 1. awesome-axum (a one-line pull request)

The list's repository was not checked from here (this session reaches only the crate's own repositories): find the current awesome-axum list, and axum's own ecosystem list in the axum repository if it still has one, and check each one's contribution rules. Add the line under the section that lists OpenAPI or documentation libraries, following the list's own format (name, link, one sentence):

```markdown
- [axum-autodoc](https://github.com/HamCache/axum-autodoc) - OpenAPI 3.2 document, Scalar or Swagger UI page and a typed TypeScript client, inferred from plain axum handlers with no per-handler annotations.
```

Pull request title: `Add axum-autodoc`. Body: `OpenAPI for axum, inferred from handler signatures. MIT/Apache-2.0, on crates.io and docs.rs.`

## 2. users.rust-lang.org (category: announcements)

Title: `axum-autodoc 0.3.5: OpenAPI and a TypeScript client from plain axum handlers`

```markdown
axum-autodoc generates an OpenAPI 3.2 document, a Scalar or Swagger UI page and a typed TypeScript client from plain axum handlers. There is no per-handler annotation: the paths, parameters, bodies, responses, validation errors and security requirements are read from the handler signatures.

A complete program:

```rust
(paste examples/hello.rs here: two handlers, an ApiRouter and main)
```

Run it and open http://localhost:3000/openapi.

What 0.3.5 brings:

- `finish()` at 1,000 routes takes about 70 to 90 ms on a GitHub Actions runner, down from about 45 s in 0.3.4.
- A handler or type the crate cannot document now fails to compile with a message that names the type and the usual fixes, instead of a bare trait-bound error.
- The spec, the docs page and the client are served with an ETag and answer 304 to a repeat request.
- `JwtKeys` refuses a token whose `nbf` is in the future, and the default docs page loads its CDN scripts with subresource integrity.
- New guide pages: adding it to an existing app, migrating from utoipa and aide, production, performance and troubleshooting.

Every generated document and client keeps its bytes from 0.3.4, and handlers are written the same way.

Docs: https://axum-autodoc.hamcache.work/ · crates.io: https://crates.io/crates/axum-autodoc · repository: https://github.com/HamCache/axum-autodoc

Feedback is welcome, especially from anyone who has tried utoipa or aide on a large API: what would you need to switch?
```

## 3. r/rust (a few days after the forum post)

Title: `axum-autodoc: OpenAPI docs and a typed TypeScript client from plain axum handlers, no annotations`

Lead with the 20-line example and a screenshot of the docs page, then the TypeScript client:

```markdown
I maintain axum-autodoc, a crate that reads your axum handler signatures and serves an OpenAPI 3.2 document, a Scalar or Swagger UI page and a typed TypeScript client. Handlers stay plain async functions; there is nothing to annotate.

(the hello example)

The same router serves `/client.ts`, a typed client for your frontend:

(three lines of TypeScript calling getUser and reading a typed result)

0.3.5 makes start-up linear (1,000 routes in under 0.1 s on a CI runner, from 45 s), adds compile errors that say what is wrong, and fills out the guide. How it compares with utoipa and aide: https://axum-autodoc.hamcache.work/guide/why

Questions and criticism welcome.
```

## 4. Tokio Discord, #axum

```text
Hi all, I've published axum-autodoc 0.3.5: OpenAPI 3.2 + Scalar/Swagger page + typed TS client, inferred from plain axum handlers (no annotations). Looking for feedback from people running larger APIs: https://github.com/HamCache/axum-autodoc
```

## 5. Later

- This Week in Rust: submit a hand-written walkthrough (a blog post that builds a small API and its TypeScript client), not the release notes.
- Crate of the Week: once someone other than the maintainer uses the crate.
- awesome-rust: once the crate passes that list's bar.
- A reproducible comparison against utoipa and aide: one API written three ways, with line counts and the generated documents side by side.
