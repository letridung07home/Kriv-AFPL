//! v1 Phase 1 tests for growth set 2: first-class functions and closures,
//! function types, `needs` with function values, and the four higher-order
//! `List` helpers. The default `kriv` binary keeps v0 rules.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn v1() -> &'static str {
    env!("CARGO_BIN_EXE_kriv-v1")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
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

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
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

fn code_count(txt: &str, code: &str) -> usize {
    txt.matches(&format!("\"code\":\"{}\"", code)).count()
}

// ---------------------------------------------------------------------------
// Function types, parser, and formatter (6 tests)
// ---------------------------------------------------------------------------

#[test]
fn fn_types_parse_and_nullable_forms() {
    let work = work_dir("v1fn-types-forms");
    check_ok(
        &work,
        "ok.kriv",
        r#"type Handlers = {
  one: fn(Int) -> Int,
  none: fn(),
  multi: fn(Int, String) -> Bool,
  nested: fn(Int) -> fn(Int) -> Int,
  grouped: fn(Int) -> (fn(Int) -> Int),
  clocked: fn(Int) -> Int needs { time },
  acts: fn() needs { console, fs },
  maybe_ret: (fn(Int) -> Int) | Null,
  maybe_none: fn() | Null
}

fn make() -> fn(Int) -> Int {
  return fn(x: Int) -> Int {
    return x
  }
}

fn apply(f: fn(Int) -> Int, x: Int) -> Int {
  return f(x)
}

fn pick(f: (fn(Int) -> Int) | Null, x: Int) -> Int {
  if f == null {
    return 0
  }
  return f(x)
}

fn no_result(f: fn()) {
  f()
}

fn pair() -> fn(Int, String) -> Bool {
  return fn(a: Int, b: String) -> Bool {
    return a > 0 and b.len > 0
  }
}

test "types" {
  expect apply(make(), 4) == 4
  expect pick(make(), 3) == 3
  expect pick(null, 3) == 0
  let h = Handlers {
    one: make(),
    none: fn() {},
    multi: pair(),
    nested: fn(x: Int) -> fn(Int) -> Int {
      return fn(y: Int) -> Int {
        return x + y
      }
    },
    grouped: fn(x: Int) -> fn(Int) -> Int {
      return fn(y: Int) -> Int {
        return x * y
      }
    },
    clocked: fn(x: Int) -> Int { return x },
    acts: fn() {},
    maybe_ret: null,
    maybe_none: null,
  }
  expect h.one(1) == 1
  expect h.multi(1, "a")
  let _ = h
}
"#,
    );
}

#[test]
fn fn_type_needs_and_type_errors() {
    let work = work_dir("v1fn-type-errors");
    let txt = check_err(
        &work,
        "needs.kriv",
        r#"fn f(a: fn(Int) -> Int needs {}) {
}

fn g(a: fn(Int) -> Int needs { bogus }) {
}

fn h(a: fn(Int) -> Int needs { console, console }) {
}

fn k(a: fn(Int) -> Int needs { time, console }) {
}

fn bad(a: fn(Int) -> String | Int) {
}
"#,
    );
    assert!(code_count(&txt, "KRV-E007") >= 1, "empty needs on type must be E007: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E201"), 1, "expected one E201: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E202"), 1, "expected one E202: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E203"), 1, "expected one E203: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E111"), 1, "expected one E111: {}", txt);
    assert!(
        txt.contains("\"message\":\"unknown capability bogus\""),
        "bad E201 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"duplicate capability console\""),
        "bad E202 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"capabilities must be in canonical order\""),
        "bad E203 message: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"fix\"")
            && txt.contains("\"message\":\"duplicate capability console\"")
            && txt.contains("\"old\":\", console\",\"new\":\"\""),
        "E202 must fix the duplicate: {}",
        txt
    );
    assert!(
        txt.contains("\"new\":\"needs { console, time }\""),
        "E203 must sort the capabilities: {}",
        txt
    );
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 5, "only the five type/needs errors: {}", txt);
    assert!(
        txt.contains("\"message\":\"only T | Null unions are allowed\""),
        "bad E111 message: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"String | Int\""),
        "bad E111 found: {}",
        txt
    );

    let txt = check_err(&work, "malformed.kriv", "fn f(a: fn(Int) ->) {\n}\n");
    assert!(code_count(&txt, "KRV-E007") >= 1, "malformed type must be E007: {}", txt);
}

#[test]
fn lambda_grammar_errors() {
    let work = work_dir("v1fn-lambda-grammar");
    let txt = check_err(
        &work,
        "untyped.kriv",
        "fn f() {\n  let g = fn(x) -> Int {\n    return 1\n  }\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E007"), 1, "untyped lambda parameter must be E007: {}", txt);
    assert!(
        txt.contains("\"message\":\"expected `:`, found )\""),
        "bad untyped parameter message: {}",
        txt
    );

    let txt = check_err(
        &work,
        "needs.kriv",
        "fn f() {\n  let g = fn(x: Int) needs { time } {\n    return x\n  }\n}\n",
    );
    assert!(code_count(&txt, "KRV-E007") >= 1, "needs on a lambda must be E007: {}", txt);
    assert!(
        txt.contains("\"message\":\"expected `{`, found needs\""),
        "bad lambda needs message: {}",
        txt
    );

    let txt = check_err(&work, "misplaced.kriv", "fn f() {\n  let g = fn\n}\n");
    assert!(code_count(&txt, "KRV-E007") >= 1, "misplaced fn must be E007: {}", txt);
}

#[test]
fn formatter_fn_types_canonical() {
    let work = work_dir("v1fn-fmt-types");
    let source = "type S = { f: fn( Int , Int ) -> Int, g: fn(Int) -> (fn(Int) -> Int) needs { time }, h: (fn(Int)->Int)|Null, j: fn(Int)|Null, k: fn(Int) -> Int needs { time , console } }\n\nfn f(g: fn(Int)->Int needs { time, console }) -> (fn(Int) -> Int) | Null {\n  return null\n}\n";
    let expected = "type S = { f: fn(Int, Int) -> Int, g: fn(Int) -> (fn(Int) -> Int) needs { time }, h: (fn(Int) -> Int) | Null, j: fn(Int) | Null, k: fn(Int) -> Int needs { console, time } }\n\nfn f(g: fn(Int) -> Int needs { console, time }) -> (fn(Int) -> Int) | Null {\n  return null\n}\n";
    let formatted = fmt_text(&work, "app.kriv", source);
    assert_eq!(formatted, expected, "unexpected function type formatting");
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatting twice must give the same text");
    let chk = run_v1(&["fmt", "--check", "app.kriv"], &work);
    assert!(chk.status.success(), "fmt --check failed: {}", stdout(&chk));
}

#[test]
fn formatter_lambda_layout_and_idempotence() {
    let work = work_dir("v1fn-fmt-lambda");
    let source = "type S = { cb: fn(Int)->Int }\nfn f(xs: [Int], g: fn(Int)->Int) -> Int {\n  let a=xs.map(fn(x:Int)->Int{return x+g(x)})\n  let b=g(1)\n  let c=fn(x:Int){}\n  let s=S{cb:fn(x:Int)->Int{\nreturn x\n}}\n  return a.fold(0,fn(acc:Int,x:Int)->Int{return acc+x})\n}\n";
    let expected = "type S = { cb: fn(Int) -> Int }\n\nfn f(xs: [Int], g: fn(Int) -> Int) -> Int {\n  let a = xs.map(fn(x: Int) -> Int {\n    return x + g(x)\n  })\n  let b = g(1)\n  let c = fn(x: Int) {\n  }\n  let s = S { cb: fn(x: Int) -> Int {\n    return x\n  } }\n  return a.fold(0, fn(acc: Int, x: Int) -> Int {\n    return acc + x\n  })\n}\n";
    let formatted = fmt_text(&work, "app.kriv", source);
    assert_eq!(formatted, expected, "unexpected lambda formatting");
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatting twice must give the same text");
    let chk = run_v1(&["fmt", "--check", "app.kriv"], &work);
    assert!(chk.status.success(), "fmt --check failed: {}", stdout(&chk));
    check_clean(&work, "app.kriv");
}

#[test]
fn diagnostics_show_fn_types_with_needs() {
    let work = work_dir("v1fn-diag-types");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn show(n: Int) -> Int needs { console } {
  console.print(str.from_int(n))
  return n
}

fn pure(f: fn(Int) -> Int) -> Int {
  return f(2)
}

fn main() {
  let a: fn(Int) -> Int = show
  let b: fn(Int) -> Int = fn(x: Int) -> Int {
    return x
  }
  pure(b)
  pure(fn(x: Int) -> Int {
    return x
  })
  let c = fn(x: Int) -> Int {
    return x
  }
  c(1)
  let d = show
  let e: [Int] = [1]
  pure(e)
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E301"), 1, "expected E301: {}", txt);
    assert!(
        txt.contains("\"message\":\"a has type fn(Int) -> Int, found fn(Int) -> Int needs { console }\""),
        "bad E301 message with needs: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"fn(Int) -> Int needs { console }\""),
        "bad E301 found: {}",
        txt
    );
    assert!(
        txt.contains("\"needed\":\"fn(Int) -> Int\""),
        "bad E301 needed: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E323"), 1, "expected E323 for non-function: {}", txt);
    assert!(
        txt.contains("\"message\":\"argument 1 of pure has type fn(Int) -> Int, found [Int]\""),
        "bad E323 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"fn pure takes 1 argument(s), found 0\"") == false,
        "unexpected arity error: {}",
        txt
    );
}

// ---------------------------------------------------------------------------
// Named function values and calls (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn named_fn_values_and_reassignment() {
    let work = work_dir("v1fn-named-values");
    test_ok(
        &work,
        "app.kriv",
        r#"fn double(x: Int) -> Int {
  return x * 2
}

fn triple(x: Int) -> Int {
  return x * 3
}

fn apply(f: fn(Int) -> Int, x: Int) -> Int {
  return f(x)
}

fn silence() {
}

test "named values" {
  let f = double
  expect f(4) == 8
  expect apply(f, 5) == 10
  let g: fn(Int) -> Int = triple
  expect g(2) == 6
  let h = f
  f = triple
  expect f(4) == 12
  expect h(4) == 8
  let n: fn() = silence
  let r: Null = n()
  expect r == null
}
"#,
    );
}

#[test]
fn named_fn_needs_fit_errors_and_pure_fits() {
    let work = work_dir("v1fn-needs-fit");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn dbl(x: Int) -> Int {
  return x * 2
}

fn shout(n: Int) -> Int needs { console } {
  console.print(str.from_int(n))
  return n
}

fn ret_bad() -> fn(Int) -> Int {
  return shout
}

fn main() {
  let a: fn(Int) -> Int = shout
  let b = dbl
  b = shout
  let c: fn(Int) -> Int needs { console } = dbl
  let d = shout
  let _ = c
  let _ = d
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E302"), 1, "expected E302: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E301"), 1, "expected E301: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E325"), 1, "expected E325: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 3, "only E301/E302/E325: {}", txt);
    assert!(
        txt.contains("\"message\":\"function returns fn(Int) -> Int, found fn(Int) -> Int needs { console }\""),
        "bad E302 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"a has type fn(Int) -> Int, found fn(Int) -> Int needs { console }\""),
        "bad E301 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"b has type fn(Int) -> Int, found fn(Int) -> Int needs { console }\""),
        "bad E325 message: {}",
        txt
    );
    for code in ["KRV-E301", "KRV-E302", "KRV-E325"] {
        assert!(txt.contains("\"state\":\"no-fix\"") && txt.contains(code), "code state: {}", txt);
    }
    assert!(
        txt.contains("\"found\":\"fn(Int) -> Int needs { console }\""),
        "bad found type with needs: {}",
        txt
    );

    check_ok(
        &work,
        "ok.kriv",
        r#"fn dbl(x: Int) -> Int {
  return x * 2
}

fn main() {
  let c: fn(Int) -> Int needs { console } = dbl
  let d = c
  let _ = d
}
"#,
    );
}

#[test]
fn fn_value_call_argument_checks_and_e339_fix() {
    let work = work_dir("v1fn-call-args");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn g(s: String) -> Int {
  return s.len
}

fn h(f: fn(String) -> Int) -> Int {
  return f(1)
}

fn bad(f: fn(Int) -> String, n: Int) {
  f("x")
  let k = f()
  let lit = (fn(a: Int) -> Int {
    return a
  })("z")
  let cb = fn(s: String) -> Int {
    return s.len
  }
  cb(2)
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E323"), 2, "expected two E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E322"), 1, "expected one E322: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E339"), 2, "expected two E339: {}", txt);
    assert!(
        txt.contains("\"message\":\"argument 1 of f needs String, found Int; wrap it with str.from_int\""),
        "bad E339 message for f: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 1 of f has type Int, found String\""),
        "bad E323 callee text: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 1 of function has type Int, found String\""),
        "bad E323 lambda text: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"f takes 1 argument(s), found 0\""),
        "bad E322: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 1 of cb needs String, found Int; wrap it with str.from_int\""),
        "bad E339 message: {}",
        txt
    );
    assert!(
        txt.contains("\"old\":\"2\",\"new\":\"str.from_int(2)\""),
        "E339 fix must wrap the argument: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"fix\"") && txt.contains("\"old\":\"1\",\"new\":\"str.from_int(1)\""),
        "E339 must be fix: {}",
        txt
    );

    let txt = check_err(
        &work,
        "named.kriv",
        r#"fn g(s: String) -> Int {
  return s.len
}

fn call(f: fn(String) -> Int) -> Int {
  return f(3)
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E339"), 1, "expected one E339: {}", txt);
    assert!(
        txt.contains("\"message\":\"argument 1 of f needs String, found Int; wrap it with str.from_int\""),
        "bad E339 message for callee text: {}",
        txt
    );
}

#[test]
fn e353_non_function_callees_and_e330_type_name() {
    let work = work_dir("v1fn-e353");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"type S = { n: Int }
type R = Ok | Bad

fn f(x: Int, s: S, xs: [Int], r: R) {
  let a = x(1)
  let b = s(2)
  let c = xs[0](3)
  let d = xs(4)
  let e = (x)(5)
  let g = r(6)
  let h = S(7)
  let i = "abc"(8)
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E353"), 7, "expected seven E353: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E330"), 1, "expected one E330: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 8, "only E330/E353: {}", txt);
    assert!(
        txt.contains("\"message\":\"call needs a function, found [Int]\""),
        "bad list E353: {}",
        txt
    );
    assert!(txt.contains("\"message\":\"call needs a function, found Int\""), "bad Int E353: {}", txt);
    assert!(txt.contains("\"message\":\"call needs a function, found S\""), "bad S E353: {}", txt);
    assert!(
        txt.contains("\"message\":\"call needs a function, found String\""),
        "bad String E353: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"call needs a function, found R\""),
        "bad R E353: {}",
        txt
    );
    assert!(
        txt.contains("\"needed\":\"fn(...)\""),
        "E353 needed: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"S is not callable\""),
        "bad E330: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"no-fix\""),
        "E353 must be no-fix: {}",
        txt
    );
}

#[test]
fn field_fn_calls_and_safe_member_calls() {
    let work = work_dir("v1fn-field-calls");
    let report = test_ok(
        &work,
        "app.kriv",
        r#"type Transform = { name: String, apply: fn(Int) -> Int }
type Counter = { next: fn() -> Int, reset: fn() }
type Box = { value: Int }

fn make_counter() -> Counter {
  let n = 0
  let next = fn() -> Int {
    n = n + 1
    return n
  }
  let reset = fn() {
    n = 0
  }
  return Counter { next: next, reset: reset }
}

fn bump(t: Transform, log: [Int], x: Int) -> Int {
  log.push(1)
  return t.apply(x)
}

fn safe_bump(t: Transform | Null, x: Int) -> Int | Null {
  return t?.apply(x)
}

test "field calls" {
  let log: [Int] = []
  let dbl = Transform { name: "double", apply: fn(x: Int) -> Int { return x * 2 } }
  expect bump(dbl, log, 5) == 10
  expect log.len == 1
  expect (safe_bump(dbl, 4) ?? 0) == 8
  expect safe_bump(null, 4) == null
  let c = make_counter()
  expect c.next() == 1
  expect c.next() == 2
  c.reset()
  expect c.next() == 1
}
"#,
    );
    assert!(report.contains("1 test(s): 1 passed"), "report: {}", report);

    let txt = check_err(
        &work,
        "errs.kriv",
        r#"type Transform = { name: String, apply: fn(Int) -> Int }
type Box = { value: Int }

fn missing(t: Transform, tn: Transform | Null) {
  let a = t.bogus(1)
  let b = tn?.bogus
}

fn non_fn(t: Box | Null, b: Box) {
  let a = b.value(1)
  let c = t?.value(1)
  let d = t?.value
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E307"), 2, "expected two E307: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E353"), 2, "expected two E353: {}", txt);
    assert!(
        txt.contains("\"message\":\"Transform has no member bogus\""),
        "bad missing field: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"call needs a function, found Int\""),
        "bad non-function field call: {}",
        txt
    );
}

#[test]
fn postfix_calls_paren_index_and_result() {
    let work = work_dir("v1fn-postfix");
    test_ok(
        &work,
        "app.kriv",
        r#"fn add(a: Int, b: Int) -> Int {
  return a + b
}

fn make_adder() -> fn(Int) -> Int {
  return fn(x: Int) -> Int {
    return x + 10
  }
}

fn make_const(n: Int) -> fn() -> Int {
  return fn() -> Int {
    return n
  }
}

test "postfix calls" {
  expect (fn(x: Int) -> Int {
    return x - 1
  })(5) == 4
  let fns: [fn(Int) -> Int] = [
    fn(x: Int) -> Int {
      return x + 1
    },
    fn(x: Int) -> Int {
      return x * 10
    },
  ]
  expect fns[0](2) == 3
  expect fns[1](2) == 20
  expect make_adder()(5) == 15
  expect make_const(7)() == 7
  expect (add)(3, 4) == 7
  let table: Map<fn(Int) -> Int> = { "a": fn(x: Int) -> Int {
    return x + 100
  } }
  let got = table.get("a")
  if got == null {
    fail "missing"
  }
  expect got(1) == 101
}
"#,
    );
}

#[test]
fn no_result_call_type_is_null() {
    let work = work_dir("v1fn-no-result");
    check_ok(
        &work,
        "ok.kriv",
        r#"fn silence() {
}

fn run(f: fn()) -> Null {
  let a: Null = f()
  return a
}

fn main() {
  let n = silence
  let r: Null = n()
  let s: Null = run(n)
  let _ = r
  let _ = s
}
"#,
    );
    test_ok(
        &work,
        "app.kriv",
        r#"fn bump(log: [Int]) {
  log.push(1)
}

test "no result is null" {
  let log: [Int] = []
  let f = fn() {
    log.push(2)
  }
  let r: Null = f()
  expect r == null
  bump(log)
  expect log == [2, 1]
  let g: fn([Int]) = bump
  let s: Null = g(log)
  expect s == null
  expect log == [2, 1, 1]
}
"#,
    );
}

#[test]
fn lambda_control_flow_errors() {
    let work = work_dir("v1fn-lambda-control");
    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn f() {
  let a = fn(x: Int) -> Int {
    return "s"
  }
  let b = fn(x: Int) -> Int {
    let y = x + 1
  }
  let c = fn(x: Int) -> Int {
    return
  }
  let d = fn(x: Int) -> Int {
    break
  }
  let e = fn(x: Int) -> Int {
    let g = fn(y: Int) -> Int {
      return y
    }
    return g(x)
  }
  let i = fn(x: Int) {
    return
  }
  let j = fn(x: Int) -> fn(Int) -> Int {
    let k = fn(y: Int) -> Int {
      return y
    }
    return k
  }
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E302"), 1, "expected E302: {}", txt);
    assert!(
        txt.contains("\"message\":\"function returns Int, found String\""),
        "bad E302: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E303"), 1, "expected E303: {}", txt);
    assert!(
        txt.contains("\"message\":\"function can finish without returning Int\""),
        "bad E303: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E304"), 1, "expected E304: {}", txt);
    assert!(
        txt.contains("\"message\":\"return does not match the function result\""),
        "bad E304: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E333"), 1, "expected E333 for break in lambda: {}", txt);
    assert!(
        txt.contains("\"needed\":\"inside `for` or `while`\""),
        "break in lambda needed text: {}",
        txt
    );
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 4, "only E302/E303/E304/E333: {}", txt);

    let txt = check_err(
        &work,
        "named.kriv",
        "fn f() {\n  let g = fn() -> Int {\n    fn inner() -> Int {\n      return 1\n    }\n    return inner()\n  }\n}\n",
    );
    assert!(code_count(&txt, "KRV-E007") >= 1, "named fn in lambda must be E007: {}", txt);
    assert!(
        txt.contains("expected anonymous function `fn(...)`, found fn"),
        "bad named-fn-in-lambda message: {}",
        txt
    );

    test_ok(
        &work,
        "app.kriv",
        r#"fn bump(log: [Int]) {
  log.push(1)
}

fn main() {
  let a = fn(x: Int) -> Int {
    let g = fn(y: Int) -> Int {
      if y > 0 {
        return y
      }
      return 0
    }
    let _ = g(2)
    return x + 1
  }
  let _ = a(1)
}

test "lambda control" {
  let li = fn() {
    return
  }
  li()
  let f = fn(x: Int) -> Int {
    if x < 0 {
      fail "negative"
    }
    return x
  }
  expect f(3) == 3
  expect_fail f(-1), "negative"
  let out = fn(x: Int) -> Int {
    let inner = fn(y: Int) -> Int {
      return y + 1
    }
    return inner(x) * 2
  }
  expect out(3) == 8
  let noop = fn() {
    let _ = bump
  }
  let _ = noop
}
"#,
    );
}

// ---------------------------------------------------------------------------
// Needs with function values (6 tests)
// ---------------------------------------------------------------------------

#[test]
fn lambda_needs_inference_e204_and_fix() {
    let work = work_dir("v1fn-lambda-needs");
    fs::write(
        work.join("app.kriv"),
        r#"fn f() {
  let g = fn() {
    console.print("x")
  }
  g()
}
"#,
    )
    .unwrap();
    let out = run_v1(&["check", "--json", "app.kriv"], &work);
    assert_eq!(out.status.code(), Some(1));
    let txt = stdout(&out);
    assert_eq!(code_count(&txt, "KRV-E204"), 1, "expected one E204: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 1, "only E204: {}", txt);
    assert!(
        txt.contains("\"message\":\"f calls g, which needs console. f does not list it.\""),
        "bad E204 message: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"fix\"") && txt.contains("\"old\":\"{\",\"new\":\"needs { console } {\""),
        "bad E204 fix: {}",
        txt
    );

    let fix = run_v1(&["fix", "--json", "app.kriv"], &work);
    assert!(fix.status.success(), "fix failed: {}{}", stdout(&fix), stderr(&fix));
    let fixed = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(fixed.starts_with("fn f() needs { console } {"), "fix text: {}", fixed);
    check_clean(&work, "app.kriv");

    let txt = check_err(
        &work,
        "lit.kriv",
        "fn lit() {\n  (fn() {\n    time.sleep(1)\n  })()\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E204"), 1, "expected one E204: {}", txt);
    assert!(
        txt.contains("\"message\":\"lit calls function, which needs time. lit does not list it.\""),
        "bad E204 lambda-literal message: {}",
        txt
    );
}

#[test]
fn lambda_needs_from_named_fn_and_fn_value() {
    let work = work_dir("v1fn-lambda-needs-named");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn show(n: Int) needs { console } {
  console.print(str.from_int(n))
}

fn call_named() {
  let g = fn() {
    show(1)
  }
  g()
}

fn with_cb(cb: fn() needs { console, time }) {
  cb()
}

fn none() {
}

fn later() -> fn() needs { console } {
  let g = fn() {
    console.print("x")
  }
  return g
}

fn pure_carrier() -> fn() needs { console } {
  return fn() {
    console.print("y")
  }
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E204"), 3, "expected three E204: {}", txt);
    assert!(
        txt.contains("\"message\":\"call_named calls g, which needs console. call_named does not list it.\""),
        "named fn through lambda: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"with_cb calls cb, which needs console. with_cb does not list it.\""),
        "fn value needs console: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"with_cb calls cb, which needs time. with_cb does not list it.\""),
        "fn value needs time: {}",
        txt
    );
    assert!(!txt.contains("later"), "uncalled lambda adds no need: {}", txt);
    assert!(!txt.contains("pure_carrier"), "creating a closure adds no need: {}", txt);

    let report = test_ok(
        &work,
        "ok.kriv",
        r#"fn show(n: Int) needs { console } {
  console.print(str.from_int(n))
}

fn pure_carrier() -> fn() needs { console } {
  return fn() {
    console.print("y")
  }
}

test "carried" {
  fake.clock(0)
  let g = pure_carrier()
  g()
  expect fake.output() == ["y"]
  let h = show
  h(4)
  expect fake.output() == ["y", "4"]
}
"#,
    );
    assert!(report.contains("1 test(s): 1 passed"), "report: {}", report);
}

#[test]
fn e204_fn_value_callees_and_chain_fix() {
    let work = work_dir("v1fn-e204-chain");
    fs::write(
        work.join("app.kriv"),
        r#"type Holder = { run: fn(Int) needs { time } }

fn outer(h: Holder, f: fn() needs { console }) {
  let a = h.run(1)
  f()
}
"#,
    )
    .unwrap();
    let out = run_v1(&["check", "--json", "app.kriv"], &work);
    let txt = stdout(&out);
    assert_eq!(code_count(&txt, "KRV-E204"), 2, "expected two E204: {}", txt);
    assert!(
        txt.contains("\"message\":\"outer calls h.run, which needs time. outer does not list it.\""),
        "field callee text: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"outer calls f, which needs console. outer does not list it.\""),
        "variable callee text: {}",
        txt
    );

    fs::write(
        work.join("chain.kriv"),
        r#"fn inner() {
  console.print("x")
}

fn mid() {
  inner()
}

fn top() {
  mid()
}
"#,
    )
    .unwrap();
    let fix = run_v1(&["fix", "--json", "chain.kriv"], &work);
    assert!(fix.status.success(), "fix failed: {}{}", stdout(&fix), stderr(&fix));
    assert!(
        stdout(&fix).contains("\"code\":\"KRV-E204\",\"file\":\"chain.kriv\",\"edits\":3"),
        "one patch must cover the chain: {}",
        stdout(&fix)
    );
    let fixed = fs::read_to_string(work.join("chain.kriv")).unwrap();
    assert!(fixed.contains("fn inner() needs { console } {"), "inner: {}", fixed);
    assert!(fixed.contains("fn mid() needs { console } {"), "mid: {}", fixed);
    assert!(fixed.contains("fn top() needs { console } {"), "top: {}", fixed);
    check_clean(&work, "chain.kriv");
}

#[test]
fn test_roots_closure_needs_and_net_e401() {
    let work = work_dir("v1fn-test-roots");
    test_ok(
        &work,
        "app.kriv",
        r#"fn run(f: fn(Int) -> Int needs { console }, n: Int) -> Int needs { console } {
  return f(n)
}

test "console closure" {
  fake.clock(0)
  let g = fn(n: Int) -> Int {
    console.print(str.from_int(n))
    return n
  }
  let r = run(g, 7)
  expect r == 7
  expect fake.output() == ["7"]
}
"#,
    );

    let txt = check_err(
        &work,
        "net.kriv",
        r#"fn make() -> fn() needs { net } {
  return fn() {
    let t = net.connect("h", 1)
    t.close()
  }
}

test "net closure" {
  let g = make()
  g()
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E401"), 1, "expected E401 for net closure: {}", txt);
    assert!(
        txt.contains("\"message\":\"test needs net, which has no fake provider\""),
        "bad E401 message: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"no-fix\""),
        "E401 must be no-fix: {}",
        txt
    );
}

#[test]
fn function_type_needs_errors_and_pure_fit() {
    let work = work_dir("v1fn-fn-type-needs");
    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn a(f: fn(Int) -> Int needs { bogus }) {
}

fn b(f: fn(Int) -> Int needs { console, console }) {
}

fn c(f: fn(Int) -> Int needs { time, console }) {
}

fn d(f: fn(Int) -> Int needs { console }) {
  let g: fn(Int) -> Int needs { console } = f
  let h: fn(Int) -> Int needs { console, time } = f
  let _ = g
  let _ = h
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E201"), 1, "expected E201: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E202"), 1, "expected E202: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E203"), 1, "expected E203: {}", txt);
    assert!(
        txt.contains("\"state\":\"fix\"")
            && txt.contains("\"message\":\"duplicate capability console\"")
            && txt.contains("\"old\":\", console\",\"new\":\"\""),
        "E202 fix: {}",
        txt
    );
    assert!(
        txt.contains("\"new\":\"needs { console, time }\""),
        "E203 fix: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E205"), 0, "function types have no E205: {}", txt);
    assert_eq!(
        txt.matches("\"code\":\"KRV-E").count(),
        3,
        "only E201/E202/E203: {}",
        txt
    );

    check_ok(
        &work,
        "fit.kriv",
        r#"fn pure_ok(f: fn(Int) -> Int needs { console }) {
}

fn dbl(x: Int) -> Int {
  return x * 2
}

fn needs_less(f: fn(Int) -> Int) {
}

fn shout(n: Int) -> Int needs { console } {
  console.print(str.from_int(n))
  return n
}

fn main() {
  pure_ok(dbl)
  needs_less(dbl)
  let g: fn(Int) -> Int needs { time } = fn(x: Int) -> Int {
    return x
  }
  let _ = g
  let _ = shout
}
"#,
    );
}

#[test]
fn pure_returns_needs_closure_and_named_calls_param() {
    let work = work_dir("v1fn-pure-carrier");
    let report = test_ok(
        &work,
        "app.kriv",
        r#"fn make_logger(prefix: String) -> fn(String) needs { console } {
  return fn(msg: String) {
    console.print(prefix + msg)
  }
}

fn emit_all(prefix: String) needs { console } {
  let log = make_logger(prefix)
  log("a")
  log("b")
}

test "pure carrier" {
  fake.clock(0)
  let f = make_logger(">")
  f("x")
  emit_all("!")
  expect fake.output() == [">x", "!a", "!b"]
}
"#,
    );
    assert!(report.contains("1 test(s): 1 passed"), "report: {}", report);

    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn show(n: Int) needs { console } {
  console.print(str.from_int(n))
}

fn call_param(f: fn(Int) needs { console }, n: Int) {
  f(n)
}

fn caller(g: fn(Int) needs { console }) {
  call_param(g, 1)
}

fn direct() {
  let h = show
  h(2)
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E204"), 2, "expected two E204: {}", txt);
    assert!(
        txt.contains("\"message\":\"call_param calls f, which needs console. call_param does not list it.\""),
        "param callee: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"direct calls h, which needs console. direct does not list it.\""),
        "fn value callee: {}",
        txt
    );
    assert_eq!(
        txt.matches("\"new\":\"needs { console } {\"").count(),
        3,
        "the patch must cover call_param, caller, and direct: {}",
        txt
    );
}

// ---------------------------------------------------------------------------
// Closures and capture (9 tests)
// ---------------------------------------------------------------------------

#[test]
fn capture_param_and_mutable_local_shared_cell() {
    let work = work_dir("v1fn-capture-shared");
    test_ok(
        &work,
        "app.kriv",
        r#"type Counter = { next: fn() -> Int, reset: fn() }

fn make_adder(step: Int) -> fn(Int) -> Int {
  return fn(x: Int) -> Int {
    return x + step
  }
}

fn make_counter() -> Counter {
  let n = 0
  let next = fn() -> Int {
    n = n + 1
    return n
  }
  let reset = fn() {
    n = 0
  }
  return Counter { next: next, reset: reset }
}

fn make_pair() -> (fn() -> Int) | Null {
  let n = 10
  let read = fn() -> Int {
    return n
  }
  let bump = fn() {
    n = n + 5
  }
  bump()
  bump()
  return read
}

test "capture" {
  let add3 = make_adder(3)
  let add10 = make_adder(10)
  expect add3(4) == 7
  expect add10(4) == 14
  expect add3(4) == 7
  let c = make_counter()
  expect c.next() == 1
  expect c.next() == 2
  c.reset()
  expect c.next() == 1
  let r = make_pair()
  if r == null {
    fail "missing"
  }
  expect r() == 20
}
"#,
    );
}

#[test]
fn fresh_binding_per_let_in_while_iteration() {
    let work = work_dir("v1fn-fresh-while");
    test_ok(
        &work,
        "app.kriv",
        r#"fn collect(n: Int) -> [fn() -> Int] {
  let out: [fn() -> Int] = []
  let i = 0
  while i < n {
    let k = i * 10
    out.push(fn() -> Int {
      return k
    })
    i = i + 1
  }
  return out
}

fn mutate_loop() -> [Int] {
  let out: [Int] = []
  let i = 0
  while i < 3 {
    let cell = 0
    let bump = fn() -> Int {
      cell = cell + 1
      return cell
    }
    let _ = bump()
    let _ = bump()
    out.push(cell)
    i = i + 1
  }
  return out
}

test "fresh let" {
  let fns = collect(3)
  let got: [Int] = []
  for f in fns {
    got.push(f())
  }
  expect got == [0, 10, 20]
  expect mutate_loop() == [2, 2, 2]
}
"#,
    );
}

#[test]
fn fresh_binding_per_for_list_and_range_iteration() {
    let work = work_dir("v1fn-fresh-for");
    test_ok(
        &work,
        "app.kriv",
        r#"fn from_list(xs: [Int]) -> [fn() -> Int] {
  let out: [fn() -> Int] = []
  for x in xs {
    out.push(fn() -> Int {
      return x
    })
  }
  return out
}

fn from_range(a: Int, b: Int) -> [fn() -> Int] {
  let out: [fn() -> Int] = []
  for i in a..b {
    out.push(fn() -> Int {
      return i * i
    })
  }
  return out
}

test "fresh for" {
  let a = from_list([1, 2, 3])
  let b = from_range(2, 5)
  expect a.len == 3
  expect a[0]() == 1
  expect a[1]() == 2
  expect a[2]() == 3
  expect b[0]() == 4
  expect b[1]() == 9
  expect b[2]() == 16
}
"#,
    );
}

#[test]
fn nested_lambdas_capture_transitively() {
    let work = work_dir("v1fn-nested-capture");
    test_ok(
        &work,
        "app.kriv",
        r#"fn add3(a: Int, b: Int) -> fn(Int) -> fn(Int) -> Int {
  return fn(c: Int) -> fn(Int) -> Int {
    return fn(d: Int) -> Int {
      return a + b + c + d
    }
  }
}

fn deep_counter() -> fn() -> Int {
  let n = 0
  let make = fn() -> fn() -> Int {
    return fn() -> Int {
      n = n + 1
      return n
    }
  }
  return make()
}

test "nested capture" {
  let f = add3(1, 2)
  let g = f(3)
  expect g(4) == 10
  expect f(10)(20) == 33
  let c = deep_counter()
  expect c() == 1
  expect c() == 2
  expect c() == 3
}
"#,
    );
}

#[test]
fn returned_closure_outlives_frame_with_heap_values() {
    let work = work_dir("v1fn-outlive");
    test_ok(
        &work,
        "app.kriv",
        r#"type Pair = { add: fn(Int) -> Int, total: fn() -> Int }

fn make_pair(label: String) -> Pair {
  let log = [1]
  let add = fn(x: Int) -> Int {
    log.push(x)
    return log.len
  }
  let total = fn() -> Int {
    let s = 0
    for v in log {
      s = s + v
    }
    return s
  }
  let _ = label
  return Pair { add: add, total: total }
}

test "outlive" {
  let p = make_pair("x")
  expect p.total() == 1
  expect p.add(5) == 2
  expect p.add(7) == 3
  expect p.total() == 13
}
"#,
    );
}

#[test]
fn shadowing_with_let_and_lambda_parameter() {
    let work = work_dir("v1fn-shadow");
    test_ok(
        &work,
        "app.kriv",
        r#"fn shadow() -> Int {
  let x = 1
  let f = fn() -> Int {
    return x
  }
  let x = 2
  let g = fn() -> Int {
    return x
  }
  let h = fn(x: Int) -> fn() -> Int {
    return fn() -> Int {
      return x
    }
  }
  let inner = h(9)
  return f() * 100 + g() * 10 + inner()
}

fn shadow_param(x: Int) -> Int {
  let f = fn(x: Int) -> Int {
    return x + 1
  }
  return f(x) + x
}

test "shadow" {
  expect shadow() == 129
  expect shadow_param(4) == 9
}
"#,
    );
}

#[test]
fn captured_fn_value_call_reassign_and_needs() {
    let work = work_dir("v1fn-captured-fn");
    test_ok(
        &work,
        "app.kriv",
        r#"fn double(x: Int) -> Int {
  return x * 2
}

fn triple(x: Int) -> Int {
  return x * 3
}

test "captured fn value" {
  let f = double
  let apply = fn(x: Int) -> Int {
    return f(x)
  }
  expect apply(3) == 6
  f = triple
  expect apply(3) == 9
  expect f(3) == 9
}
"#,
    );

    let txt = check_err(
        &work,
        "needs.kriv",
        r#"fn shout(n: Int) -> Int needs { console } {
  console.print(str.from_int(n))
  return n
}

fn run() -> Int {
  let f = shout
  let g = fn(x: Int) -> Int {
    return f(x)
  }
  return g(2)
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E204"), 1, "expected one E204: {}", txt);
    assert!(
        txt.contains("\"message\":\"run calls g, which needs console. run does not list it.\""),
        "bad E204 message: {}",
        txt
    );
}

#[test]
fn closure_and_cell_cycle_runs_and_exits() {
    let work = work_dir("v1fn-cycle");
    test_ok(
        &work,
        "app.kriv",
        r#"fn make_cycle() -> fn() -> Int {
  let count = 0
  let fns: [fn() -> Int] = []
  let step = fn() -> Int {
    count = count + 1
    return fns.len + count
  }
  fns.push(step)
  let again = fn() -> Int {
    fns.push(step)
    return step()
  }
  return again
}

test "cycle" {
  let c = make_cycle()
  expect c() == 3
  expect c() == 5
  expect c() == 7
}
"#,
    );
}

#[test]
fn lambda_null_narrowing_and_no_flow_out() {
    let work = work_dir("v1fn-narrow");
    test_ok(
        &work,
        "app.kriv",
        r#"fn main() {
  let x: Int | Null = 5
  if x != null {
    let f = fn() -> Int {
      if x == null {
        return 0
      }
      return x + 1
    }
    let _ = f()
  }
}

test "narrowing" {
  let x: Int | Null = 5
  let out: [Int] = []
  if x != null {
    let f = fn() -> Int {
      if x != null {
        return x
      }
      return 0
    }
    out.push(f())
    x = null
    out.push(f())
    x = 7
    out.push(f())
  }
  expect out == [5, 0, 7]
  let y: Int | Null = 8
  let g = fn() -> Int {
    if y == null {
      return -1
    }
    return y * 2
  }
  let a = g()
  y = null
  let b = g()
  expect a == 16
  expect b == -1
}
"#,
    );

    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn outer(x: Int | Null) -> Null {
  if x != null {
    let f = fn() -> Int {
      return x
    }
    let _ = f()
  }
  let g = fn() -> Int {
    if x != null {
      return x + 1
    }
    return 0
  }
  if x != null {
    let h = fn() -> Null {
      let _ = x
      return null
    }
    let _ = h()
  }
  let h = fn() -> Int {
    return x
  }
  let _ = g()
  let _ = h()
  return null
}

fn flow() -> Null {
  let y: Int | Null = 1
  let set = fn() {
    y = 7
  }
  set()
  let z: Int = y
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E324"), 3, "expected three E324: {}", txt);
    assert!(
        txt.contains("\"message\":\"x is nullable here; Int is needed\""),
        "bad E324: {}",
        txt
    );
}

// ---------------------------------------------------------------------------
// Comparison and operators (3 tests)
// ---------------------------------------------------------------------------

#[test]
fn e354_comparison_function_containing_types() {
    let work = work_dir("v1fn-e354");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"type S = { f: fn(Int) -> Int, n: Int }
type U = Ok(fn(Int) -> Int) | Bad

fn f(a: fn(Int) -> Int, b: fn(Int) -> Int, sa: (fn(Int) -> Int) | Null, sb: (fn(Int) -> Int) | Null, s: S, s2: S, xs: [fn(Int) -> Int], ys: [fn(Int) -> Int], m: Map<fn(Int) -> Int>, m2: Map<fn(Int) -> Int>, u: U, u2: U) {
  let a1 = a == b
  let a2 = a != b
  let a3 = s == s2
  let a4 = xs != ys
  let a5 = m == m2
  let a6 = u == u2
  let a7 = sa == sb
  let a8 = sa != sb
  let a9 = sb == sa
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E354"), 9, "expected nine E354: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 9, "only E354: {}", txt);
    assert!(
        txt.contains("\"message\":\"cannot compare fn(Int) -> Int; it contains a function\""),
        "bad fn E354 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"cannot compare S; it contains a function\""),
        "bad struct E354 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"cannot compare [fn(Int) -> Int]; it contains a function\""),
        "bad list E354 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"cannot compare Map<fn(Int) -> Int>; it contains a function\""),
        "bad map E354 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"cannot compare U; it contains a function\""),
        "bad union E354 message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"cannot compare (fn(Int) -> Int) | Null; it contains a function\""),
        "bad nullable E354 message: {}",
        txt
    );
    assert!(txt.contains("\"needed\":\"a type without function values\""), "E354 needed: {}", txt);
    assert!(
        txt.contains("\"found\":\"(fn(Int) -> Int) | Null\""),
        "E354 nullable found: {}",
        txt
    );
    assert!(txt.contains("\"state\":\"no-fix\""), "E354 must be no-fix: {}", txt);
}

#[test]
fn null_checks_on_nullable_functions_allowed() {
    let work = work_dir("v1fn-null-checks");
    check_ok(
        &work,
        "ok.kriv",
        r#"fn main() {
  let f: (fn(Int) -> Int) | Null = null
  if f == null {
    let _ = f
  }
  let a = f == null
  let b = f != null
  let c = f != null and f(1) == 1
  if f == null {
    return
  }
  let d = f(2)
  let n: fn() | Null = null
  let e = n == null
  let _ = a
  let _ = b
  let _ = c
  let _ = d
  let _ = e
}

fn pick(f: (fn(Int) -> Int) | Null) -> Int {
  if f != null and f(2) == 4 {
    return 5
  }
  if f == null {
    return -1
  }
  return f(5)
}
"#,
    );
    test_ok(
        &work,
        "app.kriv",
        r#"fn double(x: Int) -> Int {
  return x * 2
}

fn pick(f: (fn(Int) -> Int) | Null) -> Int {
  if f == null {
    return -1
  }
  return f(5)
}

test "null function checks" {
  let f: (fn(Int) -> Int) | Null = double
  expect f != null
  expect (f == null) == false
  expect pick(f) == 10
  expect pick(null) == -1
  let g: fn() | Null = null
  expect g == null
  let h: fn() | Null = fn() {}
  expect h != null
}
"#,
    );

    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn double(x: Int) -> Int {
  return x * 2
}

fn main() {
  let a = double
  let b = double
  let x = a == b
  let xs = [a]
  let ys = [b]
  let c = xs == ys
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E354"), 2, "expected two E354: {}", txt);
}

#[test]
fn ordering_plus_and_e319_before_e354() {
    let work = work_dir("v1fn-ops");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"type S = { f: fn(Int) -> Int, n: Int }
type P = { n: Int }

fn f(a: fn(Int) -> Int, s: S, p: P) -> Null {
  let x = a < a
  let y = a + a
  let z = s < s
  let w = s + s
  let q = "x" + a
  let r = a == 1
  let t = s == p
  let u = 1 + a
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E317"), 6, "expected six E317: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E319"), 2, "expected two E319: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E354"), 0, "mismatch stays E319: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 8, "only E317/E319: {}", txt);
    assert!(
        txt.contains("\"message\":\"operator < cannot take fn(Int) -> Int\""),
        "bad E317 fn: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"operator + cannot take fn(Int) -> Int\""),
        "bad E317 plus: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"cannot compare fn(Int) -> Int with Int\""),
        "bad E319: {}",
        txt
    );

    test_ok(
        &work,
        "runtime.kriv",
        r#"type P = { n: Int, name: String }
type Q = { n: Int }

fn main() {
  let p = P { n: 1, name: "a" }
  let q = P { n: 1, name: "a" }
  let _ = p == q
  let _ = p != q
  let q1 = Q { n: 1 }
  let q2 = Q { n: 2 }
  let _ = q1 == q2
}

test "plain equality" {
  let a = P { n: 2, name: "x" }
  let b = P { n: 2, name: "x" }
  let c = P { n: 3, name: "x" }
  expect a == b
  expect a != c
  expect Q { n: 2 } != Q { n: 3 }
}
"#,
    );
}

// ---------------------------------------------------------------------------
// Library helpers (12 tests)
// ---------------------------------------------------------------------------

#[test]
fn sort_by_named_comparator_stable_in_place() {
    let work = work_dir("v1fn-sort-by-named");
    test_ok(
        &work,
        "app.kriv",
        r#"fn row_sum(row: [Int]) -> Int {
  return row.fold(0, fn(acc: Int, n: Int) -> Int {
    return acc + n
  })
}

fn compare_rows(a: [Int], b: [Int]) -> Int {
  return row_sum(a) - row_sum(b)
}

fn by_len(a: [Int], b: [Int]) -> Int {
  return a.len - b.len
}

fn rev_cmp(a: Int, b: Int) -> Int {
  return b - a
}

test "sort_by named" {
  let rows = [[3, 1], [2], [1, 1], [5]]
  let out = rows.sort_by(compare_rows)
  expect out == null
  expect rows == [[2], [1, 1], [3, 1], [5]]
  let ties = [[1, 2], [3], [4], [5, 6]]
  ties.sort_by(by_len)
  expect ties == [[3], [4], [1, 2], [5, 6]]
  let empty: [Int] = []
  empty.sort_by(rev_cmp)
  expect empty.len == 0
  let one = [7]
  one.sort_by(rev_cmp)
  expect one == [7]
  let nums = [3, 1, 2, 1]
  nums.sort_by(rev_cmp)
  expect nums == [3, 2, 1, 1]
}
"#,
    );
}

#[test]
fn sort_by_lambda_capture_and_argument_order() {
    let work = work_dir("v1fn-sort-by-lambda");
    test_ok(
        &work,
        "app.kriv",
        r#"type Task = { name: String, priority: Int }

fn main() {
  let tasks = [Task { name: "a", priority: 2 }, Task { name: "b", priority: 1 }]
  tasks.sort_by(fn(x: Task, y: Task) -> Int {
    return x.priority - y.priority
  })
}

test "sort_by capture" {
  let limit = 10
  let tasks = [
    Task { name: "a", priority: 2 },
    Task { name: "b", priority: 1 },
    Task { name: "c", priority: 2 },
  ]
  tasks.sort_by(fn(x: Task, y: Task) -> Int {
    let dx = x.priority - limit
    let dy = y.priority - limit
    return dx - dy
  })
  expect tasks == [
    Task { name: "b", priority: 1 },
    Task { name: "a", priority: 2 },
    Task { name: "c", priority: 2 },
  ]
  let seen: [[Int]] = []
  seen.push([1, 2])
  let pairs = [2, 1]
  pairs.sort_by(fn(a: Int, b: Int) -> Int {
    seen.push([a, b])
    return a - b
  })
  expect pairs == [1, 2]
  expect seen.len >= 1
}
"#,
    );
}

#[test]
fn sort_by_comparator_fail_propagates() {
    let work = work_dir("v1fn-sort-by-fail");
    test_ok(
        &work,
        "app.kriv",
        r#"fn main() {
  let xs = [3, 2, 1]
  xs.sort_by(fn(a: Int, b: Int) -> Int {
    if a == 3 {
      fail "boom"
    }
    return a - b
  })
}

test "sort_by fail" {
  let calls = 0
  let xs = [2, 1]
  let cmp = fn(a: Int, b: Int) -> Int {
    calls = calls + 1
    if calls == 1 {
      fail "bad compare"
    }
    return a - b
  }
  expect_fail xs.sort_by(cmp), "bad compare"
  let before = calls
  let _ = before
  let ys = [2, 1]
  let other = fn(a: Int, b: Int) -> Int {
    calls = calls + 100
    return a - b
  }
  ys.sort_by(other)
  expect ys == [1, 2]
  expect calls >= before + 100
}
"#,
    );
}

#[test]
fn sort_by_type_errors() {
    let work = work_dir("v1fn-sort-by-errors");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"type P = { n: Int }

fn needs_cmp(a: Int, b: Int) -> Int needs { console } {
  console.print("c")
  return a - b
}

fn f(xs: [Int], ys: [[Int]], ps: [P], p: P) -> Null {
  xs.sort_by(1)
  xs.sort_by(fn(a: Int, b: Int) -> Bool {
    return true
  })
  xs.sort_by(fn(a: Int) -> Int {
    return a
  })
  xs.sort_by(needs_cmp)
  xs.sort_by()
  xs.sort_by(fn(a: Int, b: Int) -> Int {
    return a
  }, 2)
  ys.sort()
  ps.sort()
  p.sort_by(fn(a: Int, b: Int) -> Int {
    return a
  })
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E323"), 4, "expected four E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E322"), 2, "expected two E322: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E332"), 2, "expected two E332: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E307"), 1, "expected one E307: {}", txt);
    assert!(
        txt.contains("\"message\":\"argument 1 of List.sort_by has type fn(Int, Int) -> Int, found Int\""),
        "bad non-function: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 1 of List.sort_by has type fn(Int, Int) -> Int, found fn(Int, Int) -> Bool\""),
        "bad result type: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"fn(Int, Int) -> Int needs { console }\""),
        "needs comparator found: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"List.sort_by takes 1 argument(s), found 0\""),
        "arity zero: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"List.sort_by takes 1 argument(s), found 2\""),
        "arity two: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"sort is not available on [[Int]]\""),
        "bad E332 list: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"sort is not available on [P]\""),
        "bad E332 struct: {}",
        txt
    );
    assert!(
        txt.contains("List.sort_by"),
        "E332 rule points to sort_by: {}",
        txt
    );
}

#[test]
fn map_named_and_lambda() {
    let work = work_dir("v1fn-map");
    test_ok(
        &work,
        "app.kriv",
        r#"fn double(x: Int) -> Int {
  return x * 2
}

fn to_text(x: Int) -> String {
  return "v" + str.from_int(x)
}

fn main() {
  let xs = [1, 2, 3]
  let _ = xs.map(double)
  let _: [String] = xs.map(to_text)
}

test "map" {
  let xs = [1, 2, 3]
  let doubled = xs.map(double)
  expect doubled == [2, 4, 6]
  expect xs == [1, 2, 3]
  expect doubled != xs
  let texts = xs.map(fn(x: Int) -> String {
    return "n" + str.from_int(x)
  })
  expect texts == ["n1", "n2", "n3"]
  let empty: [Int] = []
  let none: [String] = empty.map(fn(x: Int) -> String {
    return "x"
  })
  expect none.len == 0
  let words = ["a", "bb"]
  expect words.map(fn(w: String) -> Int {
    return w.len
  }) == [1, 2]
}
"#,
    );
}

#[test]
fn map_errors_and_callback_fail() {
    let work = work_dir("v1fn-map-errors");
    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn needs_cb(x: Int) -> Int needs { console } {
  console.print("c")
  return x
}

fn f(xs: [Int]) -> Null {
  xs.map(1)
  xs.map(fn(x: String) -> Int {
    return 1
  })
  xs.map(needs_cb)
  xs.map()
  let bad: [String] = xs.map(fn(x: Int) -> Int {
    return x
  })
  let missing: [Int] = xs.map(fn(x: Int) -> String {
    return "s"
  })
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E323"), 3, "expected three E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E322"), 1, "expected one E322: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E301"), 2, "expected two E301: {}", txt);
    assert!(
        txt.contains("\"message\":\"argument 1 of List.map has type fn(Int) -> U, found Int\""),
        "bad non-function map: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 1 of List.map has type fn(Int) -> U, found fn(String) -> Int\""),
        "bad parameter map: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"fn(Int) -> Int needs { console }\""),
        "needs map found: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"List.map takes 1 argument(s), found 0\""),
        "bad map arity: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"bad has type [String], found [Int]\""),
        "bad map E301: {}",
        txt
    );

    test_ok(
        &work,
        "fail.kriv",
        r#"fn main() {
  let _ = [1, 2].map(fn(x: Int) -> Int {
    return x
  })
}

test "map fail" {
  let seen = 0
  let mark = fn(x: Int) -> Int {
    seen = seen + x
    if x == 3 {
      fail "stop at three"
    }
    return x * 10
  }
  let xs = [1, 2, 3, 4]
  expect_fail xs.map(mark), "stop at three"
  expect seen == 6
  expect xs == [1, 2, 3, 4]
}
"#,
    );
}

#[test]
fn filter_order_and_errors() {
    let work = work_dir("v1fn-filter");
    test_ok(
        &work,
        "app.kriv",
        r#"fn is_even(x: Int) -> Bool {
  return x % 2 == 0
}

fn main() {
  let xs = [1, 2, 3]
  let _ = xs.filter(is_even)
}

test "filter" {
  let xs = [5, 2, 8, 1, 4]
  let evens = xs.filter(is_even)
  expect evens == [2, 8, 4]
  expect xs == [5, 2, 8, 1, 4]
  let limit = 3
  let small = xs.filter(fn(x: Int) -> Bool {
    return x < limit
  })
  expect small == [2, 1]
  let empty: [Int] = []
  let none: [Int] = empty.filter(is_even)
  expect none.len == 0
  let words = ["a", "bb", "ccc"]
  expect words.filter(fn(w: String) -> Bool {
    return w.len > 1
  }) == ["bb", "ccc"]
}
"#,
    );

    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn needs_pred(x: Int) -> Bool needs { console } {
  console.print("c")
  return true
}

fn f(xs: [Int]) -> Null {
  xs.filter(1)
  xs.filter(fn(x: Int) -> Int {
    return x
  })
  xs.filter(needs_pred)
  let bad: [Int] = xs.filter(fn(x: Int) -> Bool {
    return true
  })
  xs.filter()
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E323"), 3, "expected three E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E322"), 1, "expected one E322: {}", txt);
    assert!(
        txt.contains("\"message\":\"argument 1 of List.filter has type fn(Int) -> Bool, found Int\""),
        "bad filter non-function: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"fn(Int) -> Bool needs { console }\""),
        "needs filter found: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"List.filter takes 1 argument(s), found 0\""),
        "bad filter arity: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E301"), 0, "filter keeps element type: {}", txt);
}

#[test]
fn fold_order_empty_and_result_types() {
    let work = work_dir("v1fn-fold");
    test_ok(
        &work,
        "app.kriv",
        r#"type Sum = { total: Int }

fn add(acc: Int, x: Int) -> Int {
  return acc + x
}

fn push(acc: [Int], x: Int) -> [Int] {
  acc.push(x * 10)
  return acc
}

fn main() {
  let xs = [1, 2, 3]
  let _ = xs.fold(0, add)
}

test "fold" {
  let xs = [1, 2, 3, 4]
  expect xs.fold(0, add) == 10
  expect xs == [1, 2, 3, 4]
  let empty: [Int] = []
  let boom = fn(acc: Int, x: Int) -> Int {
    fail "never"
  }
  expect empty.fold(42, boom) == 42
  let order = [1, 2, 3]
  let text = order.fold("", fn(acc: String, x: Int) -> String {
    return acc + str.from_int(x)
  })
  expect text == "123"
  let start: [Int] = []
  let lists = xs.fold(start, fn(acc: [Int], x: Int) -> [Int] {
    acc.push(x)
    return acc
  })
  expect lists == [1, 2, 3, 4]
  let start2: [Int] = []
  let copied = [9, 8].fold(start2, fn(acc: [Int], x: Int) -> [Int] {
    acc.push(x)
    return acc
  })
  expect copied == [9, 8]
  let rows: [[Int]] = [[1, 2], [3], []]
  let sums = rows.fold(Sum { total: 0 }, fn(acc: Sum, row: [Int]) -> Sum {
    let s = row.fold(0, add)
    return Sum { total: acc.total + s }
  })
  expect sums == Sum { total: 6 }
  let trace = [1, 2].fold(1, fn(acc: Int, x: Int) -> Int {
    return acc * 10 + x
  })
  expect trace == 112
  let _ = push
}
"#,
    );
}

#[test]
fn fold_errors() {
    let work = work_dir("v1fn-fold-errors");
    let txt = check_err(
        &work,
        "errs.kriv",
        r#"fn f(xs: [Int]) -> Null {
  xs.fold([], fn(a: [Int], b: Int) -> [Int] {
    return a
  })
  xs.fold("a", fn(a: Int, b: Int) -> Int {
    return a
  })
  xs.fold(0, fn(a: String, b: Int) -> String {
    return a
  })
  xs.fold(0)
  xs.fold(0, 1)
  xs.fold(0, fn(a: Int, b: Int) -> Int {
    return a
  }, 3)
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E328"), 1, "expected E328 for [] init: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E322"), 2, "expected two E322: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 4, "expected four E323: {}", txt);
    assert!(
        txt.contains("\"message\":\"cannot infer type; add a type annotation\""),
        "bad E328 message: {}",
        txt
    );
    assert!(
        txt.contains("\"needed\":\"fn(Int, Int) -> Int\""),
        "fold callback mismatch needed: {}",
        txt
    );
    assert!(
        txt.contains("\"needed\":\"fn(String, Int) -> String\""),
        "wrong init type needed: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 2 of List.fold has type fn(Int, Int) -> Int, found fn(String, Int) -> String\""),
        "bad fold mismatch: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"argument 2 of List.fold has type fn(Int, Int) -> Int, found Int\""),
        "bad non-function fold callback: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"List.fold takes 2 argument(s), found 1\""),
        "fold arity one: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"List.fold takes 2 argument(s), found 3\""),
        "fold arity three: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"Int\"") && txt.contains("\"needed\":\"fn(Int, Int) -> Int\""),
        "non-function fold callback: {}",
        txt
    );
}

#[test]
fn helpers_reject_needs_callbacks() {
    let work = work_dir("v1fn-helper-needs");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn need_sort(a: Int, b: Int) -> Int needs { console } {
  console.print("s")
  return a - b
}

fn need_map(x: Int) -> Int needs { console } {
  console.print("m")
  return x
}

fn need_filter(x: Int) -> Bool needs { console } {
  console.print("f")
  return true
}

fn need_fold(acc: Int, x: Int) -> Int needs { console } {
  console.print("d")
  return acc + x
}

fn show(n: Int) -> Int needs { console } {
  console.print(str.from_int(n))
  return n
}

fn run(xs: [Int], g: fn(Int) -> Int needs { console }) -> Null {
  xs.sort_by(need_sort)
  xs.map(need_map)
  xs.filter(need_filter)
  xs.fold(0, need_fold)
  xs.map(g)
  xs.map(show)
  let h = fn(x: Int) -> Int {
    return show(x)
  }
  let _ = h
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E323"), 6, "expected six E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E204"), 0, "uncalled lambda adds no need: {}", txt);
    for needle in [
        "argument 1 of List.sort_by has type fn(Int, Int) -> Int, found fn(Int, Int) -> Int needs { console }",
        "argument 1 of List.map has type fn(Int) -> U, found fn(Int) -> Int needs { console }",
        "argument 1 of List.filter has type fn(Int) -> Bool, found fn(Int) -> Bool needs { console }",
        "argument 2 of List.fold has type fn(Int, Int) -> Int, found fn(Int, Int) -> Int needs { console }",
    ] {
        assert!(txt.contains(needle), "missing helper needs message {needle:?}: {}", txt);
    }
    assert!(
        txt.contains("\"found\":\"fn(Int) -> Int needs { console }\""),
        "found type shows needs: {}",
        txt
    );
}

#[test]
fn helpers_evaluate_receiver_and_args_once_with_side_effects() {
    let work = work_dir("v1fn-helpers-order");
    test_ok(
        &work,
        "app.kriv",
        r#"fn main() {
  let xs = [1, 2]
  let _ = xs.map(fn(x: Int) -> Int {
    return x
  })
}

fn get_list(log: [Int], xs: [Int]) -> [Int] {
  log.push(1)
  return xs
}

fn get_limit(log: [Int], n: Int) -> Int {
  log.push(2)
  return n
}

test "evaluation order" {
  let log: [Int] = []
  let seen: [Int] = []
  let xs = [3, 1, 2]
  let limit = 10
  let out = get_list(log, xs).map(fn(x: Int) -> Int {
    seen.push(x)
    return x + limit
  })
  expect out == [13, 11, 12]
  expect seen == [3, 1, 2]
  expect log == [1]
  expect xs == [3, 1, 2]

  let log2: [Int] = []
  let parts = get_list(log2, [4, 5, 1]).filter(fn(x: Int) -> Bool {
    seen.push(x)
    return x < get_limit(log2, 5)
  })
  expect parts == [4, 1]
  expect log2[0] == 1
  expect seen == [3, 1, 2, 4, 5, 1]
  expect log2.len >= 4
  expect log2[1] == 2

  let log3: [Int] = []
  let total = get_list(log3, [1, 2, 3]).fold(get_limit(log3, 0), fn(acc: Int, x: Int) -> Int {
    seen.push(x)
    return acc + x
  })
  expect total == 6
  expect seen == [3, 1, 2, 4, 5, 1, 1, 2, 3]
  expect log3 == [1, 2]
}
"#,
    );
}

#[test]
fn callback_failure_keeps_earlier_side_effects() {
    let work = work_dir("v1fn-callback-fail");
    test_ok(
        &work,
        "app.kriv",
        r#"fn main() {
  let _ = [1, 2].map(fn(x: Int) -> Int {
    return x
  })
}

test "callback failure keeps effects" {
  let log: [Int] = []
  let f = fn(x: Int) -> Int {
    log.push(x)
    if x == 3 {
      fail "three"
    }
    return x
  }
  let xs = [1, 2, 3, 4]
  expect_fail xs.map(f), "three"
  expect log == [1, 2, 3]
  expect_fail xs.filter(fn(x: Int) -> Bool {
    log.push(x)
    if x == 2 {
      fail "two"
    }
    return true
  }), "two"
  expect log == [1, 2, 3, 1, 2]
  expect_fail xs.fold(0, fn(acc: Int, x: Int) -> Int {
    log.push(x)
    if x == 4 {
      fail "four"
    }
    return acc + x
  }), "four"
  expect log == [1, 2, 3, 1, 2, 1, 2, 3, 4]
  let cmp_log: [Int] = []
  expect_fail [2, 1].sort_by(fn(a: Int, b: Int) -> Int {
    cmp_log.push(a)
    fail "cmp"
  }), "cmp"
  expect cmp_log.len >= 1
}
"#,
    );
}

// ---------------------------------------------------------------------------
// Example and task validation (2 tests)
// ---------------------------------------------------------------------------

#[test]
fn example_tests_and_format_roundtrip() {
    let work = work_dir("v1fn-example");
    let src = repo_root().join("examples/v1-functions");
    for name in ["ops.kriv", "app.kriv"] {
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
    let out = run_v1(&["test", "app.kriv"], &work);
    let txt = stdout(&out);
    assert!(
        out.status.success(),
        "example tests failed: {}{}",
        txt,
        stderr(&out)
    );
    assert!(txt.contains("3 test(s): 3 passed, 0 failed"), "bad report: {}", txt);
    assert!(txt.contains("PASS  function values and closures"), "missing test 1: {}", txt);
    assert!(txt.contains("PASS  types, helpers, and sorting"), "missing test 2: {}", txt);
    assert!(txt.contains("PASS  needs and lambdas"), "missing test 3: {}", txt);
}

#[test]
fn syntax_is_v1_only_and_v0_stays_frozen() {
    let work = work_dir("v1fn-v0-frozen");
    let source = r#"fn dbl(x: Int) -> Int {
  return x * 2
}

fn apply(f: fn(Int) -> Int, x: Int) -> Int {
  return f(x)
}

test "t" {
  expect apply(dbl, 2) == 4
  expect apply(fn(x: Int) -> Int {
    return x + 1
  }, 2) == 3
}
"#;
    fs::write(work.join("app.kriv"), source).unwrap();
    let v1_out = run_v1(&["check", "--json", "app.kriv"], &work);
    assert!(
        v1_out.status.success(),
        "v1 must accept function values: {}{}",
        stdout(&v1_out),
        stderr(&v1_out)
    );
    assert_eq!(stdout(&v1_out).trim(), "[]");
    let v0_out = Command::new(env!("CARGO_BIN_EXE_kriv"))
        .args(["check", "--json", "app.kriv"])
        .current_dir(&work)
        .output()
        .expect("run kriv");
    assert_eq!(v0_out.status.code(), Some(1), "v0 must still reject function types");
    let v0_txt = stdout(&v0_out);
    assert!(
        v0_txt.contains("KRV-E007") || v0_txt.contains("KRV-E110"),
        "v0 must reject function types with a syntax or type error: {}",
        v0_txt
    );
    assert!(!v0_txt.contains("KRV-E353"), "v0 must not know E353: {}", v0_txt);
}
