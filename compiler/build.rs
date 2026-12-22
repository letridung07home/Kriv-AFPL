use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let runtime_src = manifest.join("../runtime/src/lib.rs");
    let header = manifest.join("../runtime/src/kriv_runtime.h");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let out_lib = out_dir.join("libkriv_runtime.a");
    println!("cargo:rerun-if-changed={}", runtime_src.display());
    println!("cargo:rerun-if-changed={}", header.display());
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let status = Command::new(&rustc)
        .arg("--edition=2021")
        .arg("--crate-type=staticlib")
        .arg("--crate-name=kriv_runtime")
        .arg("-C")
        .arg("opt-level=2")
        .arg("-C")
        .arg("panic=abort")
        .arg(&runtime_src)
        .arg("-o")
        .arg(&out_lib)
        .status()
        .expect("failed to run rustc for the Kriv runtime");
    if !status.success() {
        panic!("rustc failed to build the Kriv runtime");
    }
}
