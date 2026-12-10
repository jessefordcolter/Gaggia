use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR not set by cargo"));

    fs::copy("memory.x", out_dir.join("memory.x"))
        .expect("failed to copy memory.x into OUT_DIR — is memory.x in the runner/ directory?");

    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rerun-if-changed=memory.x");
}
