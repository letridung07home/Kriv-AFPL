//! v1 integration test for the v1 scaffold with the G1 core syntax set
//! (Phase 1): `while`, bare statement `match` arms, `from` names, and
//! `?.`/`??`/`?:`.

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
fn v1_baseline_accepts_core_syntax_and_v1_spec() {
    let work = work_dir("v1-baseline");
    let source = r#"type Edge = { from: String, cost: Int | Null }
type Plan = Found { from: String } | Missing { from: String }

fn next(edges: [Edge], from: String) -> Edge | Null {
  let i = 0
  while i < edges.len {
    let e = edges[i]
    i = i + 1
    if e.from != from {
      continue
    }
    return e
  }
  return null
}

fn plan(edges: [Edge], from: String) -> Plan {
  let e = next(edges, from)
  let cost = e?.cost ?? 0
  let _ = cost
  match next(edges, from) {
    null => return Plan.Missing { from: from },
    found => return Plan.Found { from: found?.from ?? from },
  }
}

fn label(edges: [Edge], from: String) -> String {
  let p = plan(edges, from)
  return match p {
    Plan.Found { from } => from + ":" + str.from_int(1),
    Plan.Missing { from } => "missing " + from,
  }
}

test "baseline" {
  let edges = [Edge { from: "a", cost: null }]
  expect label(edges, "a") == "a:1"
  expect label(edges, "b") == "missing b"
}
"#;
    fs::write(work.join("app.kriv"), source).unwrap();
    let check = Command::new(v1())
        .args(["check", "--json", "app.kriv"])
        .current_dir(&work)
        .output()
        .expect("run kriv-v1 check");
    assert!(
        check.status.success(),
        "v1 must accept the G1 core syntax set: {}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&check.stdout).trim(), "[]");

    let test = Command::new(v1())
        .args(["test", "app.kriv"])
        .current_dir(&work)
        .output()
        .expect("run kriv-v1 test");
    assert!(
        test.status.success(),
        "v1 baseline tests failed: {}{}",
        String::from_utf8_lossy(&test.stdout),
        String::from_utf8_lossy(&test.stderr)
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
    assert!(reference.contains("`while`"), "the v1 reference must include while");
    assert!(
        reference.contains("`from`: field, parameter or local name (not top-level)"),
        "the v1 reference must give the from exception"
    );
    assert!(
        reference.contains("`for` `while` `in`"),
        "the v1 reference keyword list must include while"
    );
    for line in [
        "- `KRV-E349` no-fix — `?. needs a nullable base, found {found}`",
        "- `KRV-E350` no-fix — `?? needs a nullable left, found {found}`",
        "- `KRV-E351` no-fix — `?? right has type {found}, expected {needed}`",
        "- `KRV-E352` no-fix — `?: branch has type {found}, expected {needed}`",
    ] {
        assert!(text.contains(line), "v1 spec must list: {line}");
    }
    assert!(!text.contains("KRV-E344"), "the v1 catalog must not list KRV-E344");
}
