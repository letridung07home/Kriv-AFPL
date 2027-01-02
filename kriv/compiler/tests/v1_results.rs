//! v1 Phase 1 tests for growth set 5: `Result<T, E>` and `try expr`. The
//! default `kriv` binary keeps v0 rules.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn v1() -> &'static str {
    env!("CARGO_BIN_EXE_kriv-v1")
}

fn v0() -> &'static str {
    env!("CARGO_BIN_EXE_kriv")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read_repo(rel: &str) -> String {
    fs::read_to_string(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {}: {}", rel, e))
}

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn run_v1(args: &[&str], cwd: &Path) -> Output {
    Command::new(v1()).args(args).current_dir(cwd).output().expect("run compiler")
}

fn run_v0(args: &[&str], cwd: &Path) -> Output {
    Command::new(v0()).args(args).current_dir(cwd).output().expect("run v0 compiler")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn code_count(txt: &str, code: &str) -> usize {
    txt.matches(&format!("\"code\":\"{}\"", code)).count()
}

fn err_total(txt: &str) -> usize {
    txt.matches("\"code\":\"KRV-").count()
}

fn check_clean(work: &Path, file: &str) {
    let out = run_v1(&["check", "--json", file], work);
    assert!(
        out.status.success(),
        "expected clean check for {}: {}{}",
        file,
        stdout(&out),
        stderr(&out)
    );
    assert_eq!(stdout(&out).trim(), "[]", "expected no errors for {}", file);
}

fn check_ok(work: &Path, name: &str, text: &str) {
    fs::write(work.join(name), text).unwrap();
    check_clean(work, name);
}

fn check_err(work: &Path, name: &str, text: &str) -> String {
    fs::write(work.join(name), text).unwrap();
    let out = run_v1(&["check", "--json", name], work);
    let txt = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(1),
        "expected check failure for {}: {}{}",
        name,
        txt,
        stderr(&out)
    );
    txt
}

fn check_err_exact(work: &Path, name: &str, text: &str, code: &str) -> String {
    let txt = check_err(work, name, text);
    assert_eq!(err_total(&txt), 1, "expected only {}: {}", code, txt);
    assert_eq!(code_count(&txt, code), 1, "missing {}: {}", code, txt);
    txt
}

fn check_err_json(work: &Path, name: &str, text: &str, code: &str, expected: &str) {
    let txt = check_err_exact(work, name, text, code);
    assert_eq!(txt.trim(), expected, "exact JSON for {}", name);
}

fn check_v0_err_json(work: &Path, name: &str, text: &str, code: &str, expected: &str) {
    fs::write(work.join(name), text).unwrap();
    let out = run_v0(&["check", "--json", name], work);
    let txt = stdout(&out);
    assert_eq!(
        out.status.code(),
        Some(1),
        "expected v0 check failure for {}: {}{}",
        name,
        txt,
        stderr(&out)
    );
    assert_eq!(err_total(&txt), 1, "expected only {} in v0: {}", code, txt);
    assert_eq!(code_count(&txt, code), 1, "missing {} in v0: {}", code, txt);
    assert_eq!(txt.trim(), expected, "exact v0 JSON for {}", name);
}

fn test_ok(work: &Path, name: &str, text: &str) -> String {
    fs::write(work.join(name), text).unwrap();
    let out = run_v1(&["test", name], work);
    let txt = stdout(&out);
    assert!(
        out.status.success(),
        "v1 tests failed for {}: {}{}",
        name,
        txt,
        stderr(&out)
    );
    assert!(txt.contains("0 failed"), "unexpected test report: {}", txt);
    txt
}

fn fmt_text(work: &Path, name: &str, text: &str) -> String {
    fs::write(work.join(name), text).unwrap();
    let out = run_v1(&["fmt", name], work);
    assert!(
        out.status.success(),
        "fmt failed for {}: {}{}",
        name,
        stdout(&out),
        stderr(&out)
    );
    stdout(&out)
}

fn fmt_canonical(work: &Path, name: &str, text: &str) -> String {
    let formatted = fmt_text(work, name, text);
    let twice = fmt_text(work, name, &formatted);
    assert_eq!(formatted, twice, "{} formatting twice must change nothing", name);
    let chk = run_v1(&["fmt", "--check", name], work);
    assert!(
        chk.status.success(),
        "{} fmt --check failed: {}{}",
        name,
        stdout(&chk),
        stderr(&chk)
    );
    formatted
}

// ---------------------------------------------------------------------------
// Result type, construction, patterns, and generics (9 tests)
// ---------------------------------------------------------------------------

#[test]
fn result_values_and_structural_equality() {
    let work = work_dir("g5-result-values");
    let src = r#"fn side(log: [Int], v: Int) -> Int {
  log.push(v)
  return v
}

fn make(log: [Int]) -> Result<Int, String> {
  return Result<Int, String>.Ok(side(log, 7))
}

test "result values and structural equality" {
  let a: Result<Int, String> = Result<Int, String>.Ok(1)
  let b = Result<Int, String>.Ok(2)
  let e = Result<Int, String>.Err("bad")
  expect a == a
  expect a != b
  expect e == Result<Int, String>.Err("bad")
  expect e != Result<Int, String>.Err("worse")
  expect a != e
  expect Result<Int, String>.Ok(1) == Result<Int, String>.Ok(1)
  expect Result<Int, String>.Ok(1) != Result<Int, String>.Err("bad")
  let xs: [Result<Int, String>] = [a, e, b]
  expect xs[0] == a
  expect xs[1] == e
  expect xs[2] != a
  let log: [Int] = []
  let made = make(log)
  expect made == Result<Int, String>.Ok(7)
  expect log == [7]
  let nested_ok: Result<Result<Int, String>, String> = Result<Result<Int, String>, String>.Ok(Result<Int, String>.Ok(5))
  let nested_again: Result<Result<Int, String>, String> = Result<Result<Int, String>, String>.Ok(Result<Int, String>.Ok(5))
  let nested_err: Result<Result<Int, String>, String> = Result<Result<Int, String>, String>.Ok(Result<Int, String>.Err("inner"))
  expect nested_ok == nested_again
  expect nested_ok != nested_err
  expect Result<Result<Int, String>, String>.Err("outer") != nested_ok
}
"#;
    let txt = test_ok(&work, "values.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn result_patterns_infer_and_nest() {
    let work = work_dir("g5-result-patterns");
    let src = r#"type Status = Ready { code: Int } | Failed { reason: String }
type Boxed = Has { r: Result<Int, String> } | Empty

fn describe(r: Result<Int, String>) -> String {
  return match r {
    Result.Ok(v) => "ok " + str.from_int(v),
    Result.Err(e) => "err " + e,
  }
}

fn ignored(r: Result<Int, String>) -> Int {
  return match r {
    Result.Ok(_) => 1,
    Result.Err(_) => 0,
  }
}

fn status_text(r: Result<Status, String>) -> String {
  return match r {
    Result.Ok(Status.Ready { code }) => "ready " + str.from_int(code),
    Result.Ok(Status.Failed { reason }) => "failed " + reason,
    Result.Err(e) => "err " + e,
  }
}

fn nested(r: Result<Result<Int, String>, String>) -> String {
  return match r {
    Result.Ok(Result.Ok(v)) => "ok " + str.from_int(v),
    Result.Ok(Result.Err(e)) => "inner " + e,
    Result.Err(e) => "outer " + e,
  }
}

fn boxed(b: Boxed) -> Int {
  return match b {
    Boxed.Has { r: Result.Ok(v) } => v,
    Boxed.Has { r: Result.Err(_) } => -1,
    Boxed.Empty => -2,
  }
}

test "patterns infer type arguments and nest" {
  expect describe(Result<Int, String>.Ok(4)) == "ok 4"
  expect describe(Result<Int, String>.Err("no")) == "err no"
  expect ignored(Result<Int, String>.Ok(4)) == 1
  expect ignored(Result<Int, String>.Err("no")) == 0
  expect status_text(Result<Status, String>.Ok(Status.Ready { code: 200 })) == "ready 200"
  expect status_text(Result<Status, String>.Ok(Status.Failed { reason: "io" })) == "failed io"
  expect status_text(Result<Status, String>.Err("none")) == "err none"
  expect nested(Result<Result<Int, String>, String>.Ok(Result<Int, String>.Ok(8))) == "ok 8"
  expect nested(Result<Result<Int, String>, String>.Ok(Result<Int, String>.Err("in"))) == "inner in"
  expect nested(Result<Result<Int, String>, String>.Err("out")) == "outer out"
  expect boxed(Boxed.Has { r: Result<Int, String>.Ok(9) }) == 9
  expect boxed(Boxed.Has { r: Result<Int, String>.Err("x") }) == -1
  expect boxed(Boxed.Empty) == -2
}
"#;
    let txt = test_ok(&work, "patterns.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn result_match_exhaustive_and_e313() {
    let work = work_dir("g5-result-exhaustive");
    let ok = r#"type IntResult = Result<Int, String>

fn direct(r: Result<Int, String>) -> Int {
  return match r {
    Result.Ok(v) => v,
    Result.Err(_) => -1,
  }
}

fn alias(r: IntResult) -> Int {
  return match r {
    IntResult.Ok(v) => v,
    IntResult.Err(_) => -2,
  }
}

fn mixed(r: IntResult) -> Int {
  return match r {
    Result.Ok(v) => v,
    IntResult.Err(_) => -3,
  }
}

fn wildcard(r: Result<Int, String>) -> Int {
  return match r {
    Result.Ok(v) => v,
    _ => -4,
  }
}

test "exhaustive result matches" {
  expect direct(Result<Int, String>.Ok(1)) == 1
  expect direct(Result<Int, String>.Err("x")) == -1
  expect alias(IntResult.Ok(2)) == 2
  expect alias(IntResult.Err("x")) == -2
  expect mixed(IntResult.Ok(3)) == 3
  expect mixed(IntResult.Err("x")) == -3
  expect wildcard(Result<Int, String>.Ok(4)) == 4
  expect wildcard(Result<Int, String>.Err("x")) == -4
}
"#;
    check_ok(&work, "exhaustive.kriv", ok);
    test_ok(&work, "exhaustive.kriv", ok);

    let missing_err = "fn f(r: Result<Int, String>) -> Int {\n  return match r {\n    Result.Ok(v) => v,\n  }\n}\n";
    check_err_json(
        &work,
        "missing_err.kriv",
        missing_err,
        "KRV-E313",
        r#"[{"code":"KRV-E313","file":"missing_err.kriv","line":2,"column":10,"state":"no-fix","message":"match is not exhaustive; missing Err","found":"missing Err","needed":"arms covering all variants"}]"#,
    );

    let missing_ok = "type R = Result<Int, String>\nfn f(r: R) -> Int {\n  return match r {\n    R.Err(_) => 0,\n  }\n}\n";
    check_err_json(
        &work,
        "missing_ok.kriv",
        missing_ok,
        "KRV-E313",
        r#"[{"code":"KRV-E313","file":"missing_ok.kriv","line":3,"column":10,"state":"no-fix","message":"match is not exhaustive; missing Ok","found":"missing Ok","needed":"arms covering all variants"}]"#,
    );
}

#[test]
fn result_alias_construction_patterns_and_cycles() {
    let work = work_dir("g5-result-alias");
    let src = r#"type IntResult = Result<Int, String>
type StrResult = Result<String, Int>
type ParseError = Missing { key: String } | Invalid { key: String, detail: String }
type ParseResult = Result<Int, ParseError>

fn parse(ok: Bool) -> ParseResult {
  if ok {
    return ParseResult.Ok(5)
  }
  return ParseResult.Err(ParseError.Missing { key: "port" })
}

fn propagate(ok: Bool) -> ParseResult {
  let n = try parse(ok)
  return ParseResult.Ok(n + 1)
}

fn text(r: ParseResult) -> String {
  return match r {
    ParseResult.Ok(v) => "ok " + str.from_int(v),
    Result.Err(ParseError.Missing { key }) => "missing " + key,
    Result.Err(ParseError.Invalid { key, detail }) => key + ":" + detail,
  }
}

test "aliases expand in construction, patterns, and try" {
  let a = IntResult.Ok(1)
  let b = Result<Int, String>.Ok(1)
  expect a == b
  expect IntResult.Err("bad") == Result<Int, String>.Err("bad")
  expect StrResult.Ok("s") == Result<String, Int>.Ok("s")
  expect StrResult.Err(2) == Result<String, Int>.Err(2)
  let ok: IntResult = IntResult.Ok(3)
  let err: IntResult = IntResult.Err("x")
  let from_match = match ok {
    IntResult.Ok(v) => v,
    IntResult.Err(_) => -1,
  }
  let from_err = mix(err)
  expect from_match == 3
  expect from_err == "x"
  expect parse(true) == ParseResult.Ok(5)
  expect parse(false) == ParseResult.Err(ParseError.Missing { key: "port" })
  expect propagate(true) == ParseResult.Ok(6)
  expect propagate(false) == ParseResult.Err(ParseError.Missing { key: "port" })
  expect text(ParseResult.Ok(2)) == "ok 2"
  expect text(ParseResult.Err(ParseError.Missing { key: "host" })) == "missing host"
  expect text(ParseResult.Err(ParseError.Invalid { key: "port", detail: "bad" })) == "port:bad"
}

fn mix(r: IntResult) -> String {
  return match r {
    Result.Ok(_) => "value",
    IntResult.Err(e) => e,
  }
}
"#;
    let txt = test_ok(&work, "alias.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);

    let cycle = "type A = Result<B, String>\ntype B = Result<A, String>\n";
    check_err_json(
        &work,
        "cycle.kriv",
        cycle,
        "KRV-E357",
        r#"[{"code":"KRV-E357","file":"cycle.kriv","line":1,"column":6,"state":"no-fix","message":"type alias cycle: cycle.kriv.A -> cycle.kriv.B -> cycle.kriv.A","found":"cycle.kriv.A -> cycle.kriv.B -> cycle.kriv.A","needed":"acyclic aliases"}]"#,
    );
}

#[test]
fn result_generic_functions_monomorphize() {
    let work = work_dir("g5-result-generics");
    let src = r#"fn wrap<T>(v: T) -> Result<T, String> {
  return Result<T, String>.Ok(v)
}

fn fail_if_neg<T>(v: T, n: Int) -> Result<T, String> {
  if n < 0 {
    return Result<T, String>.Err("negative")
  }
  return Result<T, String>.Ok(v)
}

fn inc(n: Int) -> Int {
  return n + 1
}

fn slen(s: String) -> Int {
  return s.len
}

fn apply<T, U>(r: Result<T, String>, f: fn(T) -> U) -> Result<U, String> {
  let v = try r
  return Result<U, String>.Ok(f(v))
}

fn map_try<T, U, E>(r: Result<T, E>, f: fn(T) -> U) -> Result<U, E> {
  let v = try r
  return Result<U, E>.Ok(f(v))
}

fn unwrap_or<T>(r: Result<T, String>, d: T) -> T {
  return match r {
    Result.Ok(v) => v,
    Result.Err(_) => d,
  }
}

test "generic functions build and propagate Result" {
  expect wrap(1) == Result<Int, String>.Ok(1)
  expect wrap("a") == Result<String, String>.Ok("a")
  expect wrap(true) == Result<Bool, String>.Ok(true)
  expect fail_if_neg(5, 1) == Result<Int, String>.Ok(5)
  expect fail_if_neg(5, -1) == Result<Int, String>.Err("negative")
  expect fail_if_neg("s", 2) == Result<String, String>.Ok("s")
  expect fail_if_neg("s", -1) == Result<String, String>.Err("negative")
  expect apply(Result<Int, String>.Ok(2), inc) == Result<Int, String>.Ok(3)
  expect apply(Result<String, String>.Ok("ab"), slen) == Result<Int, String>.Ok(2)
  expect apply(Result<Int, String>.Err("e"), inc) == Result<Int, String>.Err("e")
  expect map_try(Result<Int, String>.Ok(4), inc) == Result<Int, String>.Ok(5)
  expect map_try(Result<Int, String>.Err("e"), inc) == Result<Int, String>.Err("e")
  expect unwrap_or(Result<Int, String>.Ok(8), 0) == 8
  expect unwrap_or(Result<Int, String>.Err("x"), 0) == 0
}
"#;
    let txt = test_ok(&work, "generics.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn result_in_all_type_positions_and_e354() {
    let work = work_dir("g5-result-positions");
    let src = r#"type Rec = { r: Result<Int, String>, xs: [Result<Int, String>], n: Result<Int, String> | Null }
type OnlyRes = { r: Result<Int, String> }
interface HasRes { r: Result<Int, String> }
type Wrap = Present { r: Result<Int, String> } | Absent
type Box<T> = { value: T }
type ResAlias = Result<Int, String>

fn from_iface<T: HasRes>(h: T) -> Int {
  return match h.r {
    Result.Ok(v) => v,
    Result.Err(_) => -1,
  }
}

fn unwrap_nullable(r: Result<Int, String> | Null) -> Int {
  if r == null {
    return -2
  }
  return match r {
    Result.Ok(v) => v,
    Result.Err(_) => -3,
  }
}

fn pick(m: Wrap) -> Result<Int, String> {
  return match m {
    Wrap.Present { r } => r,
    Wrap.Absent => Result<Int, String>.Err("absent"),
  }
}

fn unwrap_match(r: Result<Int, String>) -> Int {
  return match r {
    Result.Ok(v) => v,
    Result.Err(_) => -4,
  }
}

fn fn_apply(f: fn(Result<Int, String>) -> Int, r: Result<Int, String>) -> Int {
  return f(r)
}

test "Result in every type position" {
  let rec = Rec { r: Result<Int, String>.Ok(1), xs: [Result<Int, String>.Ok(2), Result<Int, String>.Err("e")], n: null }
  expect rec.r == Result<Int, String>.Ok(1)
  expect rec.xs[0] == Result<Int, String>.Ok(2)
  expect rec.xs[1] == Result<Int, String>.Err("e")
  expect rec.n == null
  let rec2 = Rec { r: Result<Int, String>.Err("x"), xs: [], n: Result<Int, String>.Ok(4) }
  let n_val = rec2.n ?? Result<Int, String>.Err("none")
  expect n_val == Result<Int, String>.Ok(4)
  expect from_iface(OnlyRes { r: Result<Int, String>.Ok(3) }) == 3
  expect from_iface(OnlyRes { r: Result<Int, String>.Err("x") }) == -1
  let nullable: Result<Int, String> | Null = Result<Int, String>.Ok(5)
  expect unwrap_nullable(nullable) == 5
  expect unwrap_nullable(null) == -2
  let nullable_err: Result<Int, String> | Null = Result<Int, String>.Err("e")
  expect unwrap_nullable(nullable_err) == -3
  let m: Map<Result<Int, String>> = { "a": Result<Int, String>.Ok(6), "b": Result<Int, String>.Err("e") }
  let got_a = m.get("a") ?? Result<Int, String>.Err("missing")
  let got_b = m.get("b") ?? Result<Int, String>.Err("missing")
  let val_a = match got_a {
    Result.Ok(v) => v,
    Result.Err(_) => -5,
  }
  let val_b = match got_b {
    Result.Ok(_) => -6,
    Result.Err(e) => e.len,
  }
  expect val_a == 6
  expect val_b == 1
  expect pick(Wrap.Present { r: Result<Int, String>.Ok(7) }) == Result<Int, String>.Ok(7)
  expect pick(Wrap.Present { r: Result<Int, String>.Err("x") }) == Result<Int, String>.Err("x")
  expect pick(Wrap.Absent) == Result<Int, String>.Err("absent")
  let b: Box<Result<Int, String>> = Box<Result<Int, String>> { value: Result<Int, String>.Ok(8) }
  expect b.value == Result<Int, String>.Ok(8)
  let alias: ResAlias = ResAlias.Ok(9)
  expect alias == Result<Int, String>.Ok(9)
  expect fn_apply(unwrap_match, Result<Int, String>.Ok(10)) == 10
  expect fn_apply(unwrap_match, Result<Int, String>.Err("x")) == -4
  let holder: fn(Result<Int, String>) -> Int = unwrap_match
  expect holder(Result<Int, String>.Ok(11)) == 11
}
"#;
    check_ok(&work, "positions.kriv", src);
    test_ok(&work, "positions.kriv", src);

    let cmp = r#"fn inc(x: Int) -> Int {
  return x + 1
}

fn main() {
  let a: Result<fn(Int) -> Int, String> = Result<fn(Int) -> Int, String>.Ok(inc)
  let b: Result<fn(Int) -> Int, String> = Result<fn(Int) -> Int, String>.Ok(inc)
  let _ = a == b
}
"#;
    check_err_json(
        &work,
        "e354.kriv",
        cmp,
        "KRV-E354",
        r#"[{"code":"KRV-E354","file":"e354.kriv","line":8,"column":11,"state":"no-fix","message":"cannot compare Result<fn(Int) -> Int, String>; it contains a function","found":"Result<fn(Int) -> Int, String>","needed":"a type without function values"}]"#,
    );
}

#[test]
fn result_reserved_name_e107_and_ok_err_free() {
    let work = work_dir("g5-result-reserved");
    check_err_json(
        &work,
        "reserved_type.kriv",
        "type Result = Int\n",
        "KRV-E107",
        r#"[{"code":"KRV-E107","file":"reserved_type.kriv","line":1,"column":6,"state":"no-fix","message":"Result is reserved","found":"Result","needed":"other name"}]"#,
    );
    check_err_json(
        &work,
        "reserved_iface.kriv",
        "interface Result { x: Int }\n",
        "KRV-E107",
        r#"[{"code":"KRV-E107","file":"reserved_iface.kriv","line":1,"column":11,"state":"no-fix","message":"Result is reserved","found":"Result","needed":"other name"}]"#,
    );
    check_err_json(
        &work,
        "reserved_tparam.kriv",
        "type Box<Result> = { v: Int }\n",
        "KRV-E107",
        r#"[{"code":"KRV-E107","file":"reserved_tparam.kriv","line":1,"column":10,"state":"no-fix","message":"Result is reserved","found":"Result","needed":"other name"}]"#,
    );
    check_err_json(
        &work,
        "reserved_fn.kriv",
        "fn f<Result>(x: Int) -> Int {\n  return x\n}\n",
        "KRV-E107",
        r#"[{"code":"KRV-E107","file":"reserved_fn.kriv","line":1,"column":6,"state":"no-fix","message":"Result is reserved","found":"Result","needed":"other name"}]"#,
    );

    let free = r#"type Ok = Int
type Err = String
type My = Ok(Int) | Err(String)

fn show(m: My) -> String {
  return match m {
    My.Ok(v) => "ok " + str.from_int(v),
    My.Err(e) => "err " + e,
  }
}

test "Ok and Err names are free" {
  expect show(My.Ok(1)) == "ok 1"
  expect show(My.Err("x")) == "err x"
  let x: Ok = 2
  let y: Err = "y"
  expect x == 2
  expect y == "y"
}
"#;
    check_ok(&work, "ok_err_free.kriv", free);
    test_ok(&work, "ok_err_free.kriv", free);
}

#[test]
fn result_wrong_arity_e112() {
    let work = work_dir("g5-result-arity");
    check_err_json(
        &work,
        "bare_type.kriv",
        "fn main() {\n  let x: Result = 1\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"bare_type.kriv","line":2,"column":10,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "one_type.kriv",
        "fn main() {\n  let x: Result<Int> = 1\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"one_type.kriv","line":2,"column":10,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result<Int>","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "three_types.kriv",
        "fn main() {\n  let x: Result<Int, String, Bool> = null\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"three_types.kriv","line":2,"column":10,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result<Int, String, Bool>","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "bare_literal.kriv",
        "fn main() {\n  let x = Result.Ok(1)\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"bare_literal.kriv","line":2,"column":11,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "one_literal.kriv",
        "fn main() {\n  let x = Result<Int>.Ok(1)\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"one_literal.kriv","line":2,"column":11,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result<Int>","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "three_literal.kriv",
        "fn main() {\n  let x = Result<Int, String, Bool>.Ok(1)\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"three_literal.kriv","line":2,"column":11,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result<Int, String, Bool>","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "alias_bare.kriv",
        "type R = Result\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"alias_bare.kriv","line":1,"column":10,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result","needed":"Result<T, E>"}]"#,
    );

    let payload = "fn main() {\n  let x = Result.Ok(1 + \"a\")\n  let y = Result.Err(missing)\n}\n";
    let txt = check_err(&work, "payload.kriv", payload);
    assert_eq!(err_total(&txt), 4, "four errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E112"), 2, "two E112 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E318"), 1, "payload still type-checks: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E101"), 1, "payload still type-checks: {}", txt);
    assert!(txt.contains(r#""line":2,"column":11,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result""#), "first E112: {}", txt);
    assert!(txt.contains(r#""line":3,"column":11,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result""#), "second E112: {}", txt);
    assert!(txt.contains(r#""message":"+ needs two Ints or two Strings; wrap the Int operand with str.from_int""#), "E318 fix: {}", txt);
    assert!(txt.contains(r#""message":"missing is not declared""#), "E101: {}", txt);
}

#[test]
fn result_instance_cap_e360() {
    let work = work_dir("g5-result-cap");
    let mut head = String::from("type Wrap<T> = Result<T, String>\n");
    for i in 1..=66 {
        head.push_str(&format!("type S{} = {{ x: Int }}\n", i));
    }
    let mut funcs = String::new();
    for i in 1..=64 {
        funcs.push_str(&format!("fn f{}(r: Wrap<S{}>) -> Int {{\n  return 0\n}}\n", i, i));
    }

    // Exactly 64 distinct Result instances: accepted.
    let sixty_four = format!("{}{}", head, funcs);
    check_ok(&work, "cap64.kriv", &sixty_four);

    // 65th instance through the generic alias use: one report at Wrap<S65>.
    let mut over_alias = sixty_four.clone();
    over_alias.push_str("fn f65(r: Wrap<S65>) -> Int {\n  return 0\n}\nfn f66(r: Wrap<S66>) -> Int {\n  return 0\n}\n");
    let line_f65 = head.lines().count() + funcs.lines().count() + 1;
    let txt = check_err_exact(&work, "cap_alias.kriv", &over_alias, "KRV-E360");
    assert_eq!(err_total(&txt), 1, "only one cap report: {}", txt);
    let expected = format!(
        r#"[{{"code":"KRV-E360","file":"cap_alias.kriv","line":{},"column":11,"state":"no-fix","message":"generic instantiation limit exceeded for Result","found":"Wrap<S65>","needed":"at most 64 distinct instantiations"}}]"#,
        line_f65
    );
    assert_eq!(txt.trim(), expected, "alias over-cap report");

    // 65th instance at a written type form: one report at that form.
    let mut over_form = sixty_four.clone();
    over_form.push_str("fn h(r: Result<S65, String>) -> Int {\n  return 0\n}\nfn h2(r: Result<S66, String>) -> Int {\n  return 0\n}\n");
    let line_h = head.lines().count() + funcs.lines().count() + 1;
    let txt = check_err_exact(&work, "cap_form.kriv", &over_form, "KRV-E360");
    assert_eq!(err_total(&txt), 1, "only one cap report at a written form: {}", txt);
    let expected = format!(
        r#"[{{"code":"KRV-E360","file":"cap_form.kriv","line":{},"column":9,"state":"no-fix","message":"generic instantiation limit exceeded for Result","found":"Result<S65, String>","needed":"at most 64 distinct instantiations"}}]"#,
        line_h
    );
    assert_eq!(txt.trim(), expected, "written-form over-cap report");

    // 65th instance at a literal type-name base: one report at that base.
    let mut over_lit = sixty_four.clone();
    over_lit.push_str("fn h(x: Int) -> Int {\n  let y = Result<S65, String>.Ok(S65 { x: x })\n  return 0\n}\n");
    let line_let = head.lines().count() + funcs.lines().count() + 2;
    let txt = check_err_exact(&work, "cap_literal.kriv", &over_lit, "KRV-E360");
    assert_eq!(err_total(&txt), 1, "only one cap report at a literal base: {}", txt);
    let expected = format!(
        r#"[{{"code":"KRV-E360","file":"cap_literal.kriv","line":{},"column":11,"state":"no-fix","message":"generic instantiation limit exceeded for Result","found":"Result<S65, String>","needed":"at most 64 distinct instantiations"}}]"#,
        line_let
    );
    assert_eq!(txt.trim(), expected, "literal-base over-cap report");

    // 65th instance through generic type substitution: report at Holder<S65>.
    let mut over_generic = sixty_four.clone();
    over_generic.push_str("type Holder<T> = { r: Result<T, String> }\nfn h(r: Holder<S65>) -> Int {\n  return 0\n}\nfn h2(r: Holder<S66>) -> Int {\n  return 0\n}\n");
    let line_holder = head.lines().count() + funcs.lines().count() + 2;
    let txt = check_err_exact(&work, "cap_generic.kriv", &over_generic, "KRV-E360");
    assert_eq!(err_total(&txt), 1, "only one cap report at a generic type use: {}", txt);
    let expected = format!(
        r#"[{{"code":"KRV-E360","file":"cap_generic.kriv","line":{},"column":9,"state":"no-fix","message":"generic instantiation limit exceeded for Result","found":"Holder<S65>","needed":"at most 64 distinct instantiations"}}]"#,
        line_holder
    );
    assert_eq!(txt.trim(), expected, "generic-type over-cap report");

    // 65th instance through generic function return substitution: report once at the call.
    let mut over_generic_fn = sixty_four.clone();
    over_generic_fn.push_str("fn make<T>(x: T) -> Result<T, String> {\n  return Result<T, String>.Ok(x)\n}\nfn h(x: Int) -> Int {\n  let r = make(S65 { x: x })\n  let r2 = make(S66 { x: x })\n  return 0\n}\n");
    let line_call = head.lines().count() + funcs.lines().count() + 5;
    let txt = check_err_exact(&work, "cap_generic_fn.kriv", &over_generic_fn, "KRV-E360");
    assert_eq!(err_total(&txt), 1, "only one cap report at a generic function call: {}", txt);
    let expected = format!(
        r#"[{{"code":"KRV-E360","file":"cap_generic_fn.kriv","line":{},"column":11,"state":"no-fix","message":"generic instantiation limit exceeded for Result","found":"make(S65 {{ x: x }})","needed":"at most 64 distinct instantiations"}}]"#,
        line_call
    );
    assert_eq!(txt.trim(), expected, "generic-function over-cap report");
}

// ---------------------------------------------------------------------------
// Propagation typing and errors (9 tests)
// ---------------------------------------------------------------------------

#[test]
fn try_yields_ok_payload_type_in_positions() {
    let work = work_dir("g5-try-positions");
    let src = r#"type IntResult = Result<Int, String>

fn ok_int() -> Result<Int, String> {
  return Result<Int, String>.Ok(2)
}

fn ok_bool(b: Bool) -> Result<Bool, String> {
  return Result<Bool, String>.Ok(b)
}

fn alias_val() -> IntResult {
  return IntResult.Ok(3)
}

fn take(n: Int) -> Int {
  return n + 1
}

fn str_len(s: String) -> Int {
  return s.len
}

fn f() -> Result<Int, String> {
  let a = try ok_int()
  let b = take(try ok_int())
  let c = 0
  if try ok_bool(true) {
    c = 1
  }
  let d = match try ok_int() {
    2 => 10,
    _ => 0,
  }
  let e = try alias_val()
  let g = (try ok_int()) + (try ok_int())
  let s = str_len(try Result<String, String>.Ok("abc"))
  let nested = take(take(try ok_int()))
  return Result<Int, String>.Ok(a + b + c + d + e + g + s + nested)
}

test "try yields T in every position" {
  expect f() == Result<Int, String>.Ok(2 + 3 + 1 + 10 + 3 + 4 + 3 + 4)
}
"#;
    let txt = test_ok(&work, "positions.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_non_result_operands_e363() {
    let work = work_dir("g5-try-e363");
    let src = r#"type My = Ok(Int) | Err(String)
fn f1() -> Result<Int, String> {
  let a = try 1
  return Result<Int, String>.Ok(1)
}
fn f2() -> Result<Int, String> {
  let a = try "x"
  return Result<Int, String>.Ok(1)
}
fn f3() -> Result<Int, String> {
  let a = try null
  return Result<Int, String>.Ok(1)
}
fn f4() -> Result<Int, String> {
  let a = try Json.Null
  return Result<Int, String>.Ok(1)
}
fn f5(m: My) -> Result<Int, String> {
  let a = try m
  return Result<Int, String>.Ok(1)
}
fn f6(r: Result<Int, String> | Null) -> Result<Int, String> {
  let a = try r
  return Result<Int, String>.Ok(1)
}
fn f7<T>(x: T) -> Result<Int, String> {
  let a = try x
  return Result<Int, String>.Ok(1)
}
"#;
    let txt = check_err(&work, "e363_operands.kriv", src);
    assert_eq!(err_total(&txt), 7, "seven E363 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E363"), 7, "seven E363 errors: {}", txt);
    assert!(!txt.contains("\"fix\""), "E363 has no fix: {}", txt);
    let expected = r#"[{"code":"KRV-E363","file":"e363_operands.kriv","line":3,"column":15,"state":"no-fix","message":"try needs a Result, found Int","found":"Int","needed":"Result<T, E>"},{"code":"KRV-E363","file":"e363_operands.kriv","line":7,"column":15,"state":"no-fix","message":"try needs a Result, found String","found":"String","needed":"Result<T, E>"},{"code":"KRV-E363","file":"e363_operands.kriv","line":11,"column":15,"state":"no-fix","message":"try needs a Result, found Null","found":"Null","needed":"Result<T, E>"},{"code":"KRV-E363","file":"e363_operands.kriv","line":15,"column":15,"state":"no-fix","message":"try needs a Result, found Json","found":"Json","needed":"Result<T, E>"},{"code":"KRV-E363","file":"e363_operands.kriv","line":19,"column":15,"state":"no-fix","message":"try needs a Result, found My","found":"My","needed":"Result<T, E>"},{"code":"KRV-E363","file":"e363_operands.kriv","line":23,"column":15,"state":"no-fix","message":"try needs a Result, found Result<Int, String> | Null","found":"Result<Int, String> | Null","needed":"Result<T, E>"},{"code":"KRV-E363","file":"e363_operands.kriv","line":27,"column":15,"state":"no-fix","message":"try needs a Result, found T","found":"T","needed":"Result<T, E>"}]"#;
    assert_eq!(txt.trim(), expected, "exact E363 set");

    let alias_ok = r#"type IntResult = Result<Int, String>

fn g() -> IntResult {
  return IntResult.Ok(1)
}

fn f() -> IntResult {
  let x = try g()
  return IntResult.Ok(x + 1)
}

test "alias operand is accepted" {
  expect f() == IntResult.Ok(2)
  expect g() == IntResult.Ok(1)
}
"#;
    check_ok(&work, "alias_operand.kriv", alias_ok);
    test_ok(&work, "alias_operand.kriv", alias_ok);

    let missing = "fn f() -> Result<Int, String> {\n  let x = try missing\n  return Result<Int, String>.Ok(1)\n}\n";
    check_err_json(
        &work,
        "missing_operand.kriv",
        missing,
        "KRV-E101",
        r#"[{"code":"KRV-E101","file":"missing_operand.kriv","line":2,"column":15,"state":"no-fix","message":"missing is not declared","found":"missing","needed":"declared name"}]"#,
    );
}

#[test]
fn try_error_type_mismatch_e365() {
    let work = work_dir("g5-try-e365");
    let mismatch = r#"fn g() -> Result<Int, Int> {
  return Result<Int, Int>.Ok(1)
}

fn f() -> Result<Int, String> {
  let x = try g()
  return Result<Int, String>.Ok(x)
}
"#;
    check_err_json(
        &work,
        "mismatch.kriv",
        mismatch,
        "KRV-E365",
        r#"[{"code":"KRV-E365","file":"mismatch.kriv","line":6,"column":11,"state":"no-fix","message":"try error type Int does not fit function error type String","found":"Int","needed":"String"}]"#,
    );

    let alias_err = r#"type PE = Missing { key: String } | Invalid { key: String }
fn src() -> Result<Int, PE> {
  return Result<Int, PE>.Ok(1)
}
fn wants_string() -> Result<Int, String> {
  let x = try src()
  return Result<Int, String>.Ok(x)
}
"#;
    check_err_json(
        &work,
        "mismatch_union.kriv",
        alias_err,
        "KRV-E365",
        r#"[{"code":"KRV-E365","file":"mismatch_union.kriv","line":6,"column":11,"state":"no-fix","message":"try error type PE does not fit function error type String","found":"PE","needed":"String"}]"#,
    );

    let two = r#"fn g1() -> Result<Int, Int> {
  return Result<Int, Int>.Ok(1)
}
fn g2() -> Result<Int, Bool> {
  return Result<Int, Bool>.Ok(1)
}
fn f() -> Result<Int, String> {
  let a = try g1()
  let b = try g2()
  return Result<Int, String>.Ok(a + b)
}
"#;
    let txt = check_err(&work, "two_mismatches.kriv", two);
    assert_eq!(err_total(&txt), 2, "two independent E365 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E365"), 2, "two E365 errors: {}", txt);
    assert!(txt.contains(r#""line":8,"column":11,"state":"no-fix","message":"try error type Int does not fit function error type String""#), "Int mismatch: {}", txt);
    assert!(txt.contains(r#""line":9,"column":11,"state":"no-fix","message":"try error type Bool does not fit function error type String""#), "Bool mismatch: {}", txt);
    assert!(!txt.contains("\"fix\""), "E365 has no fix: {}", txt);
}

#[test]
fn try_no_enclosing_result_boundary_e364() {
    let work = work_dir("g5-try-e364");
    let nonresult = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn plain() -> Int {
  let x = try g()
  return 1
}
"#;
    check_err_json(
        &work,
        "nonresult.kriv",
        nonresult,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"nonresult.kriv","line":5,"column":11,"state":"no-fix","message":"try needs a function returning Result, found Int","found":"Int","needed":"a function returning Result"}]"#,
    );

    let noresult = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn none() {
  let x = try g()
}
"#;
    check_err_json(
        &work,
        "noresult.kriv",
        noresult,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"noresult.kriv","line":5,"column":11,"state":"no-fix","message":"try needs a function returning Result, found no result","found":"no result","needed":"a function returning Result"}]"#,
    );

    let main = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn main() {
  let x = try g()
}
"#;
    check_err_json(
        &work,
        "main.kriv",
        main,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"main.kriv","line":5,"column":11,"state":"no-fix","message":"try needs a function returning Result, found no result","found":"no result","needed":"a function returning Result"}]"#,
    );

    let test = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
test "t" {
  let x = try g()
}
"#;
    check_err_json(
        &work,
        "test_block.kriv",
        test,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"test_block.kriv","line":5,"column":11,"state":"no-fix","message":"try needs a function returning Result, found no result","found":"no result","needed":"a function returning Result"}]"#,
    );

    let lambda_none = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn outer() -> Result<Int, String> {
  let h = fn() {
    let x = try g()
  }
  return Result<Int, String>.Ok(1)
}
"#;
    check_err_json(
        &work,
        "lambda_noresult.kriv",
        lambda_none,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"lambda_noresult.kriv","line":6,"column":13,"state":"no-fix","message":"try needs a function returning Result, found no result","found":"no result","needed":"a function returning Result"}]"#,
    );

    let lambda_int = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn outer() -> Result<Int, String> {
  let h = fn() -> Int {
    let x = try g()
    return 1
  }
  let _ = h
  return Result<Int, String>.Ok(1)
}
"#;
    check_err_json(
        &work,
        "lambda_int.kriv",
        lambda_int,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"lambda_int.kriv","line":6,"column":13,"state":"no-fix","message":"try needs a function returning Result, found Int","found":"Int","needed":"a function returning Result"}]"#,
    );
}

#[test]
fn try_lambda_own_boundary() {
    let work = work_dir("g5-try-lambda");
    let own_ok = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn outer() -> Result<Int, Int> {
  let h = fn() -> Result<Int, String> {
    let x = try g()
    return Result<Int, String>.Ok(x)
  }
  let _ = h
  return Result<Int, Int>.Ok(1)
}
"#;
    check_ok(&work, "lambda_ok.kriv", own_ok);

    let mismatch = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn outer() -> Result<Int, String> {
  let h = fn() -> Result<Int, Bool> {
    let x = try g()
    return Result<Int, Bool>.Ok(1)
  }
  let _ = h
  return Result<Int, String>.Ok(1)
}
"#;
    check_err_json(
        &work,
        "lambda_mismatch.kriv",
        mismatch,
        "KRV-E365",
        r#"[{"code":"KRV-E365","file":"lambda_mismatch.kriv","line":6,"column":13,"state":"no-fix","message":"try error type String does not fit function error type Bool","found":"String","needed":"Bool"}]"#,
    );

    let runtime = r#"fn side(x: Int) -> Result<Int, String> {
  if x < 0 {
    return Result<Int, String>.Err("bad x")
  }
  return Result<Int, String>.Ok(x)
}

fn outer_lambda(log: [Int]) -> Result<String, String> {
  let h = fn(x: Int) -> Result<Int, String> {
    log.push(x)
    let v = try side(x)
    log.push(100 + x)
    return Result<Int, String>.Ok(v * 2)
  }
  let a = try h(3)
  let b = 0
  match h(-1) {
    Result.Ok(v) => {
      b = v
    },
    Result.Err(e) => {
      log.push(200)
      b = e.len
    },
  }
  log.push(300)
  return Result<String, String>.Ok(str.from_int(a) + ":" + str.from_int(b))
}

fn outer_propagate(log: [Int]) -> Result<Int, String> {
  let h = fn(x: Int) -> Result<Int, String> {
    log.push(x)
    let v = try side(x)
    return Result<Int, String>.Ok(v)
  }
  let a = try h(1)
  let b = try h(-2)
  log.push(999)
  let c = try h(3)
  return Result<Int, String>.Ok(a + b + c)
}

test "lambda error returns from the lambda only" {
  let log_in: [Int] = []
  expect outer_lambda(log_in) == Result<String, String>.Ok("6:5")
  expect log_in == [3, 103, -1, 200, 300]
  let log: [Int] = []
  expect outer_propagate(log) == Result<Int, String>.Err("bad x")
  expect log == [1, -2]
}
"#;
    let txt = test_ok(&work, "lambda_runtime.kriv", runtime);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_error_type_fit_rules() {
    let work = work_dir("g5-try-fit");
    let ok = r#"type Msg = String
type PE = Missing { key: String } | Invalid { key: String, detail: String }
type PEAlias = PE

fn src_msg() -> Result<Int, Msg> {
  return Result<Int, Msg>.Ok(1)
}

fn src_pe() -> Result<Int, PE> {
  return Result<Int, PE>.Ok(2)
}

fn src_pe_alias() -> Result<Int, PEAlias> {
  return Result<Int, PEAlias>.Ok(3)
}

fn wid_str() -> Result<Int, String | Null> {
  let x = try src_msg()
  return Result<Int, String | Null>.Ok(x)
}

fn wid_pe() -> Result<Int, PE | Null> {
  let x = try src_pe()
  return Result<Int, PE | Null>.Ok(x)
}

fn wid_pe_alias() -> Result<Int, PEAlias | Null> {
  let x = try src_pe_alias()
  return Result<Int, PEAlias | Null>.Ok(x)
}

fn narrow_msg() -> Result<Int, Msg> {
  let x = try src_msg()
  return Result<Int, Msg>.Ok(x + 10)
}

test "normal fits rules apply to error types" {
  expect wid_str() == Result<Int, String | Null>.Ok(1)
  expect wid_pe() == Result<Int, PE | Null>.Ok(2)
  expect wid_pe_alias() == Result<Int, PEAlias | Null>.Ok(3)
  expect narrow_msg() == Result<Int, Msg>.Ok(11)
}
"#;
    check_ok(&work, "fit_ok.kriv", ok);
    test_ok(&work, "fit_ok.kriv", ok);

    let fail = r#"fn src_nullable() -> Result<Int, String | Null> {
  return Result<Int, String | Null>.Ok(1)
}
fn wants_string() -> Result<Int, String> {
  let x = try src_nullable()
  return Result<Int, String>.Ok(x)
}
type PE = Missing { key: String } | Invalid { key: String }
fn src_pe() -> Result<Int, PE> {
  return Result<Int, PE>.Ok(2)
}
fn wants_str() -> Result<Int, String> {
  let x = try src_pe()
  return Result<Int, String>.Ok(x)
}
type Msg = String
fn wants_msg() -> Result<Int, Msg> {
  let x = try src_pe()
  return Result<Int, Msg>.Ok(x)
}
"#;
    let txt = check_err(&work, "fit_fail.kriv", fail);
    assert_eq!(err_total(&txt), 3, "three E365 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E365"), 3, "three E365 errors: {}", txt);
    let expected = r#"[{"code":"KRV-E365","file":"fit_fail.kriv","line":5,"column":11,"state":"no-fix","message":"try error type String | Null does not fit function error type String","found":"String | Null","needed":"String"},{"code":"KRV-E365","file":"fit_fail.kriv","line":13,"column":11,"state":"no-fix","message":"try error type PE does not fit function error type String","found":"PE","needed":"String"},{"code":"KRV-E365","file":"fit_fail.kriv","line":18,"column":11,"state":"no-fix","message":"try error type PE does not fit function error type String","found":"PE","needed":"String"}]"#;
    assert_eq!(txt.trim(), expected, "exact fit failures");
}

#[test]
fn try_not_return_path_e303_and_explicit_return() {
    let work = work_dir("g5-try-e303");
    let e303 = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn f() -> Result<Int, String> {
  try g()
}
"#;
    check_err_json(
        &work,
        "e303.kriv",
        e303,
        "KRV-E303",
        r#"[{"code":"KRV-E303","file":"e303.kriv","line":6,"column":1,"state":"no-fix","message":"function can finish without returning Result<Int, String>","found":"end of function","needed":"return Result<Int, String>"}]"#,
    );

    let explicit = r#"fn g(ok: Bool) -> Result<Int, String> {
  if ok {
    return Result<Int, String>.Ok(2)
  }
  return Result<Int, String>.Err("no")
}

fn f(ok: Bool) -> Result<Int, String> {
  let x = try g(ok)
  return Result<Int, String>.Ok(x + 1)
}

fn branchy(ok: Bool) -> Result<Int, String> {
  if ok {
    let x = try g(ok)
    return Result<Int, String>.Ok(x)
  }
  return Result<Int, String>.Ok(0)
}

test "explicit return after try satisfies E303" {
  expect f(true) == Result<Int, String>.Ok(3)
  expect f(false) == Result<Int, String>.Err("no")
  expect branchy(true) == Result<Int, String>.Ok(2)
  expect branchy(false) == Result<Int, String>.Ok(0)
}
"#;
    check_ok(&work, "explicit.kriv", explicit);
    let txt = test_ok(&work, "explicit.kriv", explicit);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_checking_order_no_cascade() {
    let work = work_dir("g5-try-order");
    let order_363 = "fn f() -> Int {\n  let x = try 1\n  return x\n}\n";
    check_err_json(
        &work,
        "order_363.kriv",
        order_363,
        "KRV-E363",
        r#"[{"code":"KRV-E363","file":"order_363.kriv","line":2,"column":15,"state":"no-fix","message":"try needs a Result, found Int","found":"Int","needed":"Result<T, E>"}]"#,
    );

    let order_364 = r#"fn g() -> Result<Int, Int> {
  return Result<Int, Int>.Ok(1)
}
fn f() -> String {
  let x = try g()
  return "x"
}
"#;
    check_err_json(
        &work,
        "order_364.kriv",
        order_364,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"order_364.kriv","line":5,"column":11,"state":"no-fix","message":"try needs a function returning Result, found String","found":"String","needed":"a function returning Result"}]"#,
    );

    let order_365 = r#"fn g() -> Result<Int, Int> {
  return Result<Int, Int>.Ok(1)
}
fn f() -> Result<Int, String> {
  let x = try g()
  return Result<Int, String>.Ok(x)
}
"#;
    check_err_json(
        &work,
        "order_365.kriv",
        order_365,
        "KRV-E365",
        r#"[{"code":"KRV-E365","file":"order_365.kriv","line":5,"column":11,"state":"no-fix","message":"try error type Int does not fit function error type String","found":"Int","needed":"String"}]"#,
    );

    let combined = r#"fn g() -> Result<Int, Int> {
  return Result<Int, Int>.Ok(1)
}
fn a() -> Result<Int, String> {
  let x = try 1
  return Result<Int, String>.Ok(1)
}
fn b() -> String {
  let x = try g()
  return "b"
}
fn c() -> Result<Int, String> {
  let x = try g()
  return Result<Int, String>.Ok(1)
}
"#;
    let txt = check_err(&work, "order_combined.kriv", combined);
    assert_eq!(err_total(&txt), 3, "three independent errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E363"), 1, "one E363: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E364"), 1, "one E364: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E365"), 1, "one E365: {}", txt);
}

#[test]
fn try_generic_boundaries_and_bare_param_e363() {
    let work = work_dir("g5-try-generic");
    let ok = r#"fn id<T, E>(r: Result<T, E>) -> Result<T, E> {
  let x = try r
  return Result<T, E>.Ok(x)
}

fn map_try<T, U, E>(r: Result<T, E>, f: fn(T) -> U) -> Result<U, E> {
  let v = try r
  return Result<U, E>.Ok(f(v))
}

fn widen<T, E>(r: Result<T, E>) -> Result<T, E | Null> {
  let x = try r
  return Result<T, E | Null>.Ok(x)
}

fn inc(n: Int) -> Int {
  return n + 1
}

test "generic try boundaries" {
  expect id(Result<Int, String>.Ok(3)) == Result<Int, String>.Ok(3)
  expect id(Result<Int, String>.Err("e")) == Result<Int, String>.Err("e")
  expect map_try(Result<Int, String>.Ok(2), inc) == Result<Int, String>.Ok(3)
  expect map_try(Result<Int, String>.Err("e"), inc) == Result<Int, String>.Err("e")
  expect widen(Result<Int, String>.Ok(4)) == Result<Int, String | Null>.Ok(4)
  expect widen(Result<Int, String>.Err("e")) == Result<Int, String | Null>.Err("e")
}
"#;
    check_ok(&work, "generic_ok.kriv", ok);
    test_ok(&work, "generic_ok.kriv", ok);

    let bad = r#"fn bad<T, E>(r: Result<T, String>) -> Result<T, E> {
  let x = try r
  return Result<T, E>.Ok(x)
}
"#;
    check_err_json(
        &work,
        "generic_bad.kriv",
        bad,
        "KRV-E365",
        r#"[{"code":"KRV-E365","file":"generic_bad.kriv","line":2,"column":11,"state":"no-fix","message":"try error type String does not fit function error type E","found":"String","needed":"E"}]"#,
    );

    let bare = r#"fn bare<T>(x: T) -> Result<Int, String> {
  let a = try x
  return Result<Int, String>.Ok(1)
}
"#;
    check_err_json(
        &work,
        "bare_param.kriv",
        bare,
        "KRV-E363",
        r#"[{"code":"KRV-E363","file":"bare_param.kriv","line":2,"column":15,"state":"no-fix","message":"try needs a Result, found T","found":"T","needed":"Result<T, E>"}]"#,
    );
}

// ---------------------------------------------------------------------------
// Runtime, early exit, control flow, and needs (9 tests)
// ---------------------------------------------------------------------------

#[test]
fn try_evaluates_operand_once_on_both_paths() {
    let work = work_dir("g5-try-once");
    let src = r#"fn ok_once(log: [Int]) -> Result<Int, String> {
  log.push(1)
  return Result<Int, String>.Ok(7)
}

fn err_once(log: [Int]) -> Result<Int, String> {
  log.push(2)
  return Result<Int, String>.Err("boom")
}

fn run_ok(log: [Int]) -> Result<Int, String> {
  let a = try ok_once(log)
  let b = try ok_once(log)
  return Result<Int, String>.Ok(a + b)
}

fn run_err(log: [Int]) -> Result<Int, String> {
  let x = try ok_once(log)
  let y = try err_once(log)
  let z = try ok_once(log)
  return Result<Int, String>.Ok(x + y + z)
}

test "operand evaluates once on both paths" {
  let log: [Int] = []
  expect run_ok(log) == Result<Int, String>.Ok(14)
  expect log == [1, 1]
  let log2: [Int] = []
  expect run_err(log2) == Result<Int, String>.Err("boom")
  expect log2 == [1, 2]
}
"#;
    let txt = test_ok(&work, "once.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_err_returns_early_preserves_payload_and_skips_later() {
    let work = work_dir("g5-try-early");
    let src = r#"fn load(log: [Int], fail_at: Int) -> Result<Int, String> {
  log.push(1)
  if fail_at == 1 {
    return Result<Int, String>.Err("bad one")
  }
  log.push(2)
  if fail_at == 2 {
    return Result<Int, String>.Err("bad two")
  }
  log.push(3)
  return Result<Int, String>.Ok(30)
}

fn run(log: [Int], fail_at: Int) -> Result<String, String> {
  let a = try load(log, fail_at)
  log.push(4)
  let b = try load(log, 0)
  log.push(5)
  return Result<String, String>.Ok(str.from_int(a + b))
}

test "early return preserves payload and skips later statements" {
  let log1: [Int] = []
  expect run(log1, 1) == Result<String, String>.Err("bad one")
  expect log1 == [1]
  let log2: [Int] = []
  expect run(log2, 2) == Result<String, String>.Err("bad two")
  expect log2 == [1, 2]
  let log3: [Int] = []
  expect run(log3, 0) == Result<String, String>.Ok("60")
  expect log3 == [1, 2, 3, 4, 1, 2, 3, 5]
}
"#;
    let txt = test_ok(&work, "early.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_err_skips_remaining_operands_arguments_and_nested_calls() {
    let work = work_dir("g5-try-skip");
    let src = r#"fn touch(log: [Int], v: Int) -> Int {
  log.push(v)
  return v
}

fn err_at(log: [Int], v: Int) -> Result<Int, String> {
  log.push(v)
  return Result<Int, String>.Err("stop " + str.from_int(v))
}

fn ok_at(log: [Int], v: Int) -> Result<Int, String> {
  log.push(v)
  return Result<Int, String>.Ok(v)
}

fn sum4(a: Int, b: Int, c: Int, d: Int) -> Int {
  return a + b + c + d
}

fn helper(a: Int, b: Int) -> Int {
  return a + b
}

fn run_binary(log: [Int]) -> Result<Int, String> {
  let x = touch(log, 1) + (try err_at(log, 2)) + touch(log, 3)
  return Result<Int, String>.Ok(x)
}

fn run_binary_ok(log: [Int]) -> Result<Int, String> {
  let x = touch(log, 1) + (try ok_at(log, 2)) + touch(log, 3)
  return Result<Int, String>.Ok(x)
}

fn run_args(log: [Int]) -> Result<Int, String> {
  let x = sum4(touch(log, 1), try err_at(log, 2), touch(log, 3), try ok_at(log, 4))
  return Result<Int, String>.Ok(x)
}

fn run_nested(log: [Int]) -> Result<Int, String> {
  let x = touch(log, 1) + helper(try err_at(log, 2), touch(log, 3))
  return Result<Int, String>.Ok(x)
}

test "Err skips right operands, arguments, and nested calls" {
  let log1: [Int] = []
  expect run_binary(log1) == Result<Int, String>.Err("stop 2")
  expect log1 == [1, 2]
  let log2: [Int] = []
  expect run_binary_ok(log2) == Result<Int, String>.Ok(6)
  expect log2 == [1, 2, 3]
  let log3: [Int] = []
  expect run_args(log3) == Result<Int, String>.Err("stop 2")
  expect log3 == [1, 2]
  let log4: [Int] = []
  expect run_nested(log4) == Result<Int, String>.Err("stop 2")
  expect log4 == [1, 2]
}
"#;
    let txt = test_ok(&work, "skip.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_err_exits_loops_if_match_and_leaves_break_continue() {
    let work = work_dir("g5-try-loops");
    let src = r#"fn check(x: Int) -> Result<Int, String> {
  if x < 0 {
    return Result<Int, String>.Err("neg " + str.from_int(x))
  }
  return Result<Int, String>.Ok(x)
}

fn for_sum(xs: [Int], log: [Int]) -> Result<Int, String> {
  let total = 0
  for x in xs {
    log.push(x)
    let v = try check(x)
    log.push(v + 10)
    total = total + v
  }
  return Result<Int, String>.Ok(total)
}

fn while_sum(limit: Int, log: [Int]) -> Result<Int, String> {
  let i = 0
  let total = 0
  while i < limit {
    log.push(i)
    let v = try check(i - 2)
    total = total + v
    i = i + 1
  }
  return Result<Int, String>.Ok(total)
}

fn if_match(x: Int, log: [Int]) -> Result<Int, String> {
  if x > 0 {
    log.push(1)
    let v = try check(-x)
    log.push(2)
    return Result<Int, String>.Ok(v)
  } else {
    log.push(3)
  }
  let y = match x {
    0 => 10,
    _ => 20,
  }
  log.push(4)
  return Result<Int, String>.Ok(y + 1)
}

fn match_arm(x: Int, log: [Int]) -> Result<Int, String> {
  let total = 0
  match x {
    0 => {
      log.push(1)
      let v = try check(-1)
      total = v
    },
    _ => {
      log.push(2)
      total = 50
    },
  }
  log.push(3)
  return Result<Int, String>.Ok(total + 1)
}

test "try exits loops, if branches, and match arms" {
  let log1: [Int] = []
  expect for_sum([1, -2, 3], log1) == Result<Int, String>.Err("neg -2")
  expect log1 == [1, 11, -2]
  let log2: [Int] = []
  expect for_sum([1, 2], log2) == Result<Int, String>.Ok(3)
  expect log2 == [1, 11, 2, 12]
  let log3: [Int] = []
  expect while_sum(5, log3) == Result<Int, String>.Err("neg -2")
  expect log3 == [0]
  let log4: [Int] = []
  expect if_match(1, log4) == Result<Int, String>.Err("neg -1")
  expect log4 == [1]
  let log5: [Int] = []
  expect if_match(0, log5) == Result<Int, String>.Ok(11)
  expect log5 == [3, 4]
  let log6: [Int] = []
  expect match_arm(0, log6) == Result<Int, String>.Err("neg -1")
  expect log6 == [1]
  let log7: [Int] = []
  expect match_arm(1, log7) == Result<Int, String>.Ok(51)
  expect log7 == [2, 3]
  let i = 0
  let total = 0
  while i < 6 {
    i = i + 1
    if i == 2 {
      continue
    }
    if i == 5 {
      break
    }
    total = total + i
  }
  expect total == 8
}
"#;
    let txt = test_ok(&work, "loops.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_lambda_err_returns_from_lambda_outer_continues() {
    let work = work_dir("g5-try-lambda-runtime");
    let src = r#"fn side(x: Int) -> Result<Int, String> {
  if x < 0 {
    return Result<Int, String>.Err("bad x")
  }
  return Result<Int, String>.Ok(x)
}

fn outer_lambda(log: [Int]) -> Result<String, String> {
  let h = fn(x: Int) -> Result<Int, String> {
    log.push(x)
    let v = try side(x)
    log.push(100 + x)
    return Result<Int, String>.Ok(v * 2)
  }
  let a = try h(3)
  let b = 0
  match h(-1) {
    Result.Ok(v) => {
      b = v
    },
    Result.Err(e) => {
      log.push(200)
      b = e.len
    },
  }
  log.push(300)
  return Result<String, String>.Ok(str.from_int(a) + ":" + str.from_int(b))
}

fn outer_propagate(log: [Int]) -> Result<Int, String> {
  let h = fn(x: Int) -> Result<Int, String> {
    log.push(x)
    let v = try side(x)
    return Result<Int, String>.Ok(v)
  }
  let a = try h(1)
  let b = try h(-2)
  log.push(999)
  let c = try h(3)
  return Result<Int, String>.Ok(a + b + c)
}

test "lambda error returns from the lambda and outer continues" {
  let log_in: [Int] = []
  expect outer_lambda(log_in) == Result<String, String>.Ok("6:5")
  expect log_in == [3, 103, -1, 200, 300]
  let log: [Int] = []
  expect outer_propagate(log) == Result<Int, String>.Err("bad x")
  expect log == [1, -2]
}
"#;
    let txt = test_ok(&work, "lambda_runtime.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_nested_try_unwraps_and_exits_once() {
    let work = work_dir("g5-try-nested");
    let src = r#"fn inner_ok(x: Int) -> Result<Result<Int, String>, String> {
  if x == 0 {
    return Result<Result<Int, String>, String>.Err("outer")
  }
  if x < 0 {
    return Result<Result<Int, String>, String>.Ok(Result<Int, String>.Err("deep"))
  }
  return Result<Result<Int, String>, String>.Ok(Result<Int, String>.Ok(x))
}

fn run(x: Int, log: [Int]) -> Result<Int, String> {
  log.push(x)
  let v = try try inner_ok(x)
  log.push(v)
  return Result<Int, String>.Ok(v + 100)
}

test "nested try unwraps and exits the boundary once" {
  let log1: [Int] = []
  expect run(5, log1) == Result<Int, String>.Ok(105)
  expect log1 == [5, 5]
  let log2: [Int] = []
  expect run(0, log2) == Result<Int, String>.Err("outer")
  expect log2 == [0]
  let log3: [Int] = []
  expect run(-1, log3) == Result<Int, String>.Err("deep")
  expect log3 == [-1]
}
"#;
    let txt = test_ok(&work, "nested.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn try_needs_collected_statically_and_try_adds_none() {
    let work = work_dir("g5-try-needs");
    let clean = r#"fn noisy(x: Int) -> Result<Int, String> needs { console } {
  console.print(str.from_int(x))
  if x < 0 {
    return Result<Int, String>.Err("neg")
  }
  return Result<Int, String>.Ok(x)
}

fn caller(x: Int) -> Result<Int, String> needs { console } {
  let a = try noisy(x)
  console.print(str.from_int(a))
  return Result<Int, String>.Ok(a + 1)
}

fn after(x: Int) -> Result<Int, String> needs { console } {
  let r = Result<Int, String>.Ok(x)
  let v = try r
  console.print(str.from_int(v))
  return Result<Int, String>.Ok(v)
}

fn pure(v: Int) -> Result<Int, String> {
  let r = Result<Int, String>.Ok(v)
  let x = try r
  return Result<Int, String>.Ok(x + 1)
}

fn main() needs { console } {
  let _ = caller(1)
  let _ = after(1)
  let _ = pure(1)
}

test "pure try stays pure" {
  expect pure(1) == Result<Int, String>.Ok(2)
  expect pure(-5) == Result<Int, String>.Ok(-4)
}
"#;
    check_ok(&work, "needs_ok.kriv", clean);
    let txt = test_ok(&work, "needs_ok.kriv", clean);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);

    let missing = r#"fn noisy(x: Int) -> Result<Int, String> needs { console } {
  console.print(str.from_int(x))
  return Result<Int, String>.Ok(x)
}
fn caller2(x: Int) -> Result<Int, String> {
  let a = try noisy(x)
  return Result<Int, String>.Ok(a)
}
"#;
    check_err_json(
        &work,
        "needs_missing.kriv",
        missing,
        "KRV-E204",
        r#"[{"code":"KRV-E204","file":"needs_missing.kriv","line":5,"column":43,"state":"fix","message":"caller2 calls noisy, which needs console. caller2 does not list it.","found":"{","needed":"needs { console } {","fix":[{"file":"needs_missing.kriv","line":5,"column":43,"old":"{","new":"needs { console } {"}]}]"#,
    );

    let unused = r#"fn unused(v: Int) -> Result<Int, String> needs { console } {
  let r = Result<Int, String>.Ok(v)
  let x = try r
  return Result<Int, String>.Ok(x)
}
"#;
    check_err_json(
        &work,
        "needs_unused.kriv",
        unused,
        "KRV-E205",
        r#"[{"code":"KRV-E205","file":"needs_unused.kriv","line":1,"column":42,"state":"fix","message":"unused lists console, but nothing in it needs console.","found":"needs { console }","needed":"","fix":[{"file":"needs_unused.kriv","line":1,"column":41,"old":" needs { console }","new":""}]}]"#,
    );
}

#[test]
fn try_does_not_catch_fail_or_runtime_failures() {
    let work = work_dir("g5-try-no-catch");
    let src = r#"fn side(x: Int) -> Result<Int, String> {
  if x < 0 {
    return Result<Int, String>.Err("neg")
  }
  return Result<Int, String>.Ok(x)
}

fn boom(x: Int) -> Result<Int, String> {
  let v = try side(x)
  fail "boom " + str.from_int(v)
  return Result<Int, String>.Ok(v)
}

fn find_fail(v: Int) -> Result<Int, String> {
  if v == 0 {
    fail "missing " + str.from_int(v)
  }
  return Result<Int, String>.Ok(v)
}

fn wrap_find(v: Int) -> Result<Int, String> {
  let x = try find_fail(v)
  return Result<Int, String>.Ok(x)
}

fn ratio(x: Int) -> Result<Int, String> {
  let n = try Result<Int, String>.Ok(10 / x)
  return Result<Int, String>.Ok(n)
}

fn bad_index(xs: [Int], i: Int) -> Result<Int, String> {
  let n = try Result<Int, String>.Ok(xs[i])
  return Result<Int, String>.Ok(n)
}

test "try does not catch fail or runtime failures" {
  expect side(1) == Result<Int, String>.Ok(1)
  expect wrap_find(2) == Result<Int, String>.Ok(2)
  expect_fail boom(1), "boom 1"
  expect_fail wrap_find(0), "missing 0"
  expect_fail ratio(0), "division by zero"
  expect_fail bad_index([1], 5), "index out of range: 5 for length 1"
}
"#;
    check_ok(&work, "no_catch.kriv", src);
    let txt = test_ok(&work, "no_catch.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

#[test]
fn result_values_match_and_map_ok_without_propagation() {
    let work = work_dir("g5-result-map");
    let src = r#"fn inc(n: Int) -> Int {
  return n + 1
}

fn map_ok<T, U, E>(r: Result<T, E>, f: fn(T) -> U) -> Result<U, E> {
  let out: Result<U, E> = match r {
    Result.Ok(v) => Result<U, E>.Ok(f(v)),
    Result.Err(e) => Result<U, E>.Err(e),
  }
  return out
}

fn use_value() -> Result<Int, String> {
  let mapped = map_ok(Result<Int, String>.Err("kept"), inc)
  let kept = match mapped {
    Result.Ok(_) => -1,
    Result.Err(e) => e.len,
  }
  return Result<Int, String>.Ok(kept)
}

test "Result values compose with match and map_ok as values" {
  expect map_ok(Result<Int, String>.Ok(4), inc) == Result<Int, String>.Ok(5)
  expect map_ok(Result<Int, String>.Err("x"), inc) == Result<Int, String>.Err("x")
  let log: [Int] = []
  let inc_log = fn(n: Int) -> Int {
    log.push(n)
    return n + 1
  }
  let mapped_ok = map_ok(Result<Int, String>.Ok(7), inc_log)
  let mapped_err = map_ok(Result<Int, String>.Err("x"), inc_log)
  expect mapped_ok == Result<Int, String>.Ok(8)
  expect mapped_err == Result<Int, String>.Err("x")
  expect log == [7]
  expect use_value() == Result<Int, String>.Ok(4)
  let nested: Result<Result<Int, String>, String> = Result<Result<Int, String>, String>.Ok(Result<Int, String>.Ok(2))
  let value = match nested {
    Result.Ok(Result.Ok(v)) => v,
    Result.Ok(Result.Err(_)) => -1,
    Result.Err(_) => -2,
  }
  expect value == 2
}
"#;
    let txt = test_ok(&work, "map_ok.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);
}

// ---------------------------------------------------------------------------
// Formatter, parser, and idempotence (5 tests)
// ---------------------------------------------------------------------------

#[test]
fn fmt_try_spacing_and_operand_parentheses() {
    let work = work_dir("g5-fmt-try");
    let messy = r#"fn g()->Result<Int,String>{
return Result<Int,String>.Ok(1)
}
fn f()->Result<Int,String>{
let a=try   (1+2)
let b=try (x ?? y)
let c=try (p ? 1 : 2)
let d=try g()
let e=try r
let h=try -x
let i=try not p
let j=try try g()
let k=try (x and y)
let m=try x+y
let n=try f()?.x
let o=try (a or b)
return Result<Int,String>.Ok(a)
}
"#;
    let formatted = fmt_canonical(&work, "try_fmt.kriv", messy);
    let expected = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}

fn f() -> Result<Int, String> {
  let a = try (1 + 2)
  let b = try (x ?? y)
  let c = try (p ? 1 : 2)
  let d = try g()
  let e = try r
  let h = try -x
  let i = try not p
  let j = try try g()
  let k = try (x and y)
  let m = try x + y
  let n = try f()?.x
  let o = try (a or b)
  return Result<Int, String>.Ok(a)
}
"#;
    assert_eq!(formatted, expected, "try formatter output");
}

#[test]
fn fmt_try_postfix_base_parentheses() {
    let work = work_dir("g5-fmt-postfix");
    let messy = r#"fn f(r: Result<Int,String>)->Result<Int,String>{
let a=(try f(Result<Int,String>.Ok(1))).x
let b=(try f(Result<Int,String>.Ok(1)))(1)
let c=(try f(Result<Int,String>.Ok(1)))[0]
let d=(try f(Result<Int,String>.Ok(1)))?.x
let e=(try f(Result<Int,String>.Ok(1)))?.x(1)
let g=(try f(Result<Int,String>.Ok(1)))?.[0]
let i=(try (f(r)??r)).x
let j=(try (a ? f(r) : f(r))).x
return Result<Int,String>.Ok(1)
}
"#;
    let formatted = fmt_canonical(&work, "postfix_fmt.kriv", messy);
    let expected = r#"fn f(r: Result<Int, String>) -> Result<Int, String> {
  let a = (try f(Result<Int, String>.Ok(1))).x
  let b = (try f(Result<Int, String>.Ok(1)))(1)
  let c = (try f(Result<Int, String>.Ok(1)))[0]
  let d = (try f(Result<Int, String>.Ok(1)))?.x
  let e = (try f(Result<Int, String>.Ok(1)))?.x(1)
  let g = (try f(Result<Int, String>.Ok(1)))?.[0]
  let i = (try (f(r) ?? r)).x
  let j = (try (a ? f(r) : f(r))).x
  return Result<Int, String>.Ok(1)
}
"#;
    assert_eq!(formatted, expected, "try postfix-base formatter output");
}

#[test]
fn fmt_result_types_literals_aliases_patterns_and_idempotence() {
    let work = work_dir("g5-fmt-result");
    let messy = r#"type IntResult=Result<Int,String>
type P<T> = {a:T,b:Result<T,String>}
fn f(r:IntResult)->Result<Int,String>{
let a:Result<Int,String> = Result<Int,String>.Ok(1)
let b=IntResult.Err("bad")
let c=Result<Int,String>.Ok(match r{Result.Ok(v)=>v,Result.Err(_)=>0,})
let d=Result<Int,Int>.Ok(2)
let _=d
return Result<Int,String>.Ok(a)
}
"#;
    let formatted = fmt_canonical(&work, "result_fmt.kriv", messy);
    let expected = r#"type IntResult = Result<Int, String>

type P<T> = { a: T, b: Result<T, String> }

fn f(r: IntResult) -> Result<Int, String> {
  let a: Result<Int, String> = Result<Int, String>.Ok(1)
  let b = IntResult.Err("bad")
  let c = Result<Int, String>.Ok(match r {
    Result.Ok(v) => v,
    Result.Err(_) => 0,
  })
  let d = Result<Int, Int>.Ok(2)
  let _ = d
  return Result<Int, String>.Ok(a)
}
"#;
    assert_eq!(formatted, expected, "Result formatter output");

    let pat_typeargs = r#"fn f(r: Result<Int, String>) -> Int {
  return match r {
    Result<Int, String>.Ok(v) => v,
    Result<Int, String>.Err(_) => 0,
  }
}
"#;
    let txt = check_err(&work, "pat_typeargs.kriv", pat_typeargs);
    assert_eq!(err_total(&txt), 2, "two parse errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E007"), 2, "two E007 errors: {}", txt);
    let expected = r#"[{"code":"KRV-E007","file":"pat_typeargs.kriv","line":3,"column":11,"state":"no-fix","message":"expected pattern type name without type arguments, found <","found":"<","needed":"pattern type name without type arguments"},{"code":"KRV-E007","file":"pat_typeargs.kriv","line":4,"column":11,"state":"no-fix","message":"expected pattern type name without type arguments, found <","found":"<","needed":"pattern type name without type arguments"}]"#;
    assert_eq!(txt.trim(), expected, "pattern type arguments are rejected");
}

#[test]
fn parser_precedence_and_v1_interaction() {
    let work = work_dir("g5-parser");
    let ok = r#"type Box = { x: Result<Int, String> }

fn box() -> Result<Box, String> {
  return Result<Box, String>.Ok(Box { x: Result<Int, String>.Ok(9) })
}

fn f() -> Result<Int, String> {
  return Result<Int, String>.Ok(3)
}

fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(4)
}

fn add(a: Int, b: Int) -> Int {
  return a + b
}

fn nested() -> Result<Result<Int, String>, String> {
  return Result<Result<Int, String>, String>.Ok(f())
}

fn h() -> Result<Int, String> {
  let a = try f() + 10
  let b = add(try f(), try g())
  let c = try f() * 2
  let d = 0
  if try Result<Bool, String>.Ok(true) {
    d = 1
  }
  let e = match try f() {
    3 => 5,
    _ => 0,
  }
  let n = try try nested()
  let inner = (try box()).x
  let m = try inner
  return Result<Int, String>.Ok(a + b + c + d + e + n + m)
}

test "try precedence and postfix parents" {
  expect h() == Result<Int, String>.Ok(13 + 7 + 6 + 1 + 5 + 3 + 9)
}
"#;
    check_ok(&work, "prec.kriv", ok);
    let txt = test_ok(&work, "prec.kriv", ok);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "report: {}", txt);

    let postfix = r#"type Box = { x: Int }
fn make() -> Box {
  return Box { x: 1 }
}
fn f() -> Result<Int, String> {
  let a = try make().x
  return Result<Int, String>.Ok(1)
}
"#;
    check_err_json(
        &work,
        "prec_postfix.kriv",
        postfix,
        "KRV-E363",
        r#"[{"code":"KRV-E363","file":"prec_postfix.kriv","line":6,"column":15,"state":"no-fix","message":"try needs a Result, found Int","found":"Int","needed":"Result<T, E>"}]"#,
    );

    let unary = "fn f() -> Result<Int, String> {\n  let a = try -1\n  let b = try not true\n  return Result<Int, String>.Ok(1)\n}\n";
    let txt = check_err(&work, "prec_unary.kriv", unary);
    assert_eq!(err_total(&txt), 2, "two E363 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E363"), 2, "two E363 errors: {}", txt);
    let expected = r#"[{"code":"KRV-E363","file":"prec_unary.kriv","line":2,"column":15,"state":"no-fix","message":"try needs a Result, found Int","found":"Int","needed":"Result<T, E>"},{"code":"KRV-E363","file":"prec_unary.kriv","line":3,"column":15,"state":"no-fix","message":"try needs a Result, found Bool","found":"Bool","needed":"Result<T, E>"}]"#;
    assert_eq!(txt.trim(), expected, "try applies to unary operands as a whole");

    let kw = check_err(&work, "kw_try.kriv", "fn main() {\n  let try = 1\n}\n");
    assert_eq!(code_count(&kw, "KRV-E007"), 3, "try is a keyword in v1: {}", kw);
    assert!(kw.contains(r#""line":2,"column":7,"state":"no-fix","message":"expected variable name, found try""#), "keyword error: {}", kw);
}

#[test]
fn v0_keeps_try_identifier_and_has_no_result() {
    let work = work_dir("g5-v0");
    fs::write(work.join("v0_try.kriv"), "fn main() {\n  let try = 1\n  let _ = try + 2\n}\n").unwrap();
    let out = run_v0(&["check", "--json", "v0_try.kriv"], &work);
    assert!(out.status.success(), "v0 must keep try as an identifier: {}{}", stdout(&out), stderr(&out));
    assert_eq!(stdout(&out).trim(), "[]");

    let fn_try = "fn try(x: Int) -> Int {\n  return x + 1\n}\nfn main() {\n  let _ = try(1)\n}\n";
    fs::write(work.join("v0_fn_try.kriv"), fn_try).unwrap();
    let out = run_v0(&["check", "--json", "v0_fn_try.kriv"], &work);
    assert!(out.status.success(), "v0 must allow a function named try: {}{}", stdout(&out), stderr(&out));

    fs::write(work.join("v0_try_call.kriv"), "fn g() -> Int {\n  return 1\n}\nfn main() {\n  let x = try g()\n}\n").unwrap();
    let out = run_v0(&["check", "--json", "v0_try_call.kriv"], &work);
    assert_eq!(out.status.code(), Some(1), "v0 must not parse try expr: {}", stdout(&out));
    let txt = stdout(&out);
    assert_eq!(code_count(&txt, "KRV-E007"), 1, "v0 parse error: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E101"), 1, "v0 treats try as a name: {}", txt);
    assert!(txt.contains(r#""line":5,"column":15,"state":"no-fix","message":"expected newline, found g""#), "v0 try call: {}", txt);
    assert!(txt.contains(r#""line":5,"column":11,"state":"no-fix","message":"try is not declared""#), "v0 try name: {}", txt);
    assert!(!txt.contains("KRV-E363") && !txt.contains("KRV-E364") && !txt.contains("KRV-E365"), "v0 has no G5 diagnostics: {}", txt);

    check_v0_err_json(
        &work,
        "v0_result.kriv",
        "fn f(x: Result) -> Int {\n  return 1\n}\n",
        "KRV-E110",
        r#"[{"code":"KRV-E110","file":"v0_result.kriv","line":1,"column":9,"state":"no-fix","message":"unknown type Result","found":"Result","needed":"declared type"}]"#,
    );
    check_v0_err_json(
        &work,
        "v0_result_lit.kriv",
        "fn main() {\n  let x = Result.Ok(1)\n}\n",
        "KRV-E101",
        r#"[{"code":"KRV-E101","file":"v0_result_lit.kriv","line":2,"column":11,"state":"no-fix","message":"Result is not declared","found":"Result","needed":"declared name"}]"#,
    );
    fs::write(work.join("v0_generic.kriv"), "fn main() {\n  let x: Result<Int, String> = null\n}\n").unwrap();
    let out = run_v0(&["check", "--json", "v0_generic.kriv"], &work);
    assert_eq!(out.status.code(), Some(1), "v0 has no Result / generic literals");
    let txt = stdout(&out);
    assert!(code_count(&txt, "KRV-E007") >= 1, "v0 parse failure: {}", txt);

    let spec = Command::new(v0())
        .arg("spec")
        .current_dir(&work)
        .output()
        .expect("run v0 spec");
    assert!(spec.status.success(), "v0 spec failed");
    let spec_text = stdout(&spec);
    assert!(!spec_text.contains("Result<T, E>"), "v0 spec must not describe Result");
    assert!(!spec_text.contains("KRV-E363"), "v0 catalog must not list KRV-E363");
    assert!(!spec_text.contains("KRV-E364"), "v0 catalog must not list KRV-E364");
    assert!(!spec_text.contains("KRV-E365"), "v0 catalog must not list KRV-E365");
}

// ---------------------------------------------------------------------------
// Catalog, baseline, example, and validation (6 tests)
// ---------------------------------------------------------------------------

#[test]
fn catalog_new_rows_e363_e364_e365_exact() {
    let work = work_dir("g5-new-rows");
    let spec = run_v1(&["spec"], &work);
    assert!(spec.status.success(), "kriv-v1 spec failed: {}", stderr(&spec));
    let txt = stdout(&spec);
    for line in [
        "- `KRV-E363` no-fix — `try needs a Result, found {found}`",
        "- `KRV-E363` — `try` propagates only a built-in `Result<T, E>` value; aliases expand, and nullable, `Json`, and user unions are not accepted. No fix class, no repair fixture.",
        "- `KRV-E364` no-fix — `try needs a function returning Result, found {found}`",
        "- `KRV-E364` — An early error returns from the nearest enclosing function or lambda, whose declared result must be `Result<U, F>`. No fix class, no repair fixture.",
        "- `KRV-E365` no-fix — `try error type {found} does not fit function error type {needed}`",
        "- `KRV-E365` — The early `Err` value must fit the enclosing result's error type; no implicit conversion is added. No fix class, no repair fixture.",
    ] {
        assert!(txt.contains(line), "v1 spec missing: {}", line);
    }
    let errors = read_repo("spec/v1/errors.md");
    for line in [
        "| KRV-E363 | `try needs a Result, found {found}` | operand type → `Result<T, E>` | no-fix | `try` propagates only a built-in `Result<T, E>` value; aliases expand, and nullable, `Json`, and user unions are not accepted. No fix class, no repair fixture. |",
        "| KRV-E364 | `try needs a function returning Result, found {found}` | `no result` or declared result type → `a function returning Result` | no-fix | An early error returns from the nearest enclosing function or lambda, whose declared result must be `Result<U, F>`. No fix class, no repair fixture. |",
        "| KRV-E365 | `try error type {found} does not fit function error type {needed}` | operand error type → enclosing function error type | no-fix | The early `Err` value must fit the enclosing result's error type; no implicit conversion is added. No fix class, no repair fixture. |",
    ] {
        assert!(errors.contains(line), "v1 errors.md missing: {}", line);
    }
    let nofix = read_repo("spec/v1/no-fix.md");
    for snippet in [
        "| `KRV-E363` |",
        "| `KRV-E364` |",
        "| `KRV-E365` |",
        "`try` propagates only a built-in `Result<T, E>` value",
        "whose declared result must be `Result<U, F>`",
        "The early `Err` value must fit the enclosing result's error type",
    ] {
        assert!(nofix.contains(snippet), "v1 no-fix list missing: {}", snippet);
    }

    let e363 = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn f() -> Result<Int, String> {
  let x = try 1
  return Result<Int, String>.Ok(1)
}
"#;
    check_err_json(
        &work,
        "e363.kriv",
        e363,
        "KRV-E363",
        r#"[{"code":"KRV-E363","file":"e363.kriv","line":5,"column":15,"state":"no-fix","message":"try needs a Result, found Int","found":"Int","needed":"Result<T, E>"}]"#,
    );

    let e364 = r#"fn g() -> Result<Int, String> {
  return Result<Int, String>.Ok(1)
}
fn main() {
  let x = try g()
}
"#;
    check_err_json(
        &work,
        "e364.kriv",
        e364,
        "KRV-E364",
        r#"[{"code":"KRV-E364","file":"e364.kriv","line":5,"column":11,"state":"no-fix","message":"try needs a function returning Result, found no result","found":"no result","needed":"a function returning Result"}]"#,
    );

    let e365 = r#"fn g() -> Result<Int, Int> {
  return Result<Int, Int>.Ok(1)
}
fn f() -> Result<Int, String> {
  let x = try g()
  return Result<Int, String>.Ok(x)
}
"#;
    check_err_json(
        &work,
        "e365.kriv",
        e365,
        "KRV-E365",
        r#"[{"code":"KRV-E365","file":"e365.kriv","line":5,"column":11,"state":"no-fix","message":"try error type Int does not fit function error type String","found":"Int","needed":"String"}]"#,
    );
}

#[test]
fn catalog_updated_rows_e107_e112_e360_e303_e313() {
    let work = work_dir("g5-updated-rows");
    let spec = run_v1(&["spec"], &work);
    assert!(spec.status.success(), "kriv-v1 spec failed: {}", stderr(&spec));
    let txt = stdout(&spec);
    for line in [
        "`Result` is a reserved built-in type name; declaring a type or type parameter named `Result` is rejected. `Ok` and `Err` are not reserved names.",
        "`Result` expects exactly two type arguments; bare `Result`, `Result<Int>`, `Result<Int, String, Bool>`, and bare construction `Result.Ok(...)` report `KRV-E112` with message `Result takes 2 type argument(s)`, found = the whole written type form (or the `Result` type-name base), needed = `Result<T, E>`, place = that written form (or base).",
        "`try` is not a normal return path; a result function still needs explicit return paths, while a `try` statement does not satisfy them.",
        "Built-in `Result` is a tagged union; an exhaustive match needs the `Ok` and `Err` variants, and aliases expand to the same variants.",
        "The 64-instance cap applies to built-in `Result` monomorphizations with declaration name `Result`; aliases expand before counting. For built-in `Result` only, the single report is at the written type form or literal type-name base that first requests the 65th distinct concrete instance (or the enclosing written form at the use site for an alias or generic substitution), with found = that written form and needed = `at most 64 distinct instantiations`; the rejected instance is `Type::Error`, and existing user generic type and function reporting stays unchanged.",
    ] {
        assert!(txt.contains(line), "v1 spec missing updated rule: {}", line);
    }
    let errors = read_repo("spec/v1/errors.md");
    for snippet in [
        "`Result` is a reserved built-in type name; declaring a type or type parameter named `Result` is rejected. `Ok` and `Err` are not reserved names.",
        "`Result` expects exactly two type arguments; bare `Result`, `Result<Int>`, `Result<Int, String, Bool>`, and bare construction `Result.Ok(...)`",
        "`try` is not a normal return path; a result function still needs explicit return paths, while a `try` statement does not satisfy them.",
        "Built-in `Result` is a tagged union; an exhaustive match needs the `Ok` and `Err` variants, and aliases expand to the same variants.",
        "The 64-instance cap applies to built-in `Result` monomorphizations with declaration name `Result`; aliases expand before counting.",
    ] {
        assert!(errors.contains(snippet), "v1 errors.md missing updated rule: {}", snippet);
    }
    let nofix = read_repo("spec/v1/no-fix.md");
    for snippet in [
        "`Result` is a reserved built-in type name",
        "`Result` expects exactly two type arguments",
        "`try` is not a normal return path",
        "Built-in `Result` is a tagged union",
    ] {
        assert!(nofix.contains(snippet), "v1 no-fix list missing updated rule: {}", snippet);
    }

    check_err_json(
        &work,
        "row_e107.kriv",
        "type Result = Int\n",
        "KRV-E107",
        r#"[{"code":"KRV-E107","file":"row_e107.kriv","line":1,"column":6,"state":"no-fix","message":"Result is reserved","found":"Result","needed":"other name"}]"#,
    );
    check_err_json(
        &work,
        "row_e112.kriv",
        "fn main() {\n  let x = Result.Ok(1)\n}\n",
        "KRV-E112",
        r#"[{"code":"KRV-E112","file":"row_e112.kriv","line":2,"column":11,"state":"no-fix","message":"Result takes 2 type argument(s)","found":"Result","needed":"Result<T, E>"}]"#,
    );
    check_err_json(
        &work,
        "row_e303.kriv",
        "fn g() -> Result<Int, String> {\n  return Result<Int, String>.Ok(1)\n}\nfn f() -> Result<Int, String> {\n  try g()\n}\n",
        "KRV-E303",
        r#"[{"code":"KRV-E303","file":"row_e303.kriv","line":6,"column":1,"state":"no-fix","message":"function can finish without returning Result<Int, String>","found":"end of function","needed":"return Result<Int, String>"}]"#,
    );
    check_err_json(
        &work,
        "row_e313.kriv",
        "fn f(r: Result<Int, String>) -> Int {\n  return match r {\n    Result.Ok(v) => v,\n  }\n}\n",
        "KRV-E313",
        r#"[{"code":"KRV-E313","file":"row_e313.kriv","line":2,"column":10,"state":"no-fix","message":"match is not exhaustive; missing Err","found":"missing Err","needed":"arms covering all variants"}]"#,
    );

    // Existing user generic cap reporting stays unchanged.
    let mut ug = String::from("type Box<T> = { v: T }\n");
    for i in 1..=65 {
        ug.push_str(&format!("type S{} = {{ x: Int }}\n", i));
    }
    for i in 1..=65 {
        ug.push_str(&format!("fn f{}(r: Box<S{}>) -> Int {{\n  return 0\n}}\n", i, i));
    }
    check_err_json(
        &work,
        "usergen.kriv",
        &ug,
        "KRV-E360",
        r#"[{"code":"KRV-E360","file":"usergen.kriv","line":1,"column":6,"state":"no-fix","message":"generic instantiation limit exceeded for Box","found":"Box","needed":"at most 64 distinct instantiations"}]"#,
    );
}

#[test]
fn generated_tables_and_v1_verifier_gates() {
    let root = repo_root();
    let verify = Command::new("node")
        .args(["spec/v1/verify.mjs"])
        .current_dir(&root)
        .output()
        .expect("run v1 verify");
    let vtxt = stdout(&verify);
    assert!(
        verify.status.success(),
        "v1 verify failed: {}{}",
        vtxt,
        stderr(&verify)
    );
    for line in [
        "v1 reference budget: estimated tokens <= 2950 — 2948 tokens (chars/3.4), 10023 chars",
        "v1 reference budget: <= 1550 words — 1536 words",
        "v1 keywords: single list, exact set, no duplicates — 27 keywords",
        "v1 error catalog: one definition per code, all rows 5 cells — 105 codes (89 compile, 10 runtime, 6 test)",
        "v1 error catalog: compile classes have fix or no-fix state — 17 fix, 72 no-fix",
        "v1 error catalog: KRV-E363-E365 are present as no-fix rows — E363-E365 present with no-fix state",
        "v1 error catalog: G5 row updates are present — E107, E112, E303, E313, E360 updated",
        "v1 stdlib: v0 title changed, four helpers, and the G4 lines inserted — 78 signatures: v0 with the v1 title, four helpers, and G4 lines",
        "v1 no-fix list: generated doc matches the v1 catalog with reasons — 72 no-fix of 89 compile classes, each with a reason",
        "v1 counts ledger: generated counts.md matches the live v1 sources — 15 ledger rows match the v1 sources",
        "v1 catalog table: generated catalog_v1.rs matches the v1 catalog — 105 rows",
        "v1 stdlib table: generated stdlib_v1.rs matches the v1 stdlib — 78 signatures",
        "v1 bench reference: bench/reference/kriv-v1.md body matches v1 reference + stdlib",
        "v1 docs: relative markdown links and anchors resolve",
    ] {
        assert!(vtxt.contains(line), "v1 verify missing: {}\n{}", line, vtxt);
    }
    let v0 = Command::new("node")
        .args(["spec/verify.mjs"])
        .current_dir(&root)
        .output()
        .expect("run v0 verify");
    assert!(
        v0.status.success(),
        "v0 verify failed: {}{}",
        stdout(&v0),
        stderr(&v0)
    );

    let stdlib = read_repo("spec/v1/stdlib.md");
    assert_eq!(stdlib.lines().filter(|l| l.starts_with("- `")).count(), 78, "stdlib stays 78 lines");
    assert_eq!(stdlib.chars().count(), 11216, "stdlib stays 11,216 chars");
    let counts = read_repo("spec/v1/counts.md");
    for line in [
        "| Error codes | 105 |",
        "| Compile codes | 89 (17 `fix`, 72 `no-fix` with reasons) |",
        "| Runtime codes | 10 |",
        "| Test codes | 6 |",
        "| Stdlib signatures | 78 |",
        "| Reference characters | 10,023 |",
        "| Reference words | 1,536 |",
        "| CI token gate | `ceil(chars / 3.4)` = 2,948 (budget 2,950) |",
        "| Measured `cl100k_base` tokens | 2,932 |",
        "| Measured `o200k_base` tokens | 2,942 |",
    ] {
        assert!(counts.contains(line), "v1 counts ledger missing: {}", line);
    }
    let tokens = read_repo("spec/v1/reference-tokens.json");
    assert!(tokens.contains("\"cl100k_base\": 2932"), "cl100k count: {}", tokens);
    assert!(tokens.contains("\"o200k_base\": 2942"), "o200k count: {}", tokens);
    let reference = read_repo("spec/v1/reference.md");
    assert_eq!(reference.chars().count(), 10023, "reference chars");
    assert_eq!(reference.split_whitespace().count(), 1536, "reference words");

    // v0 catalog and generated table stay frozen: no G5 codes.
    let v0_errors = read_repo("spec/errors.md");
    for code in ["KRV-E363", "KRV-E364", "KRV-E365"] {
        assert!(!v0_errors.contains(code), "v0 errors.md must not contain {}", code);
        assert!(!vtxt.is_empty());
    }
    let v0_catalog = read_repo("compiler/src/catalog.rs");
    for code in ["KRV-E363", "KRV-E364", "KRV-E365"] {
        assert!(!v0_catalog.contains(code), "v0 catalog.rs must not contain {}", code);
    }
    let v0_nofix = read_repo("spec/no-fix.md");
    for code in ["KRV-E363", "KRV-E364", "KRV-E365"] {
        assert!(!v0_nofix.contains(code), "v0 no-fix.md must not contain {}", code);
    }
}

#[test]
fn v1_baseline_source_asserts_g1_to_g5() {
    let baseline = read_repo("compiler/tests/v1.rs");
    for needle in [
        "`Result<T, E> = Ok(T) | Err(E)`",
        "Ok(T) | Err(E)",
        "`try expr`",
        "the v1 keyword list must include G5 try after fail",
        "27",
        "KRV-E363",
        "KRV-E364",
        "KRV-E365",
        "| Stdlib signatures | 78 |",
        "| Error codes | 105 |",
        "2,948 (budget 2,950)",
        "| Reference characters | 10,023 |",
        "| Reference words | 1,536 |",
    ] {
        assert!(baseline.contains(needle), "v1.rs baseline missing G5 assertion: {}", needle);
    }
    let reference = read_repo("spec/v1/reference.md");
    assert!(reference.contains("`Result<T, E> = Ok(T) | Err(E)`"), "reference Result");
    assert!(reference.contains("`try` `match`"), "27-keyword list with try after fail");
    assert!(reference.contains("unary `-` `not` `try`"), "try unary precedence");
    assert!(!reference.contains("Result is a keyword"), "Result is a built-in type name, not a keyword");
    let catalog = read_repo("spec/v1/errors.md");
    for code in ["KRV-E363", "KRV-E364", "KRV-E365"] {
        assert!(catalog.contains(code), "v1 catalog missing {}", code);
    }
}

#[test]
fn example_results_passes_twice_normal_reverse_and_canonical() {
    let work = work_dir("g5-example");
    let src = repo_root().join("examples/v1-results");
    for name in ["config.kriv", "app.kriv"] {
        let text = fs::read_to_string(src.join(name)).expect("read example");
        fs::write(work.join(name), &text).unwrap();
        let check = run_v1(&["fmt", "--check", name], &work);
        assert!(
            check.status.success(),
            "{} must be formatter-canonical: {}{}",
            name,
            stdout(&check),
            stderr(&check)
        );
        let formatted = fmt_text(&work, name, &text);
        assert_eq!(formatted, text, "{} format output must equal the file", name);
        let again = fmt_text(&work, name, &formatted);
        assert_eq!(again, formatted, "{} formatting twice must change nothing", name);
    }
    let app = fs::read_to_string(work.join("app.kriv")).unwrap();
    let normal = test_ok(&work, "app.kriv", &app);
    for name in ["result values and propagation", "result errors are values", "propagation stops at the first error"] {
        assert!(normal.contains(&format!("PASS  {}  (app.kriv:", name)), "missing passing test {}: {}", name, normal);
    }
    assert!(normal.contains("3 test(s): 3 passed, 0 failed"), "normal report: {}", normal);

    let text = fs::read_to_string(src.join("app.kriv")).unwrap();
    let first = text.find("test \"").expect("first test");
    let mut positions: Vec<usize> = text.match_indices("\ntest \"").map(|(i, _)| i + 1).collect();
    positions.push(text.len());
    let header = text[..first].trim_end().to_string() + "\n\n";
    let mut blocks: Vec<&str> = Vec::new();
    for w in positions.windows(2) {
        blocks.push(text[w[0]..w[1]].trim_end());
    }
    blocks.reverse();
    let reversed = format!("{}{}\n", header, blocks.join("\n\n"));
    let rev = test_ok(&work, "app-reversed.kriv", &reversed);
    assert!(rev.contains("3 test(s): 3 passed, 0 failed"), "reversed report: {}", rev);

    let config = fs::read_to_string(src.join("config.kriv")).unwrap();
    let original_config = read_repo("examples/v1-results/config.kriv");
    let original_app = read_repo("examples/v1-results/app.kriv");
    assert_eq!(config, original_config, "example config file in the repo must not change");
    assert_eq!(text, original_app, "example app file in the repo must not change");
}

#[test]
fn task_validation_in_kriv_v0_and_v1() {
    let bench = repo_root().join("../bench");
    let cases: &[&[&str]] = &[
        &["cli.ts", "validate", "--suite", "dev", "--lang", "kriv"],
        &["cli.ts", "validate", "--suite", "dev", "--lang", "kriv", "--kriv-v1"],
        &["cli.ts", "validate", "--suite", "heldout", "--lang", "kriv", "--kriv-v1"],
        &["cli.ts", "validate", "--suite", "heldout-v2", "--lang", "kriv", "--kriv-v1"],
    ];
    for args in cases {
        let out = Command::new("node")
            .args(*args)
            .current_dir(&bench)
            .env("KRIV_BIN", v0())
            .env("KRIV_V1_BIN", v1())
            .output()
            .expect("run benchmark validation");
        let txt = format!("{}{}", stdout(&out), stderr(&out));
        assert!(
            out.status.success(),
            "validation failed for {:?}: {}",
            args,
            txt
        );
        assert!(txt.contains("tasks valid"), "validation summary for {:?}: {}", args, txt);
    }
}
