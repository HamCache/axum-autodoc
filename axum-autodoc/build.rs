#![allow(clippy::print_stdout)]

fn main() {
    println!("cargo::rustc-check-cfg=cfg(autodoc_disabled)");
    println!("cargo::rerun-if-env-changed=AXUM_AUTODOC_ENABLED");
    let value = std::env::var("AXUM_AUTODOC_ENABLED").unwrap_or_default();
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "true" | "1" | "yes" | "on" => {}
        "false" | "0" | "no" | "off" => println!("cargo::rustc-cfg=autodoc_disabled"),
        other => println!("cargo::error=AXUM_AUTODOC_ENABLED must be true or false, got {other:?}"),
    }
}
