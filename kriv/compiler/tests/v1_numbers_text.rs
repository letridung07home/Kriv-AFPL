//! v1 Phase 1 tests for growth set 4: numbers (`Float`, math helpers, text
//! helpers, `Json.Float`, `[Float]` sort). The default `kriv` binary keeps v0
//! rules.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn v1() -> &'static str {
    env!("CARGO_BIN_EXE_kriv-v1")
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
    Command::new(env!("CARGO_BIN_EXE_kriv"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("run v0 compiler")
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

fn test_fail(work: &Path, name: &str, text: &str) -> String {
    fs::write(work.join(name), text).unwrap();
    let out = run_v1(&["test", name], work);
    assert_eq!(
        out.status.code(),
        Some(1),
        "expected v1 test failure for {}: {}{}",
        name,
        stdout(&out),
        stderr(&out)
    );
    stdout(&out)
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
// Lexer, literals, formatter, and spec baseline (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn float_literal_forms_ranges_and_malformed() {
    let work = work_dir("g4-literal-forms");
    let ok = r#"fn main() {
  let _ = 1.5
}

test "literal forms" {
  expect 1.5 == 1.5
  expect 1e3 == 1000.0
  expect 1E3 == 1000.0
  expect 1.5e-2 == 0.015
  expect 0.0 == 0.0
  expect 1e-400 == 0.0
  expect 1e+3 == 1000.0
  let n = 0
  for i in 0..2 {
    n = n + i
  }
  expect n == 1
}
"#;
    test_ok(&work, "ok.kriv", ok);
    for (name, src) in [
        ("dot.kriv", "fn main() {\n  let a = 1.\n}\n"),
        ("lead.kriv", "fn main() {\n  let a = .5\n}\n"),
        ("exp.kriv", "fn main() {\n  let a = 1e\n}\n"),
        ("expsign.kriv", "fn main() {\n  let a = 1e+\n}\n"),
    ] {
        let txt = check_err(&work, name, src);
        assert!(txt.contains("KRV-E007"), "{} must be a syntax error: {}", name, txt);
        assert!(!txt.contains("KRV-E362"), "{} must not be E362: {}", name, txt);
    }
}

#[test]
fn out_of_range_literal_e362_exact() {
    let work = work_dir("g4-e362");
    let src = "fn main() {\n  let a = 1e400\n}\n";
    let txt = check_err_exact(&work, "e362.kriv", src, "KRV-E362");
    let expected = r#"[{"code":"KRV-E362","file":"e362.kriv","line":2,"column":11,"state":"no-fix","message":"number literal out of range","found":"1e400","needed":"a finite Float literal"}]"#;
    assert_eq!(txt.trim(), expected, "exact KRV-E362 error set");
    assert!(!txt.contains("\"fix\""), "E362 has no fix: {}", txt);
    let two = "fn main() {\n  let a = 1e400\n  let b: Float = 2.5e500\n}\n";
    let txt = check_err(&work, "two.kriv", two);
    assert_eq!(code_count(&txt, "KRV-E362"), 2, "two out-of-range literals: {}", txt);
    assert_eq!(err_total(&txt), 2, "only E362: {}", txt);
    let typed = r#"fn take_int(n: Int) -> Int {
  return n
}

fn main() {
  let a: Int = 1e400
  let xs: [Int] = [1e400]
  let b = 1e400 < 2
  let c = take_int(1e400)
  let d = 1e400 + 1
  let e = -1e400
  for i in 0..1e400 {
    let _ = i
  }
  let _ = a
  let _ = xs
  let _ = b
  let _ = c
  let _ = d
  let _ = e
}
"#;
    let txt = check_err(&work, "typed.kriv", typed);
    assert_eq!(code_count(&txt, "KRV-E362"), 7, "one E362 per bad literal: {}", txt);
    assert_eq!(err_total(&txt), 7, "bad Float literals must not cascade: {}", txt);
    let pat = r#"fn f(x: Int) -> Int {
  return match x {
    1e400 => 1,
    _ => 2,
  }
}
"#;
    let txt = check_err(&work, "pat.kriv", pat);
    assert_eq!(code_count(&txt, "KRV-E362"), 1, "pattern literal E362: {}", txt);
    assert_eq!(err_total(&txt), 1, "bad pattern literal must not cascade: {}", txt);
    let neg_pat = r#"fn f(x: Float) -> Int {
  return match x {
    -1e400 => 1,
    _ => 2,
  }
}
"#;
    let txt = check_err(&work, "negpat.kriv", neg_pat);
    assert_eq!(code_count(&txt, "KRV-E362"), 1, "negated pattern literal E362: {}", txt);
    assert_eq!(err_total(&txt), 1, "bad negated pattern literal must not cascade: {}", txt);
}

#[test]
fn negative_zero_and_unary_minus() {
    let work = work_dir("g4-neg");
    let src = r#"fn main() {
  let _ = -0.0
}

test "neg" {
  expect -0.0 == 0.0
  expect str.from_float(-0.0) == "-0.0"
  expect str.from_float(0.0) == "0.0"
  expect -1.5 == 0.0 - 1.5
  expect str.from_float(-1.5) == "-1.5"
}
"#;
    test_ok(&work, "neg.kriv", src);
    let messy = "fn main() {\n  let a = -0.0\n  let b = -1.5\n}\n";
    let formatted = fmt_canonical(&work, "fmt.kriv", messy);
    assert!(formatted.contains("let a = -0.0"), "unary minus zero stays: {}", formatted);
    assert!(formatted.contains("let b = -1.5"), "unary minus float stays: {}", formatted);
}

#[test]
fn float_formatter_canonical_and_idempotent() {
    let work = work_dir("g4-float-fmt");
    let messy = r#"fn main() {
  let a = 1.50
  let b = 1e3
  let c = 1e20
  let d = -0.0
  let e = 1.5e-2
  let f = 1E3
  match a {
    1.50 => {},
    1e20 => {},
    -0.0 => {},
    _ => {},
  }
}
"#;
    let formatted = fmt_canonical(&work, "fmt.kriv", messy);
    assert!(formatted.contains("let a = 1.5"), "1.50 -> 1.5: {}", formatted);
    assert!(formatted.contains("let b = 1000.0"), "1e3 -> 1000.0: {}", formatted);
    assert!(formatted.contains("let c = 1.0e+20"), "1e20 -> 1.0e+20: {}", formatted);
    assert!(formatted.contains("let d = -0.0"), "-0.0 canonical: {}", formatted);
    assert!(formatted.contains("let e = 0.015"), "1.5e-2 -> 0.015: {}", formatted);
    assert!(formatted.contains("let f = 1000.0"), "1E3 -> 1000.0: {}", formatted);
    assert!(formatted.contains("    1.5 => {"), "pattern 1.50 -> 1.5: {}", formatted);
    assert!(formatted.contains("    1.0e+20 => {"), "pattern 1e20 canonical: {}", formatted);
    assert!(formatted.contains("    -0.0 => {"), "pattern -0.0 canonical: {}", formatted);
    assert!(!formatted.contains("1.50") && !formatted.contains("1e20") && !formatted.contains("1E3"), "no raw literals left");
}

#[test]
fn float_literal_patterns_match_numeric() {
    let work = work_dir("g4-patterns");
    let src = r#"fn classify(x: Float) -> String {
  return match x {
    1.5 => "a",
    -0.0 => "zero",
    -2.0 => "neg",
    1e20 => "big",
    _ => "other",
  }
}

test "patterns" {
  expect classify(1.5) == "a"
  expect classify(0.0) == "zero"
  expect classify(-0.0) == "zero"
  expect classify(-2.0) == "neg"
  expect classify(1e20) == "big"
  expect classify(2.5) == "other"
}
"#;
    test_ok(&work, "pat.kriv", src);
}

#[test]
fn v1_reference_float_json_math_baseline() {
    let work = work_dir("g4-reference");
    let out = run_v1(&["spec"], &work);
    assert!(out.status.success(), "kriv-v1 spec failed: {}", stderr(&out));
    let txt = stdout(&out);
    for line in [
        "Float literals: digits, optional `.` fraction, optional `e`/`E` exponent, at least one (`1.5`, `1e3`; no `1.`/`.5`); non-finite KRV-E362.",
        "`Float` (finite IEEE binary64; no NaN/Infinity; `/0` KRV-R002; overflow KRV-R010)",
        "`Json = Null | Bool(Bool) | Int(Int) | Float(Float) | Str(String) | Arr([Json]) | Obj(Map<Json>)`",
        "`< <= > >=` take two Ints, two Floats, or two Strings",
        "Float `==` is numeric and renders via `str.from_float`",
        "stdlib namespaces `console fs http json math net random str time fake`",
        "Float literals/patterns print canonically as `str.from_float`",
        "Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `try` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail`",
    ] {
        assert!(txt.contains(line), "v1 spec missing: {}", line);
    }
    assert!(!txt.contains("Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in` `break` `continue` `return` `fail` `try` `match` `true` `false` `null` `and` `or` `not` `expect` `expect_fail` `Float`"), "Float must not be a keyword");
    assert!(!txt.contains("`NaN` is a keyword") && !txt.contains("`Infinity` is a keyword"), "no NaN or Infinity keywords");
}

#[test]
fn v1_catalog_and_stdlib_baseline() {
    let work = work_dir("g4-catalog-baseline");
    let out = run_v1(&["spec"], &work);
    assert!(out.status.success(), "kriv-v1 spec failed: {}", stderr(&out));
    let txt = stdout(&out);
    for line in [
        "- `KRV-E362` no-fix — `number literal out of range`",
        "- `KRV-R010` no-fix — `number out of range`",
        "- `KRV-E362` — Float is finite IEEE 754 binary64, so a literal that rounds to a non-finite value is not valid; use a smaller literal.",
        "- `str.from_float(x: Float) -> String` — canonical finite decimal text",
        "- `str.parse_float(s: String) -> Float | Null` — optional leading `-`",
        "- `str.from_code_point(code: Int) -> String` — one-scalar String for Unicode scalar value",
        "- `math.abs(x: Float) -> Float` — absolute value.",
        "- `math.pow(x: Float, y: Float) -> Float` — `x` raised to `y`; domain error: KRV-R004; overflow: KRV-R010.",
        "- `math.to_int(x: Float) -> Int` — truncate toward zero; out of Int range: KRV-R010.",
        "- `String.is_digit() -> Bool` — true when `s` is one ASCII digit `0`-`9`.",
        "- `String.is_space() -> Bool` — true when `s` is one ASCII whitespace scalar (U+0009 to U+000D, U+0020).",
        "- `String.code_point(i: Int) -> Int` — Unicode scalar value at scalar index `i`; out of range: KRV-R003.",
        "- `List.sort()` — in place, stable, ascending (Int and Float numeric, String by scalar order). Only `[Int]`, `[Float]`, and `[String]`; other element types: KRV-E332.",
    ] {
        assert!(txt.contains(line), "v1 spec missing: {}", line);
    }
    let stdlib = read_repo("spec/v1/stdlib.md");
    let sigs = stdlib.lines().filter(|l| l.starts_with("- `")).count();
    assert_eq!(sigs, 78, "v1 stdlib signature lines");
    let counts = read_repo("spec/v1/counts.md");
    for row in [
        "| Error codes | 105 |",
        "| Compile codes | 89 (17 `fix`, 72 `no-fix` with reasons) |",
        "| Runtime codes | 10 |",
        "| Stdlib signatures | 78 |",
        "| Reference characters | 10,023 |",
        "| Reference words | 1,536 |",
        "| CI token gate | `ceil(chars / 3.4)` = 2,948 (budget 2,950) |",
        "| Measured `cl100k_base` tokens | 2,932 |",
        "| Measured `o200k_base` tokens | 2,942 |",
    ] {
        assert!(counts.contains(row), "v1 counts ledger missing: {}", row);
    }
    let tokens = read_repo("spec/v1/reference-tokens.json");
    assert!(tokens.contains("\"cl100k_base\": 2932"), "cl100k_base measurement: {}", tokens);
    assert!(tokens.contains("\"o200k_base\": 2942"), "o200k_base measurement: {}", tokens);
}

#[test]
fn v0_still_rejects_float_and_unchanged() {
    let work = work_dir("g4-v0-frozen");
    let cases: &[(&str, &str)] = &[
        ("v0-type.kriv", "fn main() {\n  let x: Float = 1\n}\n"),
        ("v0-lit.kriv", "fn main() {\n  let x = 1.5\n}\n"),
        ("v0-math.kriv", "fn main() {\n  let x = math.abs(1.0)\n}\n"),
        ("v0-class.kriv", "fn main() {\n  let x = \"a\".is_digit()\n}\n"),
        ("v0-json.kriv", "fn main() {\n  let x = Json.Float(1)\n}\n"),
        ("v0-sort.kriv", "fn main() {\n  let xs: [Bool] = [true]\n  xs.sort()\n}\n"),
    ];
    for (name, src) in cases {
        fs::write(work.join(name), src).unwrap();
        let out = run_v0(&["check", "--json", name], &work);
        assert_eq!(out.status.code(), Some(1), "v0 must reject {}", name);
        let txt = stdout(&out);
        for code in ["KRV-E362", "KRV-R010"] {
            assert!(!txt.contains(code), "v0 must not know {}: {}", code, txt);
        }
    }
    let txt = {
        fs::write(work.join("v0-sort2.kriv"), "fn main() {\n  let xs: [Bool] = [true]\n  xs.sort()\n}\n").unwrap();
        let out = run_v0(&["check", "--json", "v0-sort2.kriv"], &work);
        stdout(&out)
    };
    assert!(txt.contains("`[Int]` or `[String]`"), "v0 sort needed text stays old: {}", txt);
    assert!(!txt.contains("[Float]"), "v0 sort must not mention Float: {}", txt);
    let out = run_v0(&["spec"], &work);
    assert!(out.status.success(), "v0 spec failed: {}", stderr(&out));
    let v0txt = stdout(&out);
    for absent in ["KRV-E362", "KRV-R010", "Json.Float", "| Float(Float)", "str.from_float", "math.abs", "String.is_digit", "String.code_point"] {
        assert!(!v0txt.contains(absent), "v0 spec must not include {}", absent);
    }
    let v0_stdlib = read_repo("spec/stdlib.md");
    let sigs = v0_stdlib.lines().filter(|l| l.starts_with("- `")).count();
    assert_eq!(sigs, 54, "frozen v0 stdlib signature lines");
    let v0_runtime = r#"fn main() {
  let _ = json.parse("1")
}

test "v0 json layout" {
  let p = json.parse("{\"a\":1,\"b\":[true,null,\"x\"]}")
  if p == null { fail "null" }
  expect json.stringify(p, 0) == "{\"a\":1,\"b\":[true,null,\"x\"]}"
  let s = Json.Str("hi")
  let got = ""
  match s {
    Json.Null => { got = "null" },
    Json.Bool(b) => { got = "bool" },
    Json.Int(n) => { got = "int" },
    Json.Str(t) => { got = t },
    Json.Arr(a) => { got = "arr" },
    Json.Obj(o) => { got = "obj" },
  }
  expect got == "hi"
  let a = Json.Arr([Json.Int(1), Json.Str("x")])
  expect json.stringify(a, 0) == "[1,\"x\"]"
  let o = Json.Obj({"k": Json.Int(1)})
  expect json.stringify(o, 0) == "{\"k\":1}"
}
"#;
    fs::write(work.join("v0rt.kriv"), v0_runtime).unwrap();
    let out = run_v0(&["test", "v0rt.kriv"], &work);
    assert!(out.status.success(), "v0 Json runtime layout changed: {}{}", stdout(&out), stderr(&out));
    assert!(stdout(&out).contains("0 failed"), "v0 runtime test report: {}", stdout(&out));
}

// ---------------------------------------------------------------------------
// Numeric typing and errors (10 tests)
// ---------------------------------------------------------------------------

#[test]
fn int_and_float_are_distinct() {
    let work = work_dir("g4-distinct");
    let src = r#"fn take_int(n: Int) -> Int {
  return n
}

fn take_float(x: Float) -> Float {
  return x
}

fn main() {
  let x: Float = 1
  let n: Int = 1.5
  let a = 1 == 1.5
  let b = 1.5 == 1
  let c = take_int(1.5)
  let d = take_float(1)
  let _ = a
  let _ = b
  let _ = c
  let _ = d
}
"#;
    let txt = check_err(&work, "distinct.kriv", src);
    assert_eq!(err_total(&txt), 6, "six distinct-type errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E301"), 2, "two E301: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E319"), 2, "two E319: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 2, "two E323: {}", txt);
    assert!(txt.contains("\"message\":\"x has type Float, found Int\""), "x E301: {}", txt);
    assert!(txt.contains("\"message\":\"n has type Int, found Float\""), "n E301: {}", txt);
    assert!(txt.contains("\"message\":\"cannot compare Int with Float\""), "Int == Float E319: {}", txt);
    assert!(txt.contains("\"message\":\"cannot compare Float with Int\""), "Float == Int E319: {}", txt);
    assert!(txt.contains("\"message\":\"argument 1 of take_int has type Int, found Float\""), "take_int E323: {}", txt);
    assert!(txt.contains("\"message\":\"argument 1 of take_float has type Float, found Int\""), "take_float E323: {}", txt);
    assert!(!txt.contains("\"fix\""), "no implicit conversion fix: {}", txt);
}

#[test]
fn mixed_add_sub_mul_div_e317() {
    let work = work_dir("g4-mixed-ops");
    let src = r#"fn main() {
  let a = 1 + 1.5
  let b = 1.5 + 1
  let c = 1 - 1.5
  let d = 1.5 - 1
  let e = 2 * 1.5
  let f = 1.5 * 2
  let g = 1.5 / 2
  let h = 2 / 1.5
  let i = 1 < 1.5
  let j = 1.5 <= 2
  let k = 1.5 > 1
  let l = 1 >= 1.5
  let _ = a
  let _ = b
  let _ = c
  let _ = d
  let _ = e
  let _ = f
  let _ = g
  let _ = h
  let _ = i
  let _ = j
  let _ = k
  let _ = l
}
"#;
    let txt = check_err(&work, "mixed.kriv", src);
    assert_eq!(err_total(&txt), 12, "twelve mixed E317 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 12, "only E317: {}", txt);
    let all_needed = "\"needed\":\"two Ints, two Floats, or two Strings\"";
    let arith_needed = "\"needed\":\"two Ints or two Floats\"";
    for msg in [
        "operator + cannot take Float",
        "operator + cannot take Int",
        "operator - cannot take Float",
        "operator - cannot take Int",
        "operator * cannot take Float",
        "operator * cannot take Int",
        "operator / cannot take Int",
    ] {
        assert!(txt.contains(&format!("\"message\":\"{}\"", msg)), "missing {}: {}", msg, txt);
    }
    for msg in [
        "operator < cannot take Float",
        "operator <= cannot take Int",
        "operator > cannot take Int",
        "operator >= cannot take Float",
    ] {
        assert!(txt.contains(&format!("\"message\":\"{}\"", msg)), "missing {}: {}", msg, txt);
    }
    assert!(txt.contains(&format!("\"found\":\"Float\",\"needed\":\"two Ints, two Floats, or two Strings\"")), "add/compare needed: {}", txt);
    assert!(txt.contains(all_needed), "mixed +/compare needed text: {}", txt);
    assert!(txt.contains(arith_needed), "mixed -/*// needed text: {}", txt);
}

#[test]
fn float_mod_e317() {
    let work = work_dir("g4-mod");
    let src = r#"fn main() {
  let a = 5.5 % 2
  let b = 5 % 2.0
  let c = 5.5 % 2.0
  let _ = a
  let _ = b
  let _ = c
}
"#;
    let txt = check_err(&work, "mod.kriv", src);
    assert_eq!(err_total(&txt), 4, "four operand E317 for Float %: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 4, "only E317: {}", txt);
    assert_eq!(
        txt.matches("\"message\":\"operator % cannot take Float\"").count(),
        4,
        "Float % messages: {}",
        txt
    );
    assert_eq!(txt.matches("\"needed\":\"two Ints\"").count(), 4, "Float % needed: {}", txt);
}

#[test]
fn unary_minus_float_ok_string_e317() {
    let work = work_dir("g4-unary");
    let src = r#"fn main() {
  let _ = -1.5
}

test "unary" {
  expect -1 == 0 - 1
  expect -1.5 == 0.0 - 1.5
  expect str.from_float(-(-0.0)) == "0.0"
}
"#;
    test_ok(&work, "unary.kriv", src);
    let bad = "fn main() {\n  let a = -\"x\"\n}\n";
    let txt = check_err_exact(&work, "bad.kriv", bad, "KRV-E317");
    assert!(txt.contains("\"message\":\"operator - cannot take String\""), "E317 message: {}", txt);
    assert!(txt.contains("\"found\":\"String\""), "E317 found: {}", txt);
    assert!(txt.contains("\"needed\":\"Int or Float\""), "E317 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E317 state: {}", txt);
}

#[test]
fn float_range_and_index_errors() {
    let work = work_dir("g4-range-index");
    let src = r#"fn main() {
  let xs: [String] = ["a"]
  let a = xs[1.5]
  let b = "abc"[1.0]
  for i in 0.0..2.0 {
    let _ = i
  }
  let _ = a
  let _ = b
}
"#;
    let txt = check_err(&work, "ri.kriv", src);
    assert_eq!(err_total(&txt), 4, "two E320 and two range E317: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E320"), 2, "two index E320: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 2, "two range E317: {}", txt);
    assert_eq!(
        txt.matches("\"message\":\"index must be Int, found Float\"").count(),
        2,
        "E320 messages: {}",
        txt
    );
    assert_eq!(
        txt.matches("\"message\":\"operator .. cannot take Float\"").count(),
        2,
        "range E317 messages: {}",
        txt
    );
    assert_eq!(txt.matches("\"needed\":\"Int\"").count(), 4, "all needed Int: {}", txt);
    let ok = r#"fn main() {
  let xs: [Float] = [1.5]
  let _ = xs[0]
}

test "index ok" {
  let xs: [Float] = [1.5, 2.5]
  expect xs[0] == 1.5
  let s = "aé"
  expect s[1] == "é"
}
"#;
    test_ok(&work, "ok.kriv", ok);
}

#[test]
fn string_plus_int_stays_e318_float_is_e317() {
    let work = work_dir("g4-e318");
    let src = "fn main() {\n  let a = \"a\" + 1\n}\n";
    let txt = check_err_exact(&work, "e318.kriv", src, "KRV-E318");
    let expected = r#"[{"code":"KRV-E318","file":"e318.kriv","line":2,"column":11,"state":"fix","message":"+ needs two Ints or two Strings; wrap the Int operand with str.from_int","found":"\"a\" + 1","needed":"\"a\" + str.from_int(1)","fix":[{"file":"e318.kriv","line":2,"column":11,"old":"\"a\" + 1","new":"\"a\" + str.from_int(1)"}]}]"#;
    assert_eq!(txt.trim(), expected, "exact KRV-E318 error and fix patch");
    let out = run_v1(&["fix", "--json", "e318.kriv"], &work);
    assert!(out.status.success(), "fix E318 failed: {}{}", stdout(&out), stderr(&out));
    let fixed = fs::read_to_string(work.join("e318.kriv")).unwrap();
    assert_eq!(fixed, "fn main() {\n  let a = \"a\" + str.from_int(1)\n}\n");
    check_clean(&work, "e318.kriv");

    let src = "fn main() {\n  let a = \"a\" + 1.5\n  let b = 1.5 + \"a\"\n}\n";
    let txt = check_err(&work, "float.kriv", src);
    assert_eq!(err_total(&txt), 2, "two Float/String E317: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E318"), 0, "no E318 for Float: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 2, "two E317: {}", txt);
    assert!(txt.contains("\"message\":\"operator + cannot take Float\""), "String + Float found Float: {}", txt);
    assert!(txt.contains("\"message\":\"operator + cannot take String\""), "Float + String found String: {}", txt);
}

#[test]
fn float_in_all_type_positions() {
    let work = work_dir("g4-positions");
    let src = r#"interface HasScore { score: Float }
type Measure = { score: Float, label: String }
type Alias = Float
type MaybeF = Some(Float) | None
type Box<T> = { value: T }
type FnF = fn(Float) -> Float

fn show<T: HasScore>(x: T) -> Float {
  return x.score
}

fn bump(x: Float) -> Float {
  return x + 1.0
}

fn apply(f: fn(Float) -> Float, x: Float) -> Float {
  return f(x)
}

fn pick(m: MaybeF) -> Float {
  return match m {
    MaybeF.Some(x) => x,
    MaybeF.None => 0.0,
  }
}

test "positions" {
  let m = Measure { score: 1.5, label: "a" }
  let a: Alias = 2.5
  let xs: [Float] = [m.score, a, -1.5]
  let mp: Map<Float> = {"k": 1.5}
  let b: Box<Float> = Box<Float> { value: 4.5 }
  let n: Float | Null = null
  expect n == null
  let f: FnF = bump
  expect apply(f, 1.5) == 2.5
  expect show(m) == 1.5
  expect pick(MaybeF.Some(3.5)) == 3.5
  expect pick(MaybeF.None) == 0.0
  expect xs[2] == -1.5
  let v = mp.get("k")
  if v == null { fail "missing" }
  expect v == 1.5
  expect b.value == 4.5
}
"#;
    check_ok(&work, "positions.kriv", src);
    test_ok(&work, "positions.kriv", src);
}

#[test]
fn float_literal_pattern_exhaustiveness() {
    let work = work_dir("g4-pat-exhaust");
    let src = r#"fn f(x: Float) -> Int {
  return match x {
    1.5 => 1,
    2.5 => 2,
  }
}
"#;
    let txt = check_err_exact(&work, "ex.kriv", src, "KRV-E313");
    assert!(txt.contains("\"message\":\"match is not exhaustive; missing `_`\""), "E313 message: {}", txt);
    assert!(txt.contains("\"found\":\"match without `_`\""), "E313 found: {}", txt);
    assert!(txt.contains("\"needed\":\"a catch-all arm `_`\""), "E313 needed: {}", txt);
    let bad = r#"fn main() {
  let x = 1
  let y = match x {
    1.5 => 1,
    _ => 2,
  }
  let _ = y
}
"#;
    let txt = check_err_exact(&work, "bad.kriv", bad, "KRV-E315");
    assert!(txt.contains("\"message\":\"pattern does not match type Int\""), "E315 message: {}", txt);
    assert!(txt.contains("\"found\":\"1.5\""), "E315 found: {}", txt);
    assert!(txt.contains("\"needed\":\"Int\""), "E315 needed: {}", txt);
    let ok = r#"fn f(x: Float | Null) -> Int {
  return match x {
    1.5 => 1,
    null => 0,
    _ => 2,
  }
}

test "patterns" {
  expect f(1.5) == 1
  expect f(null) == 0
  expect f(2.5) == 2
}
"#;
    test_ok(&work, "ok.kriv", ok);
    let no_wild = r#"fn f() -> Int {
  let x: Float | Null = 1.5
  return match x {
    1.5 => 1,
    null => 0,
  }
}
"#;
    let txt = check_err(&work, "nullable.kriv", no_wild);
    assert!(txt.contains("KRV-E313"), "nullable Float match still needs `_`: {}", txt);
}

#[test]
fn list_sort_float_int_str_ok_bool_e332() {
    let work = work_dir("g4-sort");
    let ok = r#"fn main() {
  let _ = 1
}

test "sort" {
  let fs: [Float] = [2.5, 1.0, 2.5, -3.5, -0.0, 0.0]
  fs.sort()
  expect fs[0] == -3.5
  expect fs[1] == 0.0
  expect fs[2] == 0.0
  expect fs[3] == 1.0
  expect fs[4] == 2.5
  expect fs[5] == 2.5
  let is: [Int] = [3, 1, 2]
  is.sort()
  expect is == [1, 2, 3]
  let ss: [String] = ["b", "a", "c"]
  ss.sort()
  expect ss == ["a", "b", "c"]
}
"#;
    test_ok(&work, "sort.kriv", ok);
    let bad = "fn main() {\n  let xs: [Bool] = [true]\n  xs.sort()\n}\n";
    let txt = check_err_exact(&work, "bad.kriv", bad, "KRV-E332");
    assert!(txt.contains("\"message\":\"sort is not available on [Bool]\""), "E332 message: {}", txt);
    assert!(txt.contains("\"found\":\".sort\""), "E332 found: {}", txt);
    assert!(txt.contains("\"needed\":\"`[Int]`, `[Float]`, or `[String]`\""), "E332 needed: {}", txt);
    let bad_map = "fn main() {\n  let xs: [[Int]] = [[1]]\n  xs.sort()\n}\n";
    let txt = check_err_exact(&work, "nested.kriv", bad_map, "KRV-E332");
    assert!(txt.contains("\"needed\":\"`[Int]`, `[Float]`, or `[String]`\""), "nested list E332 needed: {}", txt);
}

#[test]
fn no_implicit_conversion_codes() {
    let work = work_dir("g4-no-convert");
    let src = r#"fn main() {
  let a = 1 + 1.5
  let b = 1.5 * 2
  let c = 1 == 1.5
  let d = 1.5 < 2
  let _ = a
  let _ = b
  let _ = c
  let _ = d
}
"#;
    let txt = check_err(&work, "conv.kriv", src);
    assert_eq!(err_total(&txt), 4, "four errors only: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 3, "three E317: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E319"), 1, "one E319: {}", txt);
    for absent in ["KRV-E318", "KRV-E339", "KRV-E323", "KRV-E337", "KRV-E301"] {
        assert_eq!(code_count(&txt, absent), 0, "no implicit conversion {}: {}", absent, txt);
    }
    assert!(!txt.contains("\"fix\""), "no conversion fix patches: {}", txt);
    assert!(!txt.contains("str.from_float("), "no suggested from_float: {}", txt);
    assert!(!txt.contains("str.from_int("), "no suggested from_int: {}", txt);
}

// ---------------------------------------------------------------------------
// Runtime arithmetic, equality, and order (9 tests)
// ---------------------------------------------------------------------------

#[test]
fn float_operand_evaluation_order_once() {
    let work = work_dir("g4-order");
    let src = r#"fn main() {
  let _ = 1.5 + 2.5
}

test "order" {
  let log: [Int] = []
  let stepf = fn(n: Int) -> Float {
    log.push(n)
    return math.to_float(n)
  }
  let r1 = stepf(1) + stepf(2)
  expect r1 == 3.0
  let r2 = stepf(3) - stepf(4)
  expect r2 == -1.0
  let r3 = stepf(5) * stepf(6)
  expect r3 == 30.0
  let r4 = stepf(7) / stepf(8)
  expect r4 == 0.875
  let r5 = stepf(9) < stepf(10)
  expect r5
  let r6 = stepf(11) <= stepf(12)
  expect r6
  let r7 = stepf(13) > stepf(12)
  expect r7
  let r8 = stepf(14) >= stepf(14)
  expect r8
  let r9 = -stepf(15)
  expect r9 == -15.0
  expect log == [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 14, 14, 15]
  expect_fail (1.0 / 0.0) + stepf(16), "division by zero"
  expect log == [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 14, 14, 15]
  expect_fail stepf(17) + (1.0 / 0.0), "division by zero"
  expect log == [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 12, 14, 14, 15, 17]
}
"#;
    test_ok(&work, "order.kriv", src);
}

#[test]
fn float_division_by_zero_r002() {
    let work = work_dir("g4-divzero");
    let src = r#"fn main() {
  let _ = 1.0 / 2.0
}

test "div zero" {
  expect_fail 1.0 / 0.0, "division by zero"
  expect_fail 1.0 / -0.0, "division by zero"
  expect_fail 0.0 / 0.0, "division by zero"
  expect_fail -1.0 / -0.0, "division by zero"
}
"#;
    test_ok(&work, "dz.kriv", src);
    let fail = "fn main() {\n  let _ = 1.0 / 2.0\n}\n\ntest \"boom\" {\n  let x = 1.0 / 0.0\n  let _ = x\n}\n";
    let txt = test_fail(&work, "fail.kriv", fail);
    assert!(txt.contains("FAIL  boom"), "failure report: {}", txt);
    assert!(txt.contains("KRV-T004"), "unexpected runtime failure class: {}", txt);
    assert!(txt.contains("unexpected runtime failure"), "failure message: {}", txt);
    assert!(txt.contains("line: 6"), "failure line: {}", txt);
    assert!(txt.contains("actual: KRV-R002: division by zero"), "failure actual: {}", txt);
    assert!(txt.contains("KRV-R002 division by zero; stack: boom"), "failure stack: {}", txt);
}

#[test]
fn float_overflow_r010() {
    let work = work_dir("g4-overflow");
    let src = r#"fn main() {
  let _ = 1.0 + 2.0
}

test "overflow" {
  expect_fail 1e308 * 10.0, "number out of range"
  expect_fail 1e308 + 1e308, "number out of range"
  expect_fail -1e308 - 1e308, "number out of range"
  let big = 1e308
  expect_fail big / 1e-10, "number out of range"
  expect_fail -big * 10.0, "number out of range"
}
"#;
    test_ok(&work, "ov.kriv", src);
    let fail = "fn main() {\n  let _ = 1.0 + 2.0\n}\n\ntest \"overflow line\" {\n  let x = 1e308 * 10.0\n  let _ = x\n}\n";
    let txt = test_fail(&work, "fail.kriv", fail);
    assert!(txt.contains("FAIL  overflow line"), "failure report: {}", txt);
    assert!(txt.contains("line: 6"), "failure line: {}", txt);
    assert!(txt.contains("actual: KRV-R010: number out of range"), "failure actual: {}", txt);
}

#[test]
fn float_underflow_and_subnormal() {
    let work = work_dir("g4-underflow");
    let src = r#"fn main() {
  let _ = 1e-400
}

test "tiny" {
  expect 1e-400 == 0.0
  expect -1e-400 == 0.0
  expect 1e-310 > 0.0
  expect str.from_float(1e-310) != "0.0"
  expect 1e-300 * 1e-300 == 0.0
  let tiny = 1e-300 / 1e10
  expect tiny > 0.0
  expect tiny < 1e-300
  let s = str.from_float(tiny)
  expect s != "0.0"
  let back = str.parse_float(s)
  if back == null { fail "parse" }
  expect back == tiny
}
"#;
    test_ok(&work, "tiny.kriv", src);
}

#[test]
fn negative_zero_sign_equality_order() {
    let work = work_dir("g4-negzero");
    let src = r#"type P = { x: Float, y: String }
type U = A(Float) | B(Int)

fn main() {
  let _ = -0.0
}

test "neg zero" {
  expect -0.0 == 0.0
  expect not (-0.0 < 0.0)
  expect -0.0 <= 0.0
  expect -0.0 >= 0.0
  expect not (0.0 < -0.0)
  expect str.from_float(-0.0) == "-0.0"
  expect str.from_float(0.0 * -1.0) == "-0.0"
  expect str.from_float(0.0 / -1.0) == "-0.0"
  expect str.from_float(-0.0 + 0.0) == "0.0"
  expect str.from_float(-0.0 + -0.0) == "-0.0"
  let p1 = P { x: -0.0, y: "a" }
  let p2 = P { x: 0.0, y: "a" }
  expect p1 == p2
  let u1: U = U.A(-0.0)
  let u2: U = U.A(0.0)
  expect u1 == u2
  expect [1.5, -0.0] == [1.5, 0.0]
  expect [0.0, 2.5] != [2.5, 0.0]
}
"#;
    test_ok(&work, "nz.kriv", src);
}

#[test]
fn test_failure_rendering_and_diff_paths() {
    let work = work_dir("g4-render");
    let src = r#"type P = { x: Float, tag: String }

fn main() {
  let _ = P { x: 1.5, tag: "a" }
}

test "field" {
  let a = P { x: 1.5, tag: "a" }
  let b = P { x: 2.5, tag: "a" }
  expect a == b
}

test "list" {
  let xs = [1.5, 2.5]
  let ys = [1.5, 3.5]
  expect xs == ys
}

test "lossy" {
  expect 0.1 + 0.2 == 0.3
}
"#;
    let txt = test_fail(&work, "render.kriv", src);
    assert!(txt.contains("FAIL  field"), "field failure: {}", txt);
    assert!(txt.contains("expected: P { x: 2.5, tag: \"a\" }"), "field expected renders Float: {}", txt);
    assert!(txt.contains("actual: P { x: 1.5, tag: \"a\" }"), "field actual renders Float: {}", txt);
    assert!(txt.contains("first difference: .x"), "field diff path: {}", txt);
    assert!(txt.contains("FAIL  list"), "list failure: {}", txt);
    assert!(txt.contains("expected: [1.5, 3.5]"), "list expected renders Float: {}", txt);
    assert!(txt.contains("actual: [1.5, 2.5]"), "list actual renders Float: {}", txt);
    assert!(txt.contains("first difference: [1]"), "list diff path: {}", txt);
    assert!(txt.contains("FAIL  lossy"), "lossy failure: {}", txt);
    assert!(txt.contains("expected: 0.3"), "lossy expected: {}", txt);
    assert!(txt.contains("actual: 0.30000000000000004"), "lossy actual uses str.from_float: {}", txt);
    assert!(txt.contains("3 test(s): 0 passed, 3 failed"), "summary: {}", txt);
}

#[test]
fn math_to_float_rounding_of_large_ints() {
    let work = work_dir("g4-to-float");
    let src = r#"fn main() {
  let _ = math.to_float(1)
}

test "to_float" {
  expect math.to_float(0) == 0.0
  expect math.to_float(3) == 3.0
  expect math.to_float(-3) == -3.0
  expect math.to_float(9007199254740992) == 9007199254740992.0
  expect math.to_float(9007199254740993) == 9007199254740992.0
  expect math.to_float(9007199254740995) == 9007199254740996.0
  expect str.from_float(math.to_float(9007199254740995)) == "9.007199254740996e+15"
  let big = 9223372036854775807
  let x = math.to_float(big)
  expect x == 9223372036854775808.0
  expect str.from_float(x) == "9.223372036854776e+18"
  let min = -9223372036854775807 - 1
  expect math.to_float(min) == -9223372036854775808.0
  expect math.to_float(min) < math.to_float(big)
}
"#;
    test_ok(&work, "tf.kriv", src);
}

#[test]
fn math_to_int_truncation_and_range() {
    let work = work_dir("g4-to-int");
    let src = r#"fn main() {
  let _ = math.to_int(1.5)
}

test "to_int" {
  expect math.to_int(3.9) == 3
  expect math.to_int(-3.9) == -3
  expect math.to_int(0.0) == 0
  expect math.to_int(-0.0) == 0
  expect math.to_int(-0.9) == 0
  expect math.to_int(1.0e15) == 1000000000000000
  let min = math.to_int(-9223372036854775808.0)
  expect min == -9223372036854775807 - 1
  expect_fail math.to_int(9223372036854775808.0), "number out of range"
  expect_fail math.to_int(9223372036854775807.0), "number out of range"
  expect_fail math.to_int(-9223372036854777856.0), "number out of range"
  expect_fail math.to_int(1e300), "number out of range"
  expect_fail math.to_int(-1e300), "number out of range"
}
"#;
    test_ok(&work, "ti.kriv", src);
}

#[test]
fn runtime_failures_report_correct_lines() {
    let work = work_dir("g4-lines");
    let src = r#"fn compute(x: Float) -> Float {
  return x / 0.0
}

fn main() {
  let _ = compute(1.0)
}

test "overflow line" {
  let a = 1e308 * 10.0
  let _ = a
}

test "function line" {
  let b = compute(1.0)
  let _ = b
}

test "conversion line" {
  let c = math.to_int(1e30)
  let _ = c
}

test "domain line" {
  let d = math.sqrt(-1.0)
  let _ = d
}
"#;
    let txt = test_fail(&work, "lines.kriv", src);
    assert!(txt.contains("FAIL  overflow line  (lines.kriv:9)"), "overflow test header: {}", txt);
    assert!(txt.contains("  line: 10\n  actual: KRV-R010: number out of range"), "overflow line/actual: {}", txt);
    assert!(txt.contains("FAIL  function line  (lines.kriv:14)"), "function test header: {}", txt);
    assert!(txt.contains("  line: 2\n  actual: KRV-R002: division by zero"), "function line/actual: {}", txt);
    assert!(txt.contains("KRV-R002 division by zero; stack: function line -> compute"), "function stack: {}", txt);
    assert!(txt.contains("FAIL  conversion line  (lines.kriv:19)"), "conversion test header: {}", txt);
    assert!(txt.contains("  line: 20\n  actual: KRV-R010: number out of range"), "conversion line/actual: {}", txt);
    assert!(txt.contains("FAIL  domain line  (lines.kriv:24)"), "domain test header: {}", txt);
    assert!(txt.contains("  line: 25\n  actual: KRV-R004: invalid argument to math.sqrt: negative input"), "domain line/actual: {}", txt);
    assert!(txt.contains("4 test(s): 0 passed, 4 failed"), "summary: {}", txt);
}

// ---------------------------------------------------------------------------
// Math helpers (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn math_abs_floor_ceil_round() {
    let work = work_dir("g4-math-round");
    let src = r#"fn main() {
  let _ = math.round(1.0)
}

test "rounding" {
  expect math.abs(-4.5) == 4.5
  expect math.abs(4.5) == 4.5
  expect str.from_float(math.abs(-0.0)) == "0.0"
  expect math.floor(2.7) == 2.0
  expect math.floor(-2.1) == -3.0
  expect math.ceil(2.1) == 3.0
  expect math.ceil(-2.9) == -2.0
  expect math.round(2.5) == 3.0
  expect math.round(-2.5) == -3.0
  expect math.round(2.4) == 2.0
  expect math.round(-2.4) == -2.0
  expect math.round(0.5) == 1.0
  expect math.round(-0.5) == -1.0
  expect str.from_float(math.round(-0.4)) == "-0.0"
  expect str.from_float(math.round(-0.0)) == "-0.0"
  expect str.from_float(math.floor(-0.0)) == "-0.0"
  expect str.from_float(math.ceil(-0.0)) == "-0.0"
}
"#;
    test_ok(&work, "round.kriv", src);
}

#[test]
fn math_min_max_and_ties() {
    let work = work_dir("g4-math-minmax");
    let src = r#"fn main() {
  let _ = math.min(1.0, 2.0)
}

test "minmax" {
  expect math.min(1.5, 2.5) == 1.5
  expect math.max(1.5, 2.5) == 2.5
  expect math.min(-1.0, 1.0) == -1.0
  expect math.max(-1.0, 1.0) == 1.0
  let negz = -0.0
  let posz = 0.0
  expect str.from_float(math.min(negz, posz)) == "-0.0"
  expect str.from_float(math.min(posz, negz)) == "0.0"
  expect str.from_float(math.max(negz, posz)) == "-0.0"
  expect str.from_float(math.max(posz, negz)) == "0.0"
  expect math.min(3.0, 3.0) == 3.0
  expect math.max(3.0, 3.0) == 3.0
  expect math.min(-0.0, 0.0) == 0.0
  expect math.max(-0.0, 0.0) == 0.0
}
"#;
    test_ok(&work, "minmax.kriv", src);
}

#[test]
fn math_sqrt_normal_and_domain_error() {
    let work = work_dir("g4-math-sqrt");
    let src = r#"fn main() {
  let _ = math.sqrt(4.0)
}

test "sqrt" {
  expect math.sqrt(9.0) == 3.0
  expect math.sqrt(0.0) == 0.0
  expect math.sqrt(2.25) == 1.5
  expect math.sqrt(0.25) == 0.5
  expect str.from_float(math.sqrt(-0.0)) == "-0.0"
  expect math.sqrt(2.0) > 1.4
  expect math.sqrt(2.0) < 1.5
  expect_fail math.sqrt(-1.0), "invalid argument to math.sqrt: negative input"
  expect_fail math.sqrt(-1e-300), "invalid argument to math.sqrt: negative input"
}
"#;
    test_ok(&work, "sqrt.kriv", src);
}

#[test]
fn math_pow_normal_and_domain_error() {
    let work = work_dir("g4-math-pow");
    let src = r#"fn main() {
  let _ = math.pow(2.0, 2.0)
}

test "pow" {
  expect math.pow(2.0, 3.0) == 8.0
  expect math.pow(2.0, -1.0) == 0.5
  expect math.pow(-2.0, 3.0) == -8.0
  expect math.pow(-2.0, 2.0) == 4.0
  expect math.pow(0.0, 0.0) == 1.0
  expect math.pow(9.0, 0.5) == 3.0
  expect str.from_float(math.pow(-0.0, 3.0)) == "-0.0"
  expect_fail math.pow(-2.0, 0.5), "invalid argument to math.pow: domain error"
  expect_fail math.pow(-1.0, 1.5), "invalid argument to math.pow: domain error"
  expect_fail math.pow(0.0, -1.0), "invalid argument to math.pow: domain error"
  expect_fail math.pow(-0.0, -2.0), "invalid argument to math.pow: domain error"
}
"#;
    test_ok(&work, "pow.kriv", src);
}

#[test]
fn math_pow_overflow_r010() {
    let work = work_dir("g4-pow-overflow");
    let src = r#"fn main() {
  let _ = math.pow(2.0, 2.0)
}

test "pow overflow" {
  expect_fail math.pow(10.0, 400.0), "number out of range"
  expect_fail math.pow(1e200, 2.0), "number out of range"
  expect_fail math.pow(-2.0, 2000.0), "number out of range"
}
"#;
    test_ok(&work, "povo.kriv", src);
    let fail = "fn main() {\n  let _ = math.pow(2.0, 2.0)\n}\n\ntest \"pow line\" {\n  let x = math.pow(10.0, 400.0)\n  let _ = x\n}\n";
    let txt = test_fail(&work, "fail.kriv", fail);
    assert!(txt.contains("line: 6"), "pow overflow line: {}", txt);
    assert!(txt.contains("actual: KRV-R010: number out of range"), "pow overflow actual: {}", txt);
}

#[test]
fn math_to_float_and_to_int_helpers() {
    let work = work_dir("g4-math-convert");
    let src = r#"fn ratio(n: Int, d: Int) -> Float {
  return math.to_float(n) / math.to_float(d)
}

fn whole(x: Float) -> Int {
  return math.to_int(x)
}

test "conversions" {
  expect ratio(1, 4) == 0.25
  expect ratio(-3, 2) == -1.5
  expect whole(7.9) == 7
  expect whole(-7.9) == -7
  expect math.to_float(whole(3.5)) == 3.0
  expect str.from_float(ratio(1, 3)) == "0.3333333333333333"
}
"#;
    test_ok(&work, "conv.kriv", src);
}

#[test]
fn math_helpers_pure_in_functions_and_tests() {
    let work = work_dir("g4-math-pure");
    let src = r#"fn hyp(a: Float, b: Float) -> Float {
  return math.sqrt(a * a + b * b)
}

fn clamp(x: Float, lo: Float, hi: Float) -> Float {
  return math.max(lo, math.min(hi, x))
}

fn main() {
  let _ = hyp(3.0, 4.0)
}

test "pure math" {
  expect hyp(3.0, 4.0) == 5.0
  expect clamp(5.0, 0.0, 1.0) == 1.0
  expect clamp(-2.0, 0.0, 1.0) == 0.0
  expect clamp(0.5, 0.0, 1.0) == 0.5
  expect math.floor(math.abs(-2.5)) == 2.0
}
"#;
    check_ok(&work, "pure.kriv", src);
    test_ok(&work, "pure.kriv", src);
}

#[test]
fn top_level_min_max_unchanged() {
    let work = work_dir("g4-int-minmax");
    let src = r#"test "int minmax" {
  expect min(1, 2) == 1
  expect max(1, 2) == 2
  expect min(-3, -4) == -4
  expect max(-3, -4) == -3
}
"#;
    test_ok(&work, "mm.kriv", src);
    let bad = r#"fn main() {
  let a = min(1.5, 2.5)
  let b = max(1.5, 2.5)
  let c = math.min(1, 2)
  let d = math.max(1, 2)
  let _ = a
  let _ = b
  let _ = c
  let _ = d
}
"#;
    let txt = check_err(&work, "bad.kriv", bad);
    assert_eq!(err_total(&txt), 8, "eight E323 for overloaded min/max: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 8, "only E323: {}", txt);
    assert!(txt.contains("argument 1 of min has type Int, found Float"), "min Float arg: {}", txt);
    assert!(txt.contains("argument 2 of min has type Int, found Float"), "min second Float arg: {}", txt);
    assert!(txt.contains("argument 1 of math.min has type Float, found Int"), "math.min Int arg: {}", txt);
    assert!(txt.contains("argument 2 of math.max has type Float, found Int"), "math.max second Int arg: {}", txt);
}

// ---------------------------------------------------------------------------
// Float text and JSON (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn str_from_float_canonical_thresholds() {
    let work = work_dir("g4-canonical");
    let src = r#"fn f(x: Float) -> String {
  return str.from_float(x)
}

fn main() {
  let _ = f(1.0)
}

test "canonical" {
  expect f(0.0) == "0.0"
  expect f(-0.0) == "-0.0"
  expect f(1.5) == "1.5"
  expect f(1000.0) == "1000.0"
  expect f(0.0001) == "0.0001"
  expect f(0.00001) == "1.0e-5"
  expect f(1.0e15) == "1.0e+15"
  expect f(999999999999999.0) == "999999999999999.0"
  expect f(1.5e-5) == "1.5e-5"
  expect f(1e20) == "1.0e+20"
  expect f(0.1 + 0.2) == "0.30000000000000004"
  expect f(1e308) == "1.0e+308"
  expect f(5e-324) == "5.0e-324"
  let texts = ["0.0", "-0.0", "1.5", "1000.0", "0.0001", "1.0e-5", "1.0e+15", "999999999999999.0", "1.5e-5", "1.0e+20", "0.30000000000000004", "1.0e+308", "5.0e-324"]
  let ok = true
  for t in texts {
    let v = str.parse_float(t)
    if v == null {
      ok = false
    } else if str.from_float(v) != t {
      ok = false
    }
  }
  expect ok
}
"#;
    test_ok(&work, "canon.kriv", src);
}

#[test]
fn str_parse_float_valid_invalid_table() {
    let work = work_dir("g4-parse-float");
    let src = r#"fn parse_ok(s: String) -> Float {
  let v = str.parse_float(s)
  if v == null {
    fail "not parsed: " + s
  }
  return v
}

fn main() {
  let _ = parse_ok("1")
}

test "parse_float" {
  expect parse_ok("0") == 0.0
  expect parse_ok("42") == 42.0
  expect parse_ok("-42") == -42.0
  expect parse_ok("007") == 7.0
  expect parse_ok("1.5") == 1.5
  expect parse_ok("-1.5") == -1.5
  expect parse_ok("0.0001") == 0.0001
  expect parse_ok("1e3") == 1000.0
  expect parse_ok("1E3") == 1000.0
  expect parse_ok("1e+3") == 1000.0
  expect parse_ok("1e-3") == 0.001
  expect parse_ok("-1.5E-2") == -0.015
  expect str.from_float(parse_ok("-0")) == "-0.0"
  expect str.from_float(parse_ok("-0.0")) == "-0.0"
  expect str.from_float(parse_ok("1e-400")) == "0.0"
  expect str.parse_float(" 1") == null
  expect str.parse_float("1 ") == null
  expect str.parse_float("+1") == null
  expect str.parse_float("1_0") == null
  expect str.parse_float("NaN") == null
  expect str.parse_float("Infinity") == null
  expect str.parse_float("1.") == null
  expect str.parse_float(".5") == null
  expect str.parse_float("") == null
  expect str.parse_float("1e") == null
  expect str.parse_float("1e+") == null
  expect str.parse_float("1e400") == null
  expect str.parse_float("1e-") == null
  expect str.parse_float("1.2.3") == null
  expect str.parse_float("--1") == null
  expect str.parse_float("1 2") == null
  expect str.parse_float("12abc") == null
  expect str.parse_float("١٢") == null
  expect_fail parse_ok("x"), "not parsed: x"
}
"#;
    test_ok(&work, "pf.kriv", src);
}

#[test]
fn json_float_construction_pattern_equality() {
    let work = work_dir("g4-json-float");
    let src = r#"fn main() {
  let _ = Json.Float(1.5)
}

test "json float" {
  let a = Json.Float(1.5)
  let b = Json.Float(1.5)
  let c = Json.Float(-0.0)
  let d = Json.Float(0.0)
  expect a == b
  expect c == d
  expect a != Json.Int(1)
  expect Json.Float(1.0) != Json.Int(1)
  expect Json.Int(1) != Json.Float(1.0)
  expect json.stringify(Json.Float(1.0), 0) == "1.0"
  expect json.stringify(Json.Int(1), 0) == "1"
  let out = 0.0
  match a {
    Json.Float(x) => { out = x },
    _ => { fail "not float" },
  }
  expect out == 1.5
  let is_int = false
  match a {
    Json.Int(n) => { is_int = true },
    _ => {},
  }
  expect not is_int
}
"#;
    test_ok(&work, "jf.kriv", src);
}

#[test]
fn json_parse_integer_decimal_exponent_rules() {
    let work = work_dir("g4-json-parse");
    let src = r#"fn main() {
  let _ = json.parse("1")
}

test "json parse numbers" {
  let i = json.parse("1")
  if i == null { fail "null" }
  expect i == Json.Int(1)
  expect json.stringify(i, 0) == "1"
  let d = json.parse("1.5")
  if d == null { fail "null" }
  expect d == Json.Float(1.5)
  expect json.stringify(d, 0) == "1.5"
  let e = json.parse("1e3")
  if e == null { fail "null" }
  expect e == Json.Float(1000.0)
  expect json.stringify(e, 0) == "1000.0"
  let z = json.parse("-0.0")
  if z == null { fail "null" }
  expect json.stringify(z, 0) == "-0.0"
  let tiny = json.parse("1e-400")
  if tiny == null { fail "null" }
  expect tiny == Json.Float(0.0)
  expect json.parse("99999999999999999999") == null
  expect json.parse("-99999999999999999999") == null
  expect json.parse("1e400") == null
  expect json.parse("-1e400") == null
  let n = json.parse("null")
  if n == null { fail "null" }
  expect n == Json.Null
  expect json.parse("") == null
  expect json.parse("1 x") == null
}
"#;
    test_ok(&work, "jp.kriv", src);
}

#[test]
fn json_stringify_float_canonical_indent() {
    let work = work_dir("g4-json-stringify");
    let src = r#"fn main() {
  let _ = json.stringify(Json.Int(1), 0)
}

test "stringify" {
  expect json.stringify(Json.Float(1.0), 0) == "1.0"
  expect json.stringify(Json.Float(1.5), 0) == "1.5"
  expect json.stringify(Json.Float(-0.0), 0) == "-0.0"
  expect json.stringify(Json.Float(1e20), 0) == "1.0e+20"
  expect json.stringify(Json.Int(42), 0) == "42"
  expect json.stringify(Json.Str("a\nb\"c"), 0) == "\"a\\nb\\\"c\""
  let obj = Json.Obj({"a": Json.Float(0.5), "b": Json.Arr([Json.Int(1), Json.Float(2.0)]), "c": Json.Obj({})})
  let pretty = "{\n  \"a\": 0.5,\n  \"b\": [\n    1,\n    2.0\n  ],\n  \"c\": {}\n}"
  expect json.stringify(obj, 2) == pretty
  expect_fail json.stringify(Json.Int(1), -1), "invalid argument to json.stringify: indent < 0"
}
"#;
    test_ok(&work, "js.kriv", src);
}

#[test]
fn json_parse_stringify_roundtrip_nested() {
    let work = work_dir("g4-json-roundtrip");
    let src = r#"fn main() {
  let _ = json.parse("{}")
}

test "roundtrip" {
  let v = Json.Obj({"a": Json.Arr([Json.Int(1), Json.Float(0.5), Json.Float(-0.0), Json.Bool(true), Json.Bool(false), Json.Null, Json.Str("x\"y\n")]), "b": Json.Obj({"c": Json.Float(1.0e20)})})
  let text = json.stringify(v, 0)
  expect text.contains("\"c\":1.0e+20")
  expect text.contains("0.5")
  let back = json.parse(text)
  if back == null { fail "parse compact" }
  expect back == v
  let pretty = json.stringify(v, 2)
  let back2 = json.parse(pretty)
  if back2 == null { fail "parse pretty" }
  expect back2 == v
  expect pretty.contains("\n  \"a\": [")
}
"#;
    test_ok(&work, "rt.kriv", src);
}

#[test]
fn read_config_decimal_json_float() {
    let work = work_dir("g4-read-config");
    let src = r#"fn read_amount(text: String) -> Float {
  let parsed = json.parse(text)
  if parsed == null {
    fail "bad json"
  }
  return match parsed {
    Json.Float(x) => x,
    _ => 0.0,
  }
}

fn main() {
  let _ = read_amount("0.075")
}

test "decimal config" {
  expect read_amount("0.075") == 0.075
  expect read_amount("1.0") == 1.0
  expect read_amount("12") == 0.0
  let parsed = json.parse("0.075")
  if parsed == null { fail "null" }
  let as_int = false
  let got = 0.0
  match parsed {
    Json.Int(n) => { as_int = true },
    Json.Float(x) => { got = x },
    _ => { fail "bad" },
  }
  expect not as_int
  expect got == 0.075
  let whole = json.parse("12")
  if whole == null { fail "null" }
  expect whole == Json.Int(12)
}
"#;
    test_ok(&work, "rc.kriv", src);
}

#[test]
fn json_exhaustiveness_e313_missing_float() {
    let work = work_dir("g4-json-exhaust");
    let src = r#"fn main() {
  let x = Json.Float(1.5)
  match x {
    Json.Null => {},
    Json.Bool(b) => {},
    Json.Int(i) => {},
    Json.Str(s) => {},
    Json.Arr(a) => {},
    Json.Obj(o) => {},
  }
}
"#;
    let txt = check_err_exact(&work, "e313.kriv", src, "KRV-E313");
    assert!(txt.contains("\"line\":3,\"column\":3"), "E313 at match: {}", txt);
    assert!(txt.contains("\"message\":\"match is not exhaustive; missing Float\""), "E313 message: {}", txt);
    assert!(txt.contains("\"found\":\"missing Float\""), "E313 found: {}", txt);
    assert!(txt.contains("\"needed\":\"arms covering all variants\""), "E313 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E313 state: {}", txt);
    let ok = r#"fn main() {
  let x = Json.Float(1.5)
  let _ = match x {
    Json.Null => 0,
    Json.Bool(b) => 1,
    Json.Int(i) => 2,
    Json.Float(f) => 3,
    Json.Str(s) => 4,
    Json.Arr(a) => 5,
    Json.Obj(o) => 6,
  }
}
"#;
    check_ok(&work, "ok.kriv", ok);
}

// ---------------------------------------------------------------------------
// Character and text helpers (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn char_classes_digit_and_alpha() {
    let work = work_dir("g4-char-digit-alpha");
    let src = r#"test "digit alpha" {
  expect "0".is_digit()
  expect "9".is_digit()
  expect not "a".is_digit()
  expect not "".is_digit()
  expect not "12".is_digit()
  expect not " ".is_digit()
  expect not "٥".is_digit()
  expect "a".is_alpha()
  expect "Z".is_alpha()
  expect not "0".is_alpha()
  expect not "ab".is_alpha()
  expect not "".is_alpha()
  expect not "_".is_alpha()
  expect not "é".is_alpha()
}
"#;
    test_ok(&work, "da.kriv", src);
}

#[test]
fn char_classes_alphanumeric_upper_lower() {
    let work = work_dir("g4-char-alnum-case");
    let src = r#"test "alnum case" {
  expect "a".is_alphanumeric()
  expect "Z".is_alphanumeric()
  expect "0".is_alphanumeric()
  expect not "_".is_alphanumeric()
  expect not "".is_alphanumeric()
  expect not "a1".is_alphanumeric()
  expect not "é".is_alphanumeric()
  expect "A".is_upper()
  expect not "a".is_upper()
  expect not "Z0".is_upper()
  expect not "".is_upper()
  expect not "É".is_upper()
  expect "a".is_lower()
  expect not "A".is_lower()
  expect not "ab".is_lower()
  expect not "".is_lower()
  expect not "é".is_lower()
}
"#;
    test_ok(&work, "ac.kriv", src);
}

#[test]
fn char_classes_ascii_whitespace() {
    let work = work_dir("g4-char-space");
    let src = r#"test "space" {
  expect " ".is_space()
  expect "\t".is_space()
  expect "\n".is_space()
  expect "\r".is_space()
  expect str.from_code_point(11).is_space()
  expect str.from_code_point(12).is_space()
  expect not "  ".is_space()
  expect not "".is_space()
  expect not str.from_code_point(160).is_space()
  expect not str.from_code_point(0).is_space()
  expect not "a".is_space()
  expect not "x ".is_space()
}
"#;
    test_ok(&work, "sp.kriv", src);
}

#[test]
fn string_code_point_values_and_bounds() {
    let work = work_dir("g4-code-point");
    let src = r#"fn main() {
  let _ = "abc".code_point(0)
}

test "code point" {
  expect "abc".code_point(0) == 97
  expect "abc".code_point(1) == 98
  expect "abc".code_point(2) == 99
  expect "aé".code_point(1) == 233
  expect "aé😀".code_point(2) == 128512
  expect "aé😀".len == 3
  expect_fail "abc".code_point(3), "index out of range: 3 for length 3"
  expect_fail "abc".code_point(-1), "index out of range: -1 for length 3"
  expect_fail "".code_point(0), "index out of range: 0 for length 0"
  expect_fail "é".code_point(1), "index out of range: 1 for length 1"
}
"#;
    test_ok(&work, "cp.kriv", src);
    let fail = "fn main() {\n  let _ = \"abc\".code_point(0)\n}\n\ntest \"cp line\" {\n  let x = \"ab\".code_point(9)\n  let _ = x\n}\n";
    let txt = test_fail(&work, "fail.kriv", fail);
    assert!(txt.contains("line: 6"), "code_point failure line: {}", txt);
    assert!(txt.contains("actual: KRV-R003: index out of range: 9 for length 2"), "code_point actual: {}", txt);
}

#[test]
fn str_from_code_point_values_and_errors() {
    let work = work_dir("g4-from-code-point");
    let src = r#"fn main() {
  let _ = str.from_code_point(65)
}

test "from code point" {
  expect str.from_code_point(65) == "A"
  expect str.from_code_point(233) == "é"
  expect str.from_code_point(128512) == "😀"
  expect str.from_code_point(0).len == 1
  expect str.from_code_point(0).code_point(0) == 0
  expect str.from_code_point(1114111).len == 1
  expect str.from_code_point(1114111).code_point(0) == 1114111
  expect_fail str.from_code_point(-1), "invalid argument to str.from_code_point: invalid scalar"
  expect_fail str.from_code_point(55296), "invalid argument to str.from_code_point: invalid scalar"
  expect_fail str.from_code_point(57343), "invalid argument to str.from_code_point: invalid scalar"
  expect_fail str.from_code_point(1114112), "invalid argument to str.from_code_point: invalid scalar"
  expect_fail str.from_code_point(999999999), "invalid argument to str.from_code_point: invalid scalar"
}
"#;
    test_ok(&work, "fcp.kriv", src);
    let fail = "fn main() {\n  let _ = str.from_code_point(65)\n}\n\ntest \"fcp line\" {\n  let x = str.from_code_point(55296)\n  let _ = x\n}\n";
    let txt = test_fail(&work, "fail.kriv", fail);
    assert!(txt.contains("line: 6"), "from_code_point failure line: {}", txt);
    assert!(
        txt.contains("actual: KRV-R004: invalid argument to str.from_code_point: invalid scalar"),
        "from_code_point actual: {}",
        txt
    );
}

#[test]
fn code_point_roundtrip_and_index_equivalence() {
    let work = work_dir("g4-cp-roundtrip");
    let src = r#"fn round_trip(code: Int) -> Int {
  let s = str.from_code_point(code)
  return s.code_point(0)
}

fn main() {
  let _ = round_trip(65)
}

test "roundtrip" {
  expect round_trip(0) == 0
  expect round_trip(65) == 65
  expect round_trip(233) == 233
  expect round_trip(128512) == 128512
  expect round_trip(1114111) == 1114111
  let s = "aé😀z"
  expect s.len == 4
  expect s[0] == str.from_code_point(97)
  expect s[1] == str.from_code_point(233)
  expect s[2] == str.from_code_point(128512)
  expect s[3] == "z"
  let ok = true
  for i in 0..s.len {
    if s[i] != str.from_code_point(s.code_point(i)) {
      ok = false
    }
  }
  expect ok
  expect s[1].code_point(0) == 233
  expect s[0].code_point(0) == 97
  expect "aé😀".len == s.code_point(0) - 96 + 2
}
"#;
    test_ok(&work, "rt.kriv", src);
}

#[test]
fn existing_string_methods_unicode_unchanged() {
    let work = work_dir("g4-existing-strings");
    let src = r#"fn main() {
  let _ = " Aé😀 ".trim()
}

test "existing strings" {
  expect " Aé😀 ".trim() == "Aé😀"
  expect "É".to_lower() == "é"
  expect "é".to_upper() == "É"
  expect not "É".is_upper()
  expect not "é".is_lower()
  expect "hello world".contains("lo w")
  expect "hello".starts_with("he")
  expect "hello".ends_with("lo")
  expect "banana".index_of("na") == 2
  expect "abcdef".slice(1, 4) == "bcd"
  expect "a,b,c".split(",") == ["a", "b", "c"]
  expect "abc".to_upper() == "ABC"
  expect "ABC".to_lower() == "abc"
  expect "  x\t\n".trim() == "x"
  expect "aé".slice(1, 2) == "é"
  expect "aé".len == 2
}
"#;
    test_ok(&work, "es.kriv", src);
}

#[test]
fn text_helpers_purity_and_errors_not_cascading() {
    let work = work_dir("g4-text-pure");
    let src = r#"fn classify(text: String) -> String {
  let d = text.is_digit()
  let a = text.is_alpha()
  if d {
    return "digit"
  }
  if a {
    return "alpha"
  }
  return "other"
}

fn code(text: String) -> Int {
  return text.code_point(0)
}

fn main() {
  let _ = classify("7")
}

test "text helpers in functions" {
  expect classify("7") == "digit"
  expect classify("x") == "alpha"
  expect classify("_") == "other"
  expect code("A") == 65
  expect_fail code(""), "index out of range: 0 for length 0"
  expect str.from_float(str.parse_float("1.5") ?? 0.0) == "1.5"
}
"#;
    check_ok(&work, "pure.kriv", src);
    test_ok(&work, "pure.kriv", src);
    let bad = r#"fn main() {
  let a = "5".code_point("x")
  let b = str.from_code_point("x")
  let c = "5".is_digit(1)
  let _ = a
  let _ = b
  let _ = c
}
"#;
    let txt = check_err(&work, "bad.kriv", bad);
    assert_eq!(err_total(&txt), 3, "three argument errors only: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 2, "two E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E322"), 1, "one E322: {}", txt);
    assert!(txt.contains("argument 1 of String.code_point has type Int, found String"), "code_point arg: {}", txt);
    assert!(txt.contains("argument 1 of str.from_code_point has type Int, found String"), "from_code_point arg: {}", txt);
    assert!(txt.contains("String.is_digit takes 0 argument(s), found 1"), "is_digit arity: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E307"), 0, "no cascade on receiver: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 0, "no cascade: {}", txt);
}

// ---------------------------------------------------------------------------
// Catalog, errors, example, and validation (7 tests)
// ---------------------------------------------------------------------------

#[test]
fn new_rows_e362_r010_exact() {
    let work = work_dir("g4-new-rows");
    let spec = run_v1(&["spec"], &work);
    assert!(spec.status.success(), "kriv-v1 spec failed: {}", stderr(&spec));
    let txt = stdout(&spec);
    for line in [
        "- `KRV-E362` no-fix — `number literal out of range`",
        "- `KRV-E362` — Float is finite IEEE 754 binary64, so a literal that rounds to a non-finite value is not valid; use a smaller literal.",
        "- `KRV-R010` no-fix — `number out of range`",
    ] {
        assert!(txt.contains(line), "v1 spec missing: {}", line);
    }
    let errors = read_repo("spec/v1/errors.md");
    for line in [
        "| KRV-E362 | `number literal out of range` | literal → `a finite Float literal` | no-fix | Float is finite IEEE 754 binary64, so a literal that rounds to a non-finite value is not valid; use a smaller literal. |",
        "| KRV-R010 | `number out of range` | Float `+`/`-`/`*`/`/` overflow, `math.*` non-finite results, and `math.to_int` outside Int range | no-fix | The value is outside the finite Float or Int range; check the operand or use a smaller value. |",
    ] {
        assert!(errors.contains(line), "v1 errors.md missing: {}", line);
    }
    let nofix = read_repo("spec/v1/no-fix.md");
    assert!(nofix.contains("KRV-E362"), "v1 no-fix list must include E362");
    let e = check_err_exact(&work, "e362.kriv", "fn main() {\n  let a = 1e400\n}\n", "KRV-E362");
    assert!(e.contains("\"message\":\"number literal out of range\""), "E362 message: {}", e);
    assert!(e.contains("\"found\":\"1e400\""), "E362 found: {}", e);
    assert!(e.contains("\"needed\":\"a finite Float literal\""), "E362 needed: {}", e);
    assert!(e.contains("\"state\":\"no-fix\""), "E362 state: {}", e);
    assert!(!e.contains("\"fix\""), "E362 no fix: {}", e);
    let r = test_ok(
        &work,
        "r010.kriv",
        "fn main() {\n  let _ = 1.0 + 2.0\n}\n\ntest \"r010\" {\n  expect_fail 1e308 * 10.0, \"number out of range\"\n  expect_fail math.to_int(1e300), \"number out of range\"\n}\n",
    );
    assert!(r.contains("0 failed"), "R010 test report: {}", r);
}

#[test]
fn updated_rows_r002_r003_r004_e317_e318_e319_e332_e107_e341() {
    let work = work_dir("g4-updated-rows");
    let spec = run_v1(&["spec"], &work);
    assert!(spec.status.success(), "kriv-v1 spec failed: {}", stderr(&spec));
    let txt = stdout(&spec);
    for line in [
        "- `KRV-E107` — Reserved keywords (`from` is allowed as a field, parameter, local, binding, or literal or pattern field name), built-in type names (including `Float` and `Result`), `min`, `max`, and stdlib namespaces (including `math`) cannot be declared; type parameters may not use reserved built-in names; interfaces follow the top-level reserved-name rules; `main` is reserved for the entry function. `Result` is a reserved built-in type name; declaring a type or type parameter named `Result` is rejected. `Ok` and `Err` are not reserved names.",
        "- `KRV-E317` — Operand types do not fit the operator; the right expression needs the author. Covers operators on bare or parameter-containing types. Mixed Int/Float operands and Float range bounds are reported here. Needed text is `two Ints, two Floats, or two Strings` for `+` and comparisons, `two Ints or two Floats` for `-`, `*`, `/`, `two Ints` for `%`, `Int or Float` for unary `-`, and `Int` for `..`.",
        "- `KRV-E318` fix — `+ needs two Ints or two Strings; wrap the Int operand with str.from_int`",
        "- `KRV-E319` — `==` and `!=` need matching types or `T | Null` against `Null`; compare unions with `match`. Int and Float are distinct types and matches must agree; no conversion is added. Applies before KRV-E354 and KRV-E355 for mismatched operand types.",
        "- `KRV-E332` — Built-in list helpers exist only for those element types; write the loop for others, or use `List.sort_by` for any element type with a comparator.",
    ] {
        assert!(txt.contains(line), "v1 spec missing updated row text: {}", line);
    }
    let errors = read_repo("spec/v1/errors.md");
    for snippet in [
        "including Float `/` with a zero divisor (`0.0` or `-0.0`)",
        "`String.code_point`; detail is `{i} for length {n}`",
        "`math.sqrt`, `math.pow`, `str.from_code_point`; details are `invalid argument to math.sqrt: negative input`, `invalid argument to math.pow: domain error`, and `invalid argument to str.from_code_point: invalid scalar`",
        "`+` also accepts two Floats, while mixed Int/Float and Float/String expressions report KRV-E317",
        "`Float` has no TypeScript name mapping",
        "receiver → `[Int]`/`[Float]`/`[String]` for `sort`, `[String]` for `join`",
    ] {
        assert!(errors.contains(snippet), "v1 errors.md missing updated snippet: {}", snippet);
    }
    let bad = "type Float = { x: Int }\nfn math() {\n}\n";
    let t = check_err(&work, "reserved.kriv", bad);
    assert_eq!(code_count(&t, "KRV-E107"), 2, "Float and math are reserved: {}", t);
    assert!(t.contains("\"message\":\"Float is reserved\""), "Float reserved: {}", t);
    assert!(t.contains("\"message\":\"math is reserved\""), "math reserved: {}", t);
    let ts = "fn main() {\n  let n: number = 1\n}\n";
    let t = check_err_exact(&work, "ts.kriv", ts, "KRV-E341");
    assert!(t.contains("\"needed\":\"Int\""), "number still fixes to Int: {}", t);
    let e332 = "fn main() {\n  let xs: [Bool] = [true]\n  xs.sort()\n}\n";
    let t = check_err_exact(&work, "e332.kriv", e332, "KRV-E332");
    assert!(t.contains("\"needed\":\"`[Int]`, `[Float]`, or `[String]`\""), "E332 needed text: {}", t);
}

#[test]
fn independent_errors_and_no_cascades() {
    let work = work_dir("g4-independent");
    let src = r#"fn take_int(n: Int) -> Int {
  return n
}

fn take_float(x: Float) -> Float {
  return x
}

fn main() {
  let a = 1 + 1.5
  let b = 1.5 - 2
  let c = 3 * 1.5
  let d = 1.5 / 2
  let e = 5.5 % 2.0
  let f = 1 < 1.5
  let g = 1.5 == 1
  let h = take_int(1.5)
  let i = take_float(1)
  let j: Float = 1
  let k: Int = 1.5
  let _ = a
  let _ = b
  let _ = c
  let _ = d
  let _ = e
  let _ = f
  let _ = g
  let _ = h
  let _ = i
  let _ = j
  let _ = k
}
"#;
    let txt = check_err(&work, "indep.kriv", src);
    assert_eq!(err_total(&txt), 12, "twelve independent errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 7, "seven E317: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E319"), 1, "one E319: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 2, "two E323: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E301"), 2, "two E301: {}", txt);
    for absent in ["KRV-E318", "KRV-E307", "KRV-E302", "KRV-E324", "KRV-E339", "KRV-E337"] {
        assert_eq!(code_count(&txt, absent), 0, "no cascaded {}: {}", absent, txt);
    }
    assert!(!txt.contains("\"fix\""), "no fix patch for mixed errors: {}", txt);
    let lines = ["\"line\":10,", "\"line\":11,", "\"line\":12,", "\"line\":13,", "\"line\":14,", "\"line\":15,", "\"line\":16,", "\"line\":17,", "\"line\":18,", "\"line\":19,", "\"line\":20,"];
    for l in lines {
        assert!(txt.contains(l), "missing error line {}: {}", l, txt);
    }
    assert!(!txt.contains("\"line\":21,") && !txt.contains("\"line\":22,"), "uses of errored locals produce no cascades: {}", txt);
}

#[test]
fn formatter_float_edge_comments_idempotence() {
    let work = work_dir("g4-fmt-edge");
    let messy = r#"# header comment


fn pick(x: Float) -> Float { # fn comment
  match x {
    1.50 => return 1.5, # trailing comment
    -0.0 => return 0.0,
    1e20 => return 2.0,
    _ => return x,
  }
}


fn main() {
  let xs: [Float] = [1.50, 1e3, 1e20, -0.0,]
  xs.sort()
  let _ = pick(xs[0])
}
"#;
    let formatted = fmt_canonical(&work, "edge.kriv", messy);
    assert!(formatted.contains("# header comment"), "header comment kept: {}", formatted);
    assert!(formatted.contains("fn pick(x: Float) -> Float {  # fn comment"), "inline comment kept: {}", formatted);
    assert!(formatted.contains("1.5 => {\n      return 1.5  # trailing comment\n    },"), "pattern comment canonical: {}", formatted);
    assert!(formatted.contains("-0.0 => {"), "negative zero pattern canonical: {}", formatted);
    assert!(formatted.contains("1.0e+20 => {"), "large pattern canonical: {}", formatted);
    assert!(formatted.contains("let xs: [Float] = [1.5, 1000.0, 1.0e+20, -0.0]"), "list canonical: {}", formatted);
    assert!(formatted.ends_with('\n'), "final newline");
    for line in formatted.lines() {
        assert_eq!(line.trim_end(), line, "no trailing spaces: {:?}", line);
    }
    let twice = fmt_text(&work, "edge.kriv", &formatted);
    assert_eq!(twice, formatted, "formatting twice must be identical");
}

#[test]
fn v0_gating_and_v0_spec_catalog_frozen() {
    let work = work_dir("g4-v0-frozen-spec");
    let cases: &[&str] = &[
        "fn main() {\n  let x: Float = 1\n}\n",
        "fn main() {\n  let x = 1.5\n}\n",
        "fn main() {\n  let x = math.abs(1.0)\n}\n",
        "fn main() {\n  let x = \"a\".is_digit()\n}\n",
        "fn main() {\n  let x = Json.Float(1)\n}\n",
        "fn main() {\n  let xs: [Bool] = [true]\n  xs.sort()\n}\n",
    ];
    for (i, src) in cases.iter().enumerate() {
        let name = format!("v0-{}.kriv", i);
        fs::write(work.join(&name), src).unwrap();
        let out = run_v0(&["check", "--json", &name], &work);
        assert_eq!(out.status.code(), Some(1), "v0 must reject {}", name);
        let txt = stdout(&out);
        for code in ["KRV-E362", "KRV-R010"] {
            assert!(!txt.contains(code), "v0 must not know {}: {}", code, txt);
        }
    }
    let out = run_v0(&["spec"], &work);
    assert!(out.status.success(), "v0 spec failed: {}", stderr(&out));
    let txt = stdout(&out);
    for absent in ["KRV-E362", "KRV-R010", "Json.Float", "| Float(Float)", "str.from_float", "math.abs", "String.is_digit", "String.code_point"] {
        assert!(!txt.contains(absent), "v0 spec must not include {}", absent);
    }
    let v0_reference = read_repo("spec/reference.md");
    assert!(!v0_reference.contains("Float"), "v0 reference has no Float");
    let v0_stdlib = read_repo("spec/stdlib.md");
    let sigs = v0_stdlib.lines().filter(|l| l.starts_with("- `")).count();
    assert_eq!(sigs, 54, "frozen v0 stdlib signature lines");
    let v0_spec_stdlib = stdout(&run_v0(&["spec"], &work));
    assert!(!v0_spec_stdlib.contains("is_alphanumeric"), "v0 stdlib has no new String helpers");
}

#[test]
fn example_program_test_and_formatter_roundtrip() {
    let work = work_dir("g4-example");
    let src = repo_root().join("examples/v1-numbers-text");
    let names = ["metrics.kriv", "app.kriv"];
    for name in names {
        let text = fs::read_to_string(src.join(name)).expect("read example");
        fs::write(work.join(name), &text).unwrap();
        let check = run_v1(&["fmt", "--check", name], &work);
        assert!(check.status.success(), "{} must be formatter-canonical: {}{}", name, stdout(&check), stderr(&check));
        let formatted = fmt_text(&work, name, &text);
        assert_eq!(formatted, text, "{} format output must equal the file", name);
        let again = fmt_text(&work, name, &formatted);
        assert_eq!(again, formatted, "{} formatting twice must change nothing", name);
    }
    let normal = test_ok(&work, "app.kriv", &fs::read_to_string(work.join("app.kriv")).unwrap());
    for name in ["float numbers and math", "text helpers and code points", "float JSON and sorting"] {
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
    let orig = fs::read_to_string(src.join("app.kriv")).unwrap();
    assert_eq!(orig, text, "example file in the repo must not change");
}

#[test]
fn generated_tables_and_v1_verifier_check() {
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
    assert!(vtxt.contains("checks passed"), "v1 verify summary: {}", vtxt);
    assert!(vtxt.contains("v1 catalog table: generated catalog_v1.rs matches"), "catalog check ran: {}", vtxt);
    assert!(vtxt.contains("v1 counts ledger: generated counts.md matches"), "counts check ran: {}", vtxt);
    assert!(vtxt.contains("v1 stdlib table: generated stdlib_v1.rs matches"), "stdlib check ran: {}", vtxt);
    assert!(vtxt.contains("v1 no-fix list: generated doc matches the v1 catalog"), "no-fix check ran: {}", vtxt);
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
}
