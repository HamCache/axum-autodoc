Open the README with a program that builds as pasted

The first screen is now examples/hello.rs: two plain handlers with no
annotations, an ApiRouter and main, then the URL to open, so the claim
that handlers need no per-handler attribute holds at first sight;
#[api] follows as optional polish. Install names the four cargo add
lines, with garde and jwt moved to "add when you need them". A test
keeps the README block and hello.rs equal, and CI starts hello and
fetches its docs page and document. Every example gains a run line,
the axum floor reads 0.8.4, and the README gains a stability note and
a paragraph on how the crate is built and proven.
