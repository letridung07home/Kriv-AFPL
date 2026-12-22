use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn watch_rust_files(dir: &Path) {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
}

fn build_runtime(rustc: &str, runtime_src: &Path, out_lib: &Path, fake: bool) {
    let mut cmd = Command::new(rustc);
    cmd.arg("--edition=2021")
        .arg("--crate-type=staticlib")
        .arg("--crate-name=kriv_runtime")
        .arg("-C")
        .arg("opt-level=2")
        .arg("-C")
        .arg("panic=abort");
    if fake {
        cmd.arg("--cfg").arg("kriv_fake");
    }
    cmd.arg(runtime_src).arg("-o").arg(out_lib);
    let status = cmd.status().expect("failed to run rustc for the Kriv runtime");
    if !status.success() {
        panic!("rustc failed to build the Kriv runtime ({})", if fake { "fake" } else { "real" });
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let runtime_dir = manifest.join("../runtime/src");
    let runtime_src = runtime_dir.join("lib.rs");
    let header = runtime_dir.join("kriv_runtime.h");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    watch_rust_files(&runtime_dir);
    println!("cargo:rerun-if-changed={}", header.display());
    let rustc = env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    // Two runtime libraries: real providers for build/run, fake providers only for test.
    build_runtime(&rustc, &runtime_src, &out_dir.join("libkriv_runtime.a"), false);
    build_runtime(&rustc, &runtime_src, &out_dir.join("libkriv_runtime_fake.a"), true);
}
