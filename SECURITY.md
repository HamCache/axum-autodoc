# Security policy

## Supported versions

axum-autodoc is before 1.0, so security fixes go into the latest minor release only.

| Version | Supported |
| ------- | --------- |
| 0.4.x   | ✅        |
| < 0.4   | ❌        |

## Reporting a vulnerability

Please **do not** open a public issue for a security problem.

Report it privately through GitHub instead: go to the [Security tab](https://github.com/HamCache/axum-autodoc/security) and choose **Report a vulnerability**.

Useful things to include:

- the affected version and features (for example `jwt`, `garde`, `validator`, `multipart`)
- a minimal handler or router that shows the problem
- what an attacker could do with it

You can expect a first reply within 7 days. Once a fix is released, the advisory is published on GitHub and to the [RustSec advisory database](https://rustsec.org), crediting you unless you prefer not to be named.

Areas where a report is especially welcome: the `Auth<C>` bearer extractor and `JwtKeys` (token validation, and the choice of a key from a JWKS), the `ApiKey<T>` extractor and `api_key_matches`, request validation in `Body<T>`, `Query<T>` and `Params<T>` and their `with_validator` twins, a docs route that `map_docs` or `add_openapi` should protect and does not, a document that names a route it leaves out, multipart parsing in `Upload<T>`, and anything that lets the served docs page or TypeScript client run code it should not.
