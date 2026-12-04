# Notes the builders left for the docs pieces

- diagnostics (R13): every compile-error note links https://axum-autodoc.hamcache.work/guide/troubleshooting, so guide-new-pages must create docs/guide/troubleshooting.md with that slug. `Documented` is a wrapper struct (`Documented<R, D>`), not a derive: the page tells a user to implement `DocOutput`, wrap the response in `Documented`, or, with the `macros` feature, use `#[api(response(.., body = ..))]`. The four messages: "`{Self}` cannot be documented as a request input", "`{Self}` cannot be documented as a response", "this handler cannot be documented", "this typed handler cannot be documented" (one argument or the return type is not documented and the compiler cannot say which).
- jwt-auth (R17, R18) guide paragraph: "A token is accepted only when its signature and algorithm match the key, `exp` is present and not more than 60 seconds past, `nbf` (when present) is not more than 60 seconds ahead, and `aud` and `iss` match any you set with `with_validation`. The 60 s leeway is one setting for `exp` and `nbf`. An HMAC secret should be at least 32 bytes for HS256, 48 for HS384 and 64 for HS512 (RFC 7518 section 3.2)."
- jwt-auth changelog line: "Security: `JwtKeys` now rejects a token whose `nbf` is more than 60 seconds in the future. It was accepted before. Tokens without `nbf` and tokens past their `nbf` are unaffected, and the rejection is the existing 401 `invalid token`."
- extra-impls (R14): build/r14-coverage.md.
- compat-ports (R21): the 8 served examples now build their router in `fn app() -> Result<Router, Box<dyn Error>>` and `main` binds the same port. docs/guide/getting-started.md:114 shows the bind after `.try_finish(state)?;`; it still reads as a standalone snippet, but guide-fixes should check it against readme.rs, and the examples index (R28) can name the `app()` shape.
- round 1b: with validate_nbf on, jsonwebtoken also rejects a malformed `nbf` claim (validation.rs:274), accepted in 0.3.4: name it in the changelog beside the nbf fix. The closing piece also raises `proc-macro2` in axum-autodoc-macros/Cargo.toml from 1.0.83 to 1.0.91 (syn 3.0.10's own floor).

## Left by guide-fixes for a later fix piece (lead)
- axum-autodoc/src/api_surface.rs ~410: Swagger `.cdn(..)` rustdoc example passes a script URL; it takes a base URL.
- docs/.vitepress/config.mts:227: description says "axum 0.8"; the floor is 0.8.4.
- README.md:67: `bun check-snippets.ts` reports it "not taken from axum-autodoc/examples".
- build/r14-coverage.md has two wrong workarounds; docs/guide/inference.md holds the probed ones.
- README.md:125 garde feature row lists Body<T>, Query<T>, Params<T> but not Headers<T>, Cookies<T> (fix-round-1c left it).
