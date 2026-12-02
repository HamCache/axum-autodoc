#![cfg(not(autodoc_disabled))]
#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::{Command, Output};

fn check_crate(dir: &Path, enabled: &str) -> Output {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"switch_probe\"\nversion = \"0.0.0\"\nedition = \"2024\"\nbuild = \"build.rs\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/lib.rs"), "").unwrap();
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/build.rs"),
        dir.join("build.rs"),
    )
    .unwrap();
    Command::new(std::env::var("CARGO").unwrap())
        .args(["check", "--quiet", "--manifest-path"])
        .arg(dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env("AXUM_AUTODOC_ENABLED", enabled)
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output()
        .unwrap()
}

#[test]
fn enabled_typo_fails_the_build() {
    let dir = std::env::temp_dir().join(format!("axum-autodoc-switch-{}", std::process::id()));
    let ok = check_crate(&dir, "false");
    let typo = check_crate(&dir, "flase");
    let stderr = String::from_utf8_lossy(&typo.stderr).into_owned();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(!typo.status.success(), "{stderr}");
    assert!(stderr.contains("AXUM_AUTODOC_ENABLED"), "{stderr}");
    assert!(stderr.contains("flase"), "{stderr}");
}
