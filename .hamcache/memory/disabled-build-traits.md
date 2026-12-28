---
name: disabled-build-traits
description: Open before testing a DocInput or DocOutput impl in the disabled build
type: gotcha
---

**Rule:** In the disabled build the router accepts a handler whose return type has no `DocOutput` impl, so a route test there does not prove the impl exists.

**Means:** A missing impl in `src/adapters/inbound/http/disabled/impls.rs` breaks only users who write the bound themselves, such as `fn f<T: DocOutput>()`. In the normal build a route test does catch it.

**Why:** The disabled `DocHandler` does not check the return type. Deleting the impl for the crate's `NoContent` left a route test green.

**How to apply:** When you add a type to the disabled build, also assert the trait with a generic function, as `tests/disabled.rs` does for `NoContent`.
