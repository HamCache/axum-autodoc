#![allow(clippy::expect_used)]

use std::fs;
use std::path::Path;

fn first_rust_block(readme: &str) -> String {
    let start = readme.find("```rust\n").expect("README has no rust block") + "```rust\n".len();
    let end = start
        + readme[start..]
            .find("```")
            .expect("rust block is not closed");
    readme[start..end].to_string()
}

fn without_run_line(source: &str) -> String {
    source
        .lines()
        .skip_while(|line| line.starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn crate_page_hello_block(lib: &str) -> String {
    let section = lib
        .find("//! # A complete program")
        .expect("lib.rs has no complete program section");
    let fence = "//! ```no_run\n";
    let start = section
        + lib[section..]
            .find(fence)
            .expect("complete program has no no_run block")
        + fence.len();
    let end = start
        + lib[start..]
            .find("//! ```")
            .expect("no_run block is not closed");
    lib[start..end]
        .lines()
        .map(|line| {
            line.strip_prefix("//! ")
                .or_else(|| line.strip_prefix("//!"))
                .expect("crate page line is not a doc comment")
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[test]
fn readme_first_block_is_the_hello_example() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = fs::read_to_string(root.join("../README.md")).expect("README.md");
    let example = fs::read_to_string(root.join("examples/hello.rs")).expect("examples/hello.rs");

    assert_eq!(first_rust_block(&readme), without_run_line(&example));
}

#[test]
fn crate_page_hello_block_is_the_hello_example() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = fs::read_to_string(root.join("src/lib.rs")).expect("src/lib.rs");
    let example = fs::read_to_string(root.join("examples/hello.rs")).expect("examples/hello.rs");

    assert_eq!(crate_page_hello_block(&lib), without_run_line(&example));
}
