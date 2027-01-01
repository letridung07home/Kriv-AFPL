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

fn apply_twice(f: fn(Int) -> Int, x: Int) -> Int {
  return f(f(x))
}

test "baseline" {
  let edges = [Edge { from: "a", cost: null }]
  expect label(edges, "a") == "a:1"
  expect label(edges, "b") == "missing b"
  let inc = fn(x: Int) -> Int {
    return x + 1
  }
  expect apply_twice(inc, 1) == 3
  let maybe: (fn(Int) -> Int) | Null = inc
  expect (maybe ?? inc)(4) == 5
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
        reference.contains("Keywords are reserved except `from`: field, parameter or local name (not top-level)"),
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
        "- `KRV-E353` no-fix — `call needs a function, found {found}`",
        "- `KRV-E354` no-fix — `cannot compare {found}; it contains a function`",
    ] {
        assert!(text.contains(line), "v1 spec must list: {line}");
    }
    for line in [
        "- `List.sort_by(cmp: fn(T, T) -> Int)` — in place, stable",
        "- `List.map(f: fn(T) -> U) -> [U]` — new list",
        "- `List.filter(pred: fn(T) -> Bool) -> [T]` — new list",
        "- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold",
    ] {
        assert!(text.contains(line), "v1 spec must print the stdlib helper: {line}");
    }
    assert!(
        reference.contains("function types `fn(T, ...) -> R`"),
        "the v1 reference must include function types"
    );
    assert!(
        reference.contains("is an anonymous function value"),
        "the v1 reference must include lambdas"
    );
    assert!(
        reference.contains("closures capture by reference"),
        "the v1 reference must include closure capture"
    );
    assert!(!text.contains("KRV-E344"), "the v1 catalog must not list KRV-E344");
    // G3 baseline: interface keyword, generics, aliases, opaque type parameters,
    // the new catalog rows, and the unchanged stdlib.
    assert!(
        reference.contains("Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in`"),
        "the v1 reference keyword list must include interface"
    );
    assert!(
        reference.contains("Generic types (`type Box<T> = { value: T }`)"),
        "the v1 reference must include generic types"
    );
    assert!(
        reference.contains("Generic functions `fn name<T: I, U>(p: T, ...) -> R`"),
        "the v1 reference must include generic functions"
    );
    assert!(
        reference.contains("Alias `type A = T` is transparent"),
        "the v1 reference must include type aliases"
    );
    assert!(
        reference.contains("Unbounded `T` is opaque"),
        "the v1 reference must describe opaque type parameters"
    );
    for code in [
        "KRV-E355",
        "KRV-E356",
        "KRV-E357",
        "KRV-E358",
        "KRV-E359",
        "KRV-E360",
        "KRV-E361",
    ] {
        let line = format!("- `{}` no-fix", code);
        assert!(text.contains(&line), "v1 catalog must list: {line}");
    }
    for line in [
        "- `List.sort_by(cmp: fn(T, T) -> Int)` — in place, stable",
        "- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold",
    ] {
        assert!(text.contains(line), "v1 stdlib must stay unchanged: {line}");
    }
}
