use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo::rerun-if-changed=styles");
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-env-changed=TAILWINDCSS");

    let bin = env::var("TAILWINDCSS").unwrap_or_else(|_| "tailwindcss".into());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("site.css");

    let status = Command::new(&bin)
        .args(["-i", "styles/input.css", "--minify", "-o"])
        .arg(&out)
        .status()
        .unwrap_or_else(|e| panic!("could not run `{bin}`: {e}"));

    assert!(status.success(), "tailwindcss failed");
}
