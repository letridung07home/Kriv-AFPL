//! v1 integration test for the v1 scaffold baseline: G1 core syntax (`while`,
//! bare statement `match` arms, `from` names, `?.`/`??`/`?:`), G2 stdlib
//! updates, G3 generics/interfaces/aliases, G4 numbers and text, and G5
//! Result and try.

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
    // G4 baseline: Float, Float literals, Json.Float, math, the new catalog
    // rows, and the extended stdlib. The keyword list stays unchanged.
    assert!(
        reference.contains("Float literals: digits, optional `.` fraction, optional `e`/`E` exponent, at least one (`1.5`, `1e3`; no `1.`/`.5`); non-finite KRV-E362."),
        "the v1 reference must include Float literals"
    );
    assert!(
        reference.contains("`Float` (finite IEEE binary64; no NaN/Infinity; `/0` KRV-R002; overflow KRV-R010)"),
        "the v1 reference must include the Float type"
    );
    assert!(
        reference.contains("`Json = Null | Bool(Bool) | Int(Int) | Float(Float) | Str(String) | Arr([Json]) | Obj(Map<Json>)`"),
        "the v1 reference must include Json.Float"
    );
    assert!(
        reference.contains("stdlib namespaces `console fs http json math net random str time fake`"),
        "the v1 reference must reserve the math namespace"
    );
    assert!(
        reference.contains("Float literals/patterns print canonically as `str.from_float`"),
        "the v1 reference must cover Float formatting"
    );
    let keywords = "Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `try` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`";
    assert!(reference.contains(keywords), "the v1 keyword list must include G5 try after fail");
    assert_eq!(keywords.matches('`').count() / 2, 27, "the v1 keyword list must have 27 entries");
    assert!(!keywords.contains("Float"), "Float is a built-in type name, not a keyword");
    assert!(!keywords.contains("Result"), "Result is a built-in type name, not a keyword");
    for line in [
        "- `KRV-E362` no-fix — `number literal out of range`",
        "- `KRV-R010` no-fix — `number out of range`",
    ] {
        assert!(text.contains(line), "v1 catalog must list: {line}");
    }
    for line in [
        "- `str.from_float(x: Float) -> String` — canonical finite decimal text",
        "- `str.parse_float(s: String) -> Float | Null` — optional leading `-`",
        "- `str.from_code_point(code: Int) -> String` — one-scalar String",
        "- `math.abs(x: Float) -> Float` — absolute value.",
        "- `math.to_int(x: Float) -> Int` — truncate toward zero; out of Int range: KRV-R010.",
        "- `String.is_digit() -> Bool` — true when `s` is one ASCII digit `0`-`9`.",
        "- `String.code_point(i: Int) -> Int` — Unicode scalar value at scalar index `i`; out of range: KRV-R003.",
        "- `List.sort()` — in place, stable, ascending (Int and Float numeric, String by scalar order). Only `[Int]`, `[Float]`, and `[String]`; other element types: KRV-E332.",
    ] {
        assert!(text.contains(line), "v1 spec must print the G4 stdlib line: {line}");
    }
    let stdlib = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../spec/v1/stdlib.md"),
    )
    .unwrap();
    let sigs = stdlib.lines().filter(|l| l.starts_with("- `")).count();
    assert_eq!(sigs, 78, "the v1 stdlib must have 78 signature lines");
    let counts = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../spec/v1/counts.md"),
    )
    .unwrap();
    assert!(counts.contains("| Stdlib signatures | 78 |"), "the v1 counts ledger must record 78 stdlib signatures");
    // G5 baseline: Result<T, E>, try, the new catalog rows, the raised budget,
    // and the unchanged stdlib.
    assert!(
        reference.contains("`Result<T, E> = Ok(T) | Err(E)`"),
        "the v1 reference must include the built-in Result type"
    );
    assert!(
        reference.contains("`try expr`: `expr` is `Result<T, E>` and runs once; `Ok(v)` yields `v`; `Err(e)` returns `Err(e)` from the nearest function or lambda, whose result is `Result<U, F>` with `E` fitting `F`."),
        "the v1 reference must include the try expression rule"
    );
    assert!(
        reference.contains("unary `-` `not` `try`"),
        "the v1 reference precedence must include try"
    );
    assert!(
        reference.contains("after `try` and `,`/`:`"),
        "the v1 reference formatter rule must cover try spacing"
    );
    for code in ["KRV-E363", "KRV-E364", "KRV-E365"] {
        let line = format!("- `{}` no-fix", code);
        assert!(text.contains(&line), "v1 catalog must list: {line}");
    }
    for line in [
        "- `List.sort_by(cmp: fn(T, T) -> Int)` — in place, stable",
        "- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold",
    ] {
        assert!(text.contains(line), "v1 stdlib must stay at 78 lines: {line}");
    }
    assert_eq!(stdlib.lines().filter(|l| l.starts_with("- `")).count(), 78, "the v1 stdlib must still have 78 signature lines");
    assert!(counts.contains("| Error codes | 105 |"), "the v1 counts ledger must record 105 error codes");
    assert!(counts.contains("| Compile codes | 89 (17 `fix`, 72 `no-fix` with reasons) |"), "the v1 counts ledger must record the compile split");
    assert!(counts.contains("| Reference characters | 10,023 |"), "the v1 counts ledger must record the G5 reference characters");
    assert!(counts.contains("| Reference words | 1,536 |"), "the v1 counts ledger must record the G5 reference words");
    assert!(counts.contains("2,948 (budget 2,950)"), "the v1 counts ledger must record the G5 CI token gate");
    assert!(counts.contains("| Stdlib signatures | 78 |"), "the v1 counts ledger must keep 78 stdlib signatures");
}
