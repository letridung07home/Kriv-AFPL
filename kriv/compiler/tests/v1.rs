//! v1 integration test for the v1 scaffold after all three Phase 1 features
//! were rejected and reverted (2026-12-25).
//!
//! The separate `kriv-v1` binary keeps the v1 spec command and the v1 file
//! layout, and currently applies the same language rules as frozen v0.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn v1() -> &'static str {
    env!("CARGO_BIN_EXE_kriv-v1")
}

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn v1_baseline_keeps_e344_and_v1_spec() {
    let work = work_dir("v1-baseline");
    let source = "fn f(n: Int) -> Int {\n  let i = 0\n  while i < n {\n    i = i + 1\n  }\n  return i\n}\n";
    fs::write(work.join("app.kriv"), source).unwrap();
    let check = Command::new(v1())
        .args(["check", "--json", "app.kriv"])
        .current_dir(&work)
        .output()
        .expect("run kriv-v1 check");
    assert_eq!(check.status.code(), Some(1), "v1 baseline must reject while");
    let out = String::from_utf8_lossy(&check.stdout);
    assert_eq!(
        out.trim(),
        r#"[{"code":"KRV-E344","file":"app.kriv","line":3,"column":3,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}]"#,
        "v1 baseline must report only the v0 while no-fix error"
    );

    let spec = Command::new(v1())
        .arg("spec")
        .current_dir(&work)
        .output()
        .expect("run kriv-v1 spec");
    assert!(spec.status.success(), "kriv-v1 spec failed");
    let text = String::from_utf8_lossy(&spec.stdout);
    let reference = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../spec/v1/reference.md"),
    )
    .unwrap();
    assert!(text.starts_with(reference.trim_end()), "v1 spec must start with the v1 reference");
    assert!(!reference.contains("`while`"), "the reverted v1 reference must not advertise while");
    assert!(text.contains("- `KRV-E344` no-fix — `Kriv uses for loops, not while`"), "v1 spec must list E344");
}
