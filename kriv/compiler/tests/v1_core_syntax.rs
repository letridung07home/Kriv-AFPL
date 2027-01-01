//! v1 Phase 1 tests for the G1 core syntax set: `while`, bare statement
//! `match` arms, `from` names, and `?.`/`??`/`?:`. The default `kriv` binary
//! keeps v0 rules.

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

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn run_bin(bin: &str, args: &[&str], cwd: &Path) -> Output {
    Command::new(bin).args(args).current_dir(cwd).output().expect("run compiler")
}

fn run_v1(args: &[&str], cwd: &Path) -> Output {
    run_bin(v1(), args, cwd)
}

fn run_v0(args: &[&str], cwd: &Path) -> Output {
    run_bin(v0(), args, cwd)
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
// while (11 tests)
// ---------------------------------------------------------------------------

#[test]
fn while_true_and_false_paths() {
    let work = work_dir("v1-while-paths");
    let report = test_ok(
        &work,
        "app.kriv",
        r#"fn count(n: Int) -> Int {
  let i = 0
  while i < n {
    i = i + 1
  }
  return i
}

fn none() -> Int {
  let n = 0
  let hits = 0
  while false {
    hits = hits + 1
  }
  return hits
}

test "while paths" {
  expect count(0) == 0
  expect count(3) == 3
  expect none() == 0
}
"#,
    );
    assert!(report.contains("1 test(s): 1 passed"), "report: {}", report);
}

#[test]
fn while_mutates_locals_and_shared_values() {
    let work = work_dir("v1-while-mutate");
    test_ok(
        &work,
        "app.kriv",
        r#"type Box = { value: Int }

fn bump(b: Box, n: Int) -> Int {
  let steps = 0
  while steps < n {
    b.value = b.value + 2
    steps = steps + 1
  }
  return b.value
}

fn fill(xs: [Int], n: Int) {
  let i = 0
  while i < n {
    xs.push(i * 10)
    i = i + 1
  }
}

test "while mutation" {
  let b = Box { value: 1 }
  expect bump(b, 3) == 7
  expect b.value == 7
  let xs = [1]
  fill(xs, 3)
  expect xs == [1, 0, 10, 20]
}
"#,
    );
}

#[test]
fn while_condition_evaluated_once_per_iteration() {
    let work = work_dir("v1-while-condition-once");
    test_ok(
        &work,
        "app.kriv",
        r#"fn step(log: [Int], limit: Int) -> Bool {
  log.push(1)
  return log.len < limit
}

test "condition once per test" {
  let log: [Int] = []
  let turns = 0
  while step(log, 3) {
    turns = turns + 1
  }
  expect turns == 2
  expect log.len == 3

  let log2: [Int] = []
  while step(log2, 1) {
    log2.push(99)
  }
  expect log2 == [1]
}
"#,
    );
}

#[test]
fn while_condition_errors_e305_and_e306_with_fix() {
    let work = work_dir("v1-while-cond-errors");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn bad(n: Int) {
  while n {
  }
}

fn nullable(x: Bool | Null) {
  while x {
  }
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E305"), 1, "expected one E305: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E306"), 1, "expected one E306: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 2, "only E305/E306: {}", txt);
    assert!(
        txt.contains("\"message\":\"condition must be Bool, found Int\""),
        "bad E305 message: {}",
        txt
    );
    assert!(txt.contains("\"state\":\"no-fix\""), "E305 must be no-fix: {}", txt);
    assert!(txt.contains("\"found\":\"Int\""), "bad E305 found: {}", txt);
    assert!(
        txt.contains("\"needed\":\"Bool expression\""),
        "bad E305 needed: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"fix\"") && txt.contains("\"code\":\"KRV-E306\""),
        "E306 must be fix: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"nullable condition must be Bool; add a null check\""),
        "bad E306 message: {}",
        txt
    );
    assert!(txt.contains("\"found\":\"x\""), "bad E306 found: {}", txt);
    assert!(txt.contains("\"needed\":\"x != null\""), "bad E306 needed: {}", txt);
    assert!(
        txt.contains("\"old\":\"x\",\"new\":\"x != null\""),
        "E306 fix must add the null check: {}",
        txt
    );
}

#[test]
fn while_nested_loops_with_break_and_continue() {
    let work = work_dir("v1-while-nested");
    test_ok(
        &work,
        "app.kriv",
        r#"fn run(n: Int) -> Int {
  let total = 0
  let i = 0
  while i < n {
    i = i + 1
    if i == 2 {
      continue
    }
    for j in 0..4 {
      if j == 1 {
        continue
      }
      if j == 3 {
        break
      }
      total = total + 10
    }
    if i == 4 {
      break
    }
  }
  return total
}

fn nested_while() -> Int {
  let count = 0
  let outer = 0
  while outer < 2 {
    outer = outer + 1
    let inner = 0
    while inner < 3 {
      inner = inner + 1
      if inner == 2 {
        continue
      }
      count = count + 1
    }
  }
  return count
}

test "nested loops" {
  expect run(6) == 60
  expect run(1) == 20
  expect nested_while() == 4
}
"#,
    );
}

#[test]
fn while_return_paths_need_return() {
    let work = work_dir("v1-while-return-paths");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn missing(n: Int) -> Int {
  while n > 0 {
    n = n - 1
  }
}

fn while_true() -> Int {
  while true {
    return 1
  }
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E303"), 2, "expected two E303: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 2, "only E303: {}", txt);
    assert!(
        txt.contains("\"message\":\"function can finish without returning Int\""),
        "bad E303 message: {}",
        txt
    );
    assert!(txt.contains("\"found\":\"end of function\""), "bad E303 found: {}", txt);
    assert!(txt.contains("\"needed\":\"return Int\""), "bad E303 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E303 must be no-fix: {}", txt);

    check_ok(
        &work,
        "ok.kriv",
        r#"fn present(n: Int) -> Int {
  while n > 0 {
    n = n - 1
  }
  return n
}

fn returning(n: Int) -> Int {
  while n > 0 {
    if n == 2 {
      return n
    }
    n = n - 1
  }
  return 0
}
"#,
    );
}

#[test]
fn while_needs_from_body_unreachable_and_unused_capability() {
    let work = work_dir("v1-while-needs");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn unreachable(n: Int) -> Int {
  let i = 0
  while i < n {
    break
    time.sleep(1)
    i = i + 1
  }
  return i
}

fn declared(n: Int) -> Int needs { time } {
  while time.now_ms() < 0 {
    return 1
  }
  return 0
}

fn unused(n: Int) -> Int needs { time } {
  while n > 0 {
    n = n - 1
  }
  return n
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E204"), 1, "expected one E204: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E205"), 1, "expected one E205: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 2, "only E204/E205: {}", txt);
    assert!(
        txt.contains("\"message\":\"unreachable calls time.sleep, which needs time. unreachable does not list it.\""),
        "missing needs from code after break: {}",
        txt
    );
    assert!(
        txt.contains("\"old\":\"{\",\"new\":\"needs { time } {\""),
        "E204 must add the needs clause: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"unused lists time, but nothing in it needs time.\""),
        "bad E205 message: {}",
        txt
    );
    assert!(
        txt.contains("\"old\":\" needs { time }\",\"new\":\"\""),
        "E205 must remove the unused clause: {}",
        txt
    );
}

#[test]
fn while_formatter_output_and_idempotence() {
    let work = work_dir("v1-while-fmt");
    let source = "fn f( n : Int ) -> Int {\n  while n>0 {\n    n=n-1\n  }\n  return n\n}\n";
    let expected = "fn f(n: Int) -> Int {\n  while n > 0 {\n    n = n - 1\n  }\n  return n\n}\n";
    let formatted = fmt_text(&work, "app.kriv", source);
    assert_eq!(formatted, expected, "unexpected while formatting");
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatting twice must give the same text");
    let chk = run_v1(&["fmt", "--check", "app.kriv"], &work);
    assert!(chk.status.success(), "fmt --check failed: {}", stdout(&chk));
    check_clean(&work, "app.kriv");
}

#[test]
fn while_malformed_headers_report_e007() {
    let work = work_dir("v1-while-malformed");
    let txt = check_err(&work, "missing_block.kriv", "fn f(n: Int) {\n  while n < 1\n}\n");
    assert!(txt.contains("KRV-E007"), "missing block must be E007: {}", txt);
    assert!(
        txt.contains("\"message\":\"expected `{`, found }\""),
        "bad missing-block message: {}",
        txt
    );
    assert!(!txt.contains("KRV-E344"), "v1 must not report E344: {}", txt);
    assert!(!txt.contains("KRV-E001"), "no E001 expected: {}", txt);

    let txt = check_err(&work, "top_level.kriv", "while true {\n}\n");
    assert!(txt.contains("KRV-E007"), "top-level while must be E007: {}", txt);
    assert!(
        txt.contains("\"message\":\"expected top-level declaration, found while\""),
        "bad top-level message: {}",
        txt
    );
    assert!(!txt.contains("KRV-E344"), "v1 must not report E344: {}", txt);
}

#[test]
fn while_keyword_e344_absent_in_v1_and_v0_frozen() {
    let work = work_dir("v1-while-e344");
    let source = "fn f(n: Int) -> Int {\n  let i = 0\n  while i < n {\n    i = i + 1\n  }\n  return i\n}\n";
    fs::write(work.join("app.kriv"), source).unwrap();
    let v1_out = run_v1(&["check", "--json", "app.kriv"], &work);
    assert!(
        v1_out.status.success(),
        "v1 must accept while: {}{}",
        stdout(&v1_out),
        stderr(&v1_out)
    );
    assert_eq!(stdout(&v1_out).trim(), "[]");

    let v0_out = run_v0(&["check", "--json", "app.kriv"], &work);
    assert_eq!(v0_out.status.code(), Some(1), "v0 must still reject while");
    assert_eq!(
        stdout(&v0_out).trim(),
        r#"[{"code":"KRV-E344","file":"app.kriv","line":3,"column":3,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}]"#,
        "v0 while error changed"
    );

    let spec = run_v1(&["spec"], &work);
    assert!(spec.status.success(), "kriv-v1 spec failed: {}", stderr(&spec));
    assert!(!stdout(&spec).contains("KRV-E344"), "v1 spec must not list E344");
    assert!(stdout(&spec).contains("- `KRV-E333` no-fix — `{keyword} is only allowed inside a loop`"));
}

#[test]
fn while_break_continue_e333_needed_text_v1_and_v0() {
    let work = work_dir("v1-while-e333");
    let source = "fn f() {\n  break\n  continue\n}\n";
    fs::write(work.join("app.kriv"), source).unwrap();
    let v1_out = run_v1(&["check", "--json", "app.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1));
    let txt = stdout(&v1_out);
    assert_eq!(code_count(&txt, "KRV-E333"), 2, "expected two E333: {}", txt);
    assert!(
        txt.contains("\"message\":\"break is only allowed inside a loop\""),
        "bad break message: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"continue is only allowed inside a loop\""),
        "bad continue message: {}",
        txt
    );
    assert!(txt.contains("\"found\":\"break\""), "bad break found: {}", txt);
    assert!(txt.contains("\"found\":\"continue\""), "bad continue found: {}", txt);
    assert!(
        txt.contains("\"needed\":\"inside `for` or `while`\""),
        "v1 E333 needed changed: {}",
        txt
    );
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 2, "only E333: {}", txt);

    let v0_out = run_v0(&["check", "--json", "app.kriv"], &work);
    assert_eq!(v0_out.status.code(), Some(1));
    let v0_txt = stdout(&v0_out);
    assert!(
        !v0_txt.contains("inside `for` or `while`") && v0_txt.contains("\"needed\":\"inside `for`\""),
        "v0 E333 needed changed: {}",
        v0_txt
    );
}

// ---------------------------------------------------------------------------
// Bare statement match arms (6 tests)
// ---------------------------------------------------------------------------

#[test]
fn match_statement_arms_return_return_value_fail_and_if_chain() {
    let work = work_dir("v1-match-forms");
    test_ok(
        &work,
        "app.kriv",
        r#"fn classify(x: Int) -> Int {
  let out = 0
  match x {
    0 => if x == 0 { out = 1 } else { out = 2 },
    _ => if x > 10 { out = 1 } else if x > 5 { out = 2 } else { out = 3 },
  }
  return out
}

fn pick(x: Int) -> Int {
  match x {
    0 => return 10,
    1 => return 20,
    _ => fail "bad",
  }
}

fn early(x: Int) {
  match x {
    0 => return,
    _ => fail "stop",
  }
}

test "statement match arms" {
  expect classify(0) == 1
  expect classify(11) == 1
  expect classify(6) == 2
  expect classify(3) == 3
  expect classify(-1) == 3
  expect pick(0) == 10
  expect pick(1) == 20
  expect_fail pick(2), "bad"
  early(0)
  expect_fail early(1), "stop"
}
"#,
    );
}

#[test]
fn match_statement_arms_mixed_forms_and_optional_trailing_comma() {
    let work = work_dir("v1-match-mixed");
    test_ok(
        &work,
        "app.kriv",
        r#"fn pick(x: Int) -> Int {
  match x {
    0 => {
      let y = 3
      return y
    },
    1 => return 4,
    _ => 5,
  }
  return 0
}

fn two(x: Int) -> Int {
  match x {
    0 => return 7,
    _ => return 8
  }
}

fn block_last(x: Int) -> Int {
  match x {
    0 => return 9,
    _ => {
      return 10
    }
  }
}

test "mixed arms" {
  expect pick(0) == 3
  expect pick(1) == 4
  expect pick(2) == 0
  expect two(0) == 7
  expect two(1) == 8
  expect block_last(0) == 9
  expect block_last(1) == 10
}
"#,
    );
}

#[test]
fn match_statement_arms_nested_blocks_and_later_declarations() {
    let work = work_dir("v1-match-nested");
    test_ok(
        &work,
        "app.kriv",
        r#"fn deep(x: Int) -> Int {
  match x {
    0 => if x == 0 {
      match x {
        0 => return 9,
        _ => return 10,
      }
    } else {
      return 10
    },
    _ => {
      let y = 0
      while y < 3 {
        y = y + 1
      }
      match y {
        3 => return 11,
        _ => return 12,
      }
    },
  }
}

fn after() -> Int {
  return 1
}

test "nested statement matches" {
  expect deep(0) == 9
  expect deep(5) == 11
  expect after() == 1
}
"#,
    );
}

#[test]
fn match_statement_exhaustiveness_and_return_paths() {
    let work = work_dir("v1-match-paths");
    let txt = check_err(
        &work,
        "app.kriv",
        r#"fn literal(x: Int) -> Int {
  match x {
    0 => return 1,
  }
}

fn falls_through(x: Int) -> Int {
  match x {
    0 => return 1,
    _ => {
      let z = 2
    },
  }
}

type U = A | B

fn union(u: U) -> Int {
  match u {
    U.A => return 1,
  }
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E313"), 2, "expected two E313: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E303"), 1, "expected one E303: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 3, "only E313/E303: {}", txt);
    assert!(
        txt.contains("\"message\":\"match is not exhaustive; missing `_`\""),
        "bad literal E313: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"match without `_`\"") && txt.contains("\"needed\":\"a catch-all arm `_`\""),
        "bad literal E313 fields: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"match is not exhaustive; missing B\""),
        "bad union E313: {}",
        txt
    );
    assert!(
        txt.contains("\"found\":\"missing B\"") && txt.contains("\"needed\":\"arms covering all variants\""),
        "bad union E313 fields: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"function can finish without returning Int\""),
        "missing return path E303: {}",
        txt
    );
}

#[test]
fn match_block_arm_in_value_position_e316_and_bare_keywords_e007() {
    let work = work_dir("v1-match-value");
    let txt = check_err(
        &work,
        "block.kriv",
        r#"fn f(x: Int) -> Int {
  let y = match x {
    0 => { return 1 },
    _ => 2,
  }
  return y
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E316"), 1, "expected one E316: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 1, "only E316: {}", txt);
    assert!(
        txt.contains("\"state\":\"no-fix\"") && txt.contains("\"message\":\"match block in value position\""),
        "bad E316: {}",
        txt
    );
    assert!(txt.contains("\"found\":\"{ return 1 }\""), "bad E316 found: {}", txt);
    assert!(txt.contains("\"needed\":\"expression arm\""), "bad E316 needed: {}", txt);

    for (name, arm, found) in [
        ("return.kriv", "0 => return 1,", "return"),
        ("fail.kriv", "0 => fail \"x\",", "fail"),
        ("if.kriv", "0 => if x > 0 { 1 } else { 2 },", "if"),
    ] {
        let txt = check_err(
            &work,
            name,
            &format!(
                "fn f(x: Int) -> Int {{\n  let y = match x {{\n    {}\n    _ => 2,\n  }}\n  return y\n}}\n",
                arm
            ),
        );
        assert!(code_count(&txt, "KRV-E007") >= 1, "{} must be E007: {}", name, txt);
        assert!(
            txt.contains(&format!("\"message\":\"expected expression, found {}\"", found)),
            "{} must report expected expression, found {}: {}",
            name,
            found,
            txt
        );
        assert!(!txt.contains("KRV-E316"), "{} must not be a block arm: {}", name, txt);
        assert!(!txt.contains("KRV-E343"), "KRV-E343 is retired: {}", txt);
    }
}

#[test]
fn match_statement_arm_formatter_canonical_and_idempotent() {
    let work = work_dir("v1-match-fmt");
    let source = "fn f(x: Int) -> Int {\n  match x {\n    0=>return 1\n    1=>fail \"x\",\n    2=>if x > 0 { return 2 } else { return 3 },\n    _=>{ return 4 },\n  }\n}\n\nfn g(x: Int) -> Int {\n  return match x {\n    0 => 1,\n    _ => 2,\n  }\n}\n";
    let expected = "fn f(x: Int) -> Int {\n  match x {\n    0 => {\n      return 1\n    },\n    1 => {\n      fail \"x\"\n    },\n    2 => {\n      if x > 0 {\n        return 2\n      } else {\n        return 3\n      }\n    },\n    _ => {\n      return 4\n    },\n  }\n}\n\nfn g(x: Int) -> Int {\n  return match x {\n    0 => 1,\n    _ => 2,\n  }\n}\n";
    let formatted = fmt_text(&work, "app.kriv", source);
    assert_eq!(formatted, expected, "unexpected statement-match formatting");
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatting twice must give the same text");
    let chk = run_v1(&["fmt", "--check", "app.kriv"], &work);
    assert!(chk.status.success(), "fmt --check failed: {}", stdout(&chk));
    check_clean(&work, "app.kriv");
}

// ---------------------------------------------------------------------------
// from names (7 tests)
// ---------------------------------------------------------------------------

#[test]
fn from_as_struct_and_variant_field_and_literals() {
    let work = work_dir("v1-from-fields");
    let report = test_ok(
        &work,
        "app.kriv",
        r#"type P = { from: Int, to: Int }
type R = Ok { from: Int } | Err { from: String }

fn make(from: Int, to: Int) -> P {
  return P { from: from, to: to }
}

fn field(p: P) -> Int {
  p.from = p.from + 10
  return p.from
}

fn ok_value(r: R) -> Int {
  match r {
    R.Ok { from } => {
      return from
    },
    R.Err { from: msg } => {
      return msg.len
    },
  }
}

fn err_text(r: R) -> String {
  match r {
    R.Ok { from: _ } => {
      return "ok"
    },
    R.Err { from: msg } => {
      return msg
    },
  }
}

test "from field names" {
  let p = make(2, 5)
  expect p.from == 2
  expect p.to == 5
  expect field(p) == 12
  expect p.from == 12
  let op: P | Null = p
  expect (op?.from ?? 0) == 12
  expect ok_value(R.Ok { from: 7 }) == 7
  expect ok_value(R.Err { from: "abc" }) == 3
  expect err_text(R.Err { from: "oops" }) == "oops"
}
"#,
    );
    assert!(report.contains("1 test(s): 1 passed"), "report: {}", report);
}

#[test]
fn from_as_parameter_local_shadowing_and_for_variable() {
    let work = work_dir("v1-from-locals");
    test_ok(
        &work,
        "app.kriv",
        r#"fn shift(from: Int, to: Int) -> Int {
  let total = from
  let from = 1
  from = from + 2
  total = total + from
  if total > 0 {
    let from = 10
    total = total + from
  }
  for from in 0..to {
    total = total + from
  }
  return total
}

fn later(from: Bool) -> Bool {
  let result = not from
  return result
}

fn sum_list(items: [Int]) -> Int {
  let total = 0
  for from in items {
    total = total + from
  }
  return total
}

test "from parameter and locals" {
  expect shift(4, 3) == 20
  expect later(true) == false
  expect sum_list([1, 2, 3]) == 6
}
"#,
    );
}

#[test]
fn from_as_match_binding_and_pattern_field() {
    let work = work_dir("v1-from-bindings");
    test_ok(
        &work,
        "app.kriv",
        r#"type R = Ok { from: Int, count: Int } | Err { from: String }

fn double(n: Int) -> Int {
  match n {
    from => {
      return from + from
    },
  }
}

fn next_ok(r: R) -> Int {
  let value = match r {
    R.Ok { from, count } => from + count,
    R.Err { from: msg } => msg.len,
  }
  return value
}

fn named(r: R) -> Int {
  match r {
    R.Ok { from: value, count: _ } => return value,
    R.Err { from: msg } => return msg.len,
  }
}

test "from bindings" {
  expect double(21) == 42
  expect next_ok(R.Ok { from: 4, count: 1 }) == 5
  expect next_ok(R.Err { from: "xy" }) == 2
  expect named(R.Ok { from: 9, count: 3 }) == 9
  expect named(R.Err { from: "abc" }) == 3
}
"#,
    );
}

#[test]
fn from_imports_parse_and_missing_from_recovery_unchanged() {
    let work = work_dir("v1-from-imports");
    fs::write(
        work.join("util.kriv"),
        "fn value() -> Int {\n  return 5\n}\n",
    )
    .unwrap();
    let report = test_ok(
        &work,
        "main.kriv",
        r#"import { value } from "./util.kriv"

fn use_from(from: Int) -> Int {
  return value() + from
}

test "imports keep from clause" {
  expect use_from(2) == 7
}
"#,
    );
    assert!(report.contains("1 test(s): 1 passed"), "report: {}", report);

    fs::write(
        work.join("missing.kriv"),
        "import { value } \"./util.kriv\"\n\nfn f() -> Int {\n  return value()\n}\n",
    )
    .unwrap();
    let v1_out = run_v1(&["check", "--json", "missing.kriv"], &work);
    let v0_out = run_v0(&["check", "--json", "missing.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1), "missing import `from` must fail");
    assert_eq!(stdout(&v1_out), stdout(&v0_out), "missing-`from` import recovery changed");
    assert!(
        stdout(&v1_out).contains(r#""message":"expected `from`, found \"./util.kriv\"""#),
        "expected the v0 missing-`from` error: {}",
        stdout(&v1_out)
    );
}

#[test]
fn reserved_from_positions_still_fail_in_v1() {
    let work = work_dir("v1-from-reserved");
    fs::write(work.join("util.kriv"), "fn value() -> Int {\n  return 1\n}\n").unwrap();

    fs::write(work.join("fn_name.kriv"), "fn from(x: Int) -> Int {\n  return x\n}\n").unwrap();
    let v1_out = run_v1(&["check", "--json", "fn_name.kriv"], &work);
    let v0_out = run_v0(&["check", "--json", "fn_name.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1));
    assert_eq!(stdout(&v1_out), stdout(&v0_out), "top-level fn from changed");
    assert!(
        stdout(&v1_out).contains("expected function name, found from"),
        "fn from must stay a syntax error: {}",
        stdout(&v1_out)
    );

    fs::write(work.join("type_name.kriv"), "type from = { x: Int }\n").unwrap();
    let v1_out = run_v1(&["check", "--json", "type_name.kriv"], &work);
    let v0_out = run_v0(&["check", "--json", "type_name.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1));
    assert_eq!(stdout(&v1_out), stdout(&v0_out), "top-level type from changed");
    assert!(
        stdout(&v1_out).contains("expected type name, found from"),
        "type from must stay a syntax error: {}",
        stdout(&v1_out)
    );

    fs::write(work.join("variant.kriv"), "type R = from | Ok\n").unwrap();
    let v1_out = run_v1(&["check", "--json", "variant.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1));
    assert!(
        stdout(&v1_out).contains("expected variant name, found from"),
        "variant from must stay a syntax error: {}",
        stdout(&v1_out)
    );

    fs::write(
        work.join("import_item.kriv"),
        "import { from } from \"./util.kriv\"\n\nfn g() {\n  let x = 1\n}\n",
    )
    .unwrap();
    let v1_out = run_v1(&["check", "--json", "import_item.kriv"], &work);
    let v0_out = run_v0(&["check", "--json", "import_item.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1));
    assert_eq!(stdout(&v1_out), stdout(&v0_out), "import item from changed");
    assert!(
        stdout(&v1_out).contains("expected import name, found from"),
        "import item from must stay a syntax error: {}",
        stdout(&v1_out)
    );

    fs::write(work.join("type_pos.kriv"), "fn g(x: from) {\n  let y: from = x\n}\n").unwrap();
    let v1_out = run_v1(&["check", "--json", "type_pos.kriv"], &work);
    let v0_out = run_v0(&["check", "--json", "type_pos.kriv"], &work);
    assert_eq!(v1_out.status.code(), Some(1));
    assert_eq!(stdout(&v1_out), stdout(&v0_out), "type position from changed");
    assert!(
        stdout(&v1_out).contains("expected type, found from"),
        "type position from must stay a syntax error: {}",
        stdout(&v1_out)
    );
}

#[test]
fn v0_still_rejects_from_names() {
    let work = work_dir("v1-from-v0-stays");
    let source = r#"type P = { from: Int }

fn f(from: Int) -> Int {
  let from = from + 1
  return from
}
"#;
    fs::write(work.join("app.kriv"), source).unwrap();
    let v1_out = run_v1(&["check", "--json", "app.kriv"], &work);
    assert!(
        v1_out.status.success(),
        "v1 must accept from names: {}{}",
        stdout(&v1_out),
        stderr(&v1_out)
    );
    let v0_out = run_v0(&["check", "--json", "app.kriv"], &work);
    assert_eq!(v0_out.status.code(), Some(1), "v0 must still reject from names");
    let text = stdout(&v0_out);
    assert!(
        text.contains("expected field name, found from"),
        "v0 must report the field name error: {}",
        text
    );
    assert!(
        text.contains("expected parameter name, found from"),
        "v0 must report the parameter name error: {}",
        text
    );
}

#[test]
fn from_formatter_and_idempotence() {
    let work = work_dir("v1-from-fmt");
    fs::write(
        work.join("util.kriv"),
        "fn alpha() -> Int {\n  return 1\n}\n\nfn beta() -> Int {\n  return 2\n}\n",
    )
    .unwrap();
    let source = "import { beta, alpha } from \"./util.kriv\"\n\ntype P = { from: Int, to: Int }\n\ntype R = Ok { from: Int } | Err { from: String }\n\nfn shift(from: Int, to: Int) -> Int {\n  let p=P { from: from, to: to }\n  let total=p.from\n  let from=1\n  from=from+p.from\n  total=total+from\n  for from in 0..to {\n    total=total+from\n  }\n  let r=R.Ok { from: total }\n  match r {\n    R.Ok { from } => {\n      return from\n    },\n    R.Err { from: msg } => {\n      return msg.len\n    },\n  }\n}\n\nfn sum_list(from: [Int]) -> Int {\n  let total = 0\n  for from in from {\n    total = total + from\n  }\n  return total\n}\n\ntest \"fmt\" {\n  expect shift(2, 3) == 8\n  expect sum_list([1, 2]) == 3\n}\n";
    let formatted = fmt_text(&work, "app.kriv", source);
    for needle in [
        "import { alpha, beta } from \"./util.kriv\"",
        "type P = { from: Int, to: Int }",
        "type R = Ok { from: Int } | Err { from: String }",
        "fn shift(from: Int, to: Int) -> Int {",
        "let p = P { from: from, to: to }",
        "let total = p.from",
        "let from = 1",
        "from = from + p.from",
        "total = total + from",
        "for from in 0..to {",
        "let r = R.Ok { from: total }",
        "R.Ok { from } => {",
        "R.Err { from: msg } => {",
        "fn sum_list(from: [Int]) -> Int {",
        "for from in from {",
    ] {
        assert!(formatted.contains(needle), "formatted output missing {needle:?}:\n{formatted}");
    }
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatting twice must give the same text");
    let check = run_v1(&["fmt", "--check", "app.kriv"], &work);
    assert!(check.status.success(), "fmt --check must pass: {}", stdout(&check));
    check_clean(&work, "app.kriv");
    let test = run_v1(&["test", "app.kriv"], &work);
    assert!(
        test.status.success(),
        "kriv-v1 test failed after formatting: {}{}",
        stdout(&test),
        stderr(&test)
    );
}

// ---------------------------------------------------------------------------
// Null forms (10 tests)
// ---------------------------------------------------------------------------

#[test]
fn safe_access_types_and_errors() {
    let work = work_dir("v1-null-safe-types");

    let txt = check_err(&work, "e349_int.kriv", "fn f(x: Int) -> Int {\n  let y = x?.value\n  return 0\n}\n");
    assert_eq!(code_count(&txt, "KRV-E349"), 1, "expected one E349: {}", txt);
    assert!(!txt.contains("KRV-E307"), "E349 must not cascade an E307: {}", txt);
    assert!(
        txt.contains("\"message\":\"?. needs a nullable base, found Int\""),
        "bad E349 message: {}",
        txt
    );
    assert!(txt.contains("\"found\":\"Int\""), "bad E349 found: {}", txt);
    assert!(txt.contains("\"needed\":\"Int | Null\""), "bad E349 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E349 must be no-fix: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 1, "only E349: {}", txt);

    let txt = check_err(&work, "e349_null.kriv", "fn f() -> Int {\n  let n = null\n  let y = n?.value\n  return 0\n}\n");
    assert_eq!(code_count(&txt, "KRV-E349"), 1, "expected one E349: {}", txt);
    assert!(
        txt.contains("\"message\":\"?. needs a nullable base, found Null\""),
        "bad E349 Null message: {}",
        txt
    );
    assert!(
        txt.contains("\"needed\":\"`T | Null` (where `T` is a value type)\""),
        "bad E349 Null needed: {}",
        txt
    );

    let txt = check_err(&work, "e349_struct.kriv", "type P = { x: Int }\nfn f(p: P) -> Int {\n  let y = p?.x\n  return 0\n}\n");
    assert_eq!(code_count(&txt, "KRV-E349"), 1, "expected one E349: {}", txt);
    assert!(txt.contains("\"needed\":\"P | Null\""), "bad E349 struct needed: {}", txt);

    let txt = check_err(&work, "e307_str.kriv", "fn f(s: String | Null) -> Int {\n  let n = s?.bogus\n  return 0\n}\n");
    assert_eq!(code_count(&txt, "KRV-E307"), 1, "expected E307: {}", txt);
    assert!(txt.contains("\"message\":\"String has no member bogus\""), "bad E307 message: {}", txt);
    assert!(txt.contains("\"found\":\".bogus\""), "bad E307 found: {}", txt);

    let txt = check_err(&work, "e307_json.kriv", "fn f(j: Json | Null) -> Null {\n  let x = j?.name\n  return null\n}\n");
    assert_eq!(code_count(&txt, "KRV-E307"), 1, "expected E307 on Json: {}", txt);
    assert!(txt.contains("\"message\":\"Json has no member name\""), "bad Json E307: {}", txt);

    let txt = check_err(&work, "index_errors.kriv", "fn f(xs: [Int] | Null, b: Int | Null, j: Json | Null) -> Null {\n  let a = xs?.[\"x\"]\n  let c = b?.[0]\n  let d = j?.[0]\n  return null\n}\n");
    assert_eq!(code_count(&txt, "KRV-E320"), 1, "expected E320: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E321"), 2, "expected two E321: {}", txt);
    assert!(txt.contains("\"message\":\"index must be Int, found String\""), "bad E320: {}", txt);
    assert!(txt.contains("\"message\":\"Int is not indexable\""), "bad E321 Int: {}", txt);
    assert!(txt.contains("\"message\":\"Json is not indexable\""), "bad E321 Json: {}", txt);

    let txt = check_err(&work, "call_errors.kriv", "fn f(xs: [Int] | Null, ys: [[Int]] | Null, s: String | Null) -> Null {\n  s?.slice(1)\n  ys?.sort()\n  xs?.push(\"a\")\n  return null\n}\n");
    assert_eq!(code_count(&txt, "KRV-E322"), 1, "expected E322: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E332"), 1, "expected E332: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 1, "expected E323: {}", txt);
    assert!(txt.contains("\"message\":\"String.slice takes 2 argument(s), found 1\""), "bad E322: {}", txt);
    assert!(txt.contains("\"message\":\"sort is not available on [[Int]]\""), "bad E332: {}", txt);
    assert!(txt.contains("\"message\":\"argument 1 of List.push has type Int, found String\""), "bad E323: {}", txt);

    let txt = check_err(&work, "plain_after_safe.kriv", "fn f(m: Map<String> | Null) -> Int {\n  let s = m?.get(\"a\")\n  let n = s.len\n  return 0\n}\n");
    assert_eq!(code_count(&txt, "KRV-E324"), 1, "expected E324: {}", txt);
    assert!(txt.contains("is nullable here; String is needed"), "bad E324: {}", txt);

    check_ok(
        &work,
        "no_result_value.kriv",
        "fn f(xs: [Int] | Null, m: Map<Int> | Null) -> Null {\n  let y: Null = xs?.push(1)\n  let s: Null = xs?.sort()\n  let t: Null = m?.set(\"a\", 1)\n  return xs?.insert(0, 2)\n}\n",
    );

    let txt = check_err(&work, "assign_safe.kriv", "type P = { x: Int }\nfn f(p: P | Null, xs: [Int] | Null) {\n  p?.x = 1\n  xs?.[0] = 2\n}\n");
    assert_eq!(code_count(&txt, "KRV-E326"), 2, "expected two E326: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 2, "only E326 expected: {}", txt);
    assert!(txt.contains("\"message\":\"cannot assign to p?.x\""), "bad E326 target: {}", txt);
    assert!(txt.contains("\"message\":\"cannot assign to xs?.[0]\""), "bad E326 index target: {}", txt);
}

#[test]
fn safe_access_runtime_evaluation() {
    let work = work_dir("v1-null-safe-runtime");
    test_ok(
        &work,
        "app.kriv",
        r#"type Inner = { v: Int }
type Outer = { inner: Inner | Null, name: String }

fn make_outer(log: [Int], has_inner: Bool) -> Outer {
  log.push(1)
  if has_inner {
    return Outer { inner: Inner { v: 7 }, name: "x" }
  }
  return Outer { inner: null, name: "y" }
}

fn touch(log: [Int], value: Int) -> Int {
  log.push(1)
  return value
}

fn bump_index(xs: [Int] | Null, log: [Int]) -> Int | Null {
  return xs?.[touch(log, 0)]
}

fn take_map(m: Map<String> | Null, key: String) -> Int | Null {
  let s = m?.get(key)
  return s?.len
}

fn push_if(xs: [Int] | Null) {
  xs?.push(9)
  xs?.push(8)
}

fn push_value(xs: [Int] | Null) -> Null {
  let r: Null = xs?.push(8)
  return r
}

fn get_inner(log: [Int], p: Inner | Null) -> Inner | Null {
  log.push(1)
  return p
}

fn bump_arg(log: [Int], v: Int) -> Int {
  log.push(1)
  return v
}

fn push_with_arg(xs: [Int] | Null, log: [Int]) {
  xs?.push(bump_arg(log, 7))
}

test "safe access" {
  let log: [Int] = []
  let o: Outer | Null = make_outer(log, true)
  expect log.len == 1
  expect (o?.name ?? "") == "x"
  expect (o?.inner?.v ?? 0) == 7
  expect log.len == 1

  let empty: Outer | Null = null
  expect empty?.name == null
  expect empty?.inner?.v == null
  expect log.len == 1

  let no_inner: Outer | Null = make_outer(log, false)
  expect log.len == 2
  expect (no_inner?.name ?? "") == "y"
  expect no_inner?.inner?.v == null
  expect log.len == 2

  let xs: [Int] | Null = null
  expect bump_index(xs, log) == null
  expect log.len == 2

  let ys: [Int] | Null = [10, 20]
  expect (bump_index(ys, log) ?? -1) == 10
  expect log.len == 3

  let mp: Map<String> | Null = { "a": "hello" }
  expect (take_map(mp, "a") ?? 0) == 5
  expect take_map(mp, "zz") == null
  let none: Map<String> | Null = null
  expect take_map(none, "a") == null

  let zs: [Int] | Null = null
  push_if(zs)
  expect zs == null
  let ws: [Int] = []
  push_if(ws)
  expect ws == [9, 8]
  let vs: [Int] = []
  expect push_value(vs) == null
  expect vs == [8]
  let ns: [Int] | Null = null
  expect push_value(ns) == null
  expect ns == null

  let base_log: [Int] = []
  let some_inner: Inner | Null = Inner { v: 3 }
  expect (get_inner(base_log, some_inner)?.v ?? 0) == 3
  expect base_log.len == 1
  expect get_inner(base_log, null)?.v == null
  expect base_log.len == 2

  let arg_log: [Int] = []
  let narg: [Int] | Null = null
  push_with_arg(narg, arg_log)
  expect arg_log.len == 0
  let warg: [Int] = []
  push_with_arg(warg, arg_log)
  expect arg_log.len == 1
  expect warg == [7]

  let st: String | Null = "abc"
  expect (st?.len ?? 0) == 3
  expect (st?.[1] ?? "") == "b"
  let nst: String | Null = null
  expect nst?.len == null
  expect nst?.[1] == null

  let xs2: [Int] | Null = [1, 2, 3]
  expect (xs2?.[2] ?? 0) == 3
  let nxs: [Int] | Null = null
  expect nxs?.[0] == null
}
"#,
    );
}

#[test]
fn safe_access_needs_from_skipped_chain_and_untaken_operands() {
    let work = work_dir("v1-null-safe-needs");
    let txt = check_err(
        &work,
        "needs.kriv",
        r#"fn touch_arg(xs: [Int] | Null) {
  xs?.push(time.now_ms())
}

fn index_time(xs: [Int] | Null) -> Int | Null {
  return xs?.[time.now_ms()]
}

fn probe(t: Tcp | Null) -> String | Null {
  return t?.recv_line()
}

fn chain_touch(xs: [[Int]] | Null) -> Int | Null {
  return xs?.[0]?.[time.now_ms()]
}

fn coal_touch(a: Int | Null) -> Int {
  return a ?? time.now_ms()
}

fn cond_then(b: Bool) -> Int {
  return b ? time.now_ms() : 0
}

fn cond_else(b: Bool) -> Int {
  return b ? 0 : time.now_ms()
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E204"), 7, "expected seven E204 needs errors: {}", txt);
    assert!(txt.contains("calls time.now_ms, which needs time"), "missing time need: {}", txt);
    assert!(txt.contains("calls Tcp.recv_line, which needs net"), "missing net need: {}", txt);
    assert!(!txt.contains("KRV-E349"), "nullable bases must be valid: {}", txt);

    check_ok(
        &work,
        "needs_ok.kriv",
        r#"fn touch_arg(xs: [Int] | Null) needs { time } {
  xs?.push(time.now_ms())
}

fn index_time(xs: [Int] | Null) -> Int | Null needs { time } {
  return xs?.[time.now_ms()]
}

fn probe(t: Tcp | Null) -> String | Null needs { net } {
  return t?.recv_line()
}

fn hangup(t: Tcp | Null) needs { net } {
  t?.close()
}

fn chain_touch(xs: [[Int]] | Null) -> Int | Null needs { time } {
  return xs?.[0]?.[time.now_ms()]
}

fn coal_touch(a: Int | Null) -> Int needs { time } {
  return a ?? time.now_ms()
}

fn cond_then(b: Bool) -> Int needs { time } {
  return b ? time.now_ms() : 0
}

fn cond_else(b: Bool) -> Int needs { time } {
  return b ? 0 : time.now_ms()
}
"#,
    );
}

#[test]
fn coalesce_types_and_errors() {
    let work = work_dir("v1-null-coalesce-types");
    check_ok(
        &work,
        "ok.kriv",
        r#"fn f(a: Int | Null, b: Int | Null, j: Json | Null) -> Int {
  let x: Int = a ?? 0
  let y: Int | Null = a ?? b
  let z: Int | Null = a ?? null
  let w: String = null ?? "s"
  let v: Json = j ?? Json.Null
  let q = null ?? 3
  let r: Int = q
  let n: Null = null ?? null
  let chain: Int | Null = a ?? b ?? 0
  let _ = y
  let _ = z
  let _ = w
  let _ = v
  let _ = n
  let _ = chain
  return x + r
}
"#,
    );

    let txt = check_err(
        &work,
        "e350.kriv",
        "fn f(a: Int, j: Json) -> Null {\n  let x = a ?? 1\n  let y = j ?? Json.Null\n  return null\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E350"), 2, "expected two E350: {}", txt);
    assert!(txt.contains("\"message\":\"?? needs a nullable left, found Int\""), "bad E350 Int: {}", txt);
    assert!(txt.contains("\"message\":\"?? needs a nullable left, found Json\""), "bad E350 Json: {}", txt);
    assert!(txt.contains("\"needed\":\"T | Null or Null\""), "bad E350 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E350 must be no-fix: {}", txt);

    let txt = check_err(
        &work,
        "e351.kriv",
        "fn f(a: Int | Null, s: String | Null) -> Null {\n  let x = a ?? \"s\"\n  let y = a ?? s\n  return null\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E351"), 2, "expected two E351: {}", txt);
    assert!(
        txt.contains("\"message\":\"?? right has type String, expected Int | Null\""),
        "bad E351 String: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"?? right has type String | Null, expected Int | Null\""),
        "bad E351 nullable: {}",
        txt
    );
    assert!(txt.contains("\"state\":\"no-fix\""), "E351 must be no-fix: {}", txt);

    let txt = check_err(
        &work,
        "precedence.kriv",
        "fn f(a: Bool | Null, b: Bool) -> Int {\n  let r = a ?? b ? 1 : 2\n  let s = false ? 1 : 2 ?? 3\n  return r\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E350"), 1, "expected one E350: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-E").count(), 1, "only E350 expected: {}", txt);
}

#[test]
fn coalesce_runtime_evaluation() {
    let work = work_dir("v1-null-coalesce-runtime");
    test_ok(
        &work,
        "app.kriv",
        r#"fn bump(log: [Int], v: Int) -> Int {
  log.push(1)
  return v
}

fn getv(log: [Int], v: Int | Null) -> Int | Null {
  log.push(1)
  return v
}

fn fallback(log: [Int]) -> Json {
  log.push(1)
  return Json.Str("fallback")
}

fn is_four(r: Int | Null) -> Bool {
  if r != null {
    return r == 4
  }
  return false
}

test "coalesce runtime" {
  let log: [Int] = []
  let a: Int | Null = 5
  expect (a ?? bump(log, 2)) == 5
  expect log.len == 0

  let b: Int | Null = null
  expect (b ?? bump(log, 2)) == 2
  expect log.len == 1

  let c: Null = null
  expect (c ?? bump(log, 9)) == 9
  expect log.len == 2

  let v: Int | Null = 7
  expect (getv(log, v) ?? 0) == 7
  expect log.len == 3

  let d: Int | Null = null
  let e: Int | Null = 4
  let r: Int | Null = d ?? e
  expect is_four(r)
  let n: Int | Null = d ?? null
  expect n == null
  expect (null ?? null ?? 3) == 3
  expect (a ?? null ?? 3) == 5

  let jn: Json | Null = Json.Null
  expect (jn ?? fallback(log)) == Json.Null
  expect log.len == 3
  let jnull: Json | Null = null
  expect (jnull ?? fallback(log)) == Json.Str("fallback")
  expect log.len == 4
}
"#,
    );
}

#[test]
fn conditional_types_and_errors() {
    let work = work_dir("v1-null-cond-types");
    let txt = check_err(
        &work,
        "errors.kriv",
        r#"fn f(b: Bool | Null, n: Int, mb: Int | Null) -> Null {
  let a = n ? 1 : 2
  let c = b ? 1 : 2
  let d = true ? 1 : "s"
  let e: Int = true ? 1 : null
  let g: String = true ? "a" : 1
  let h = true ? mb : "s"
  let i: Int = true ? mb : 1
  return null
}
"#,
    );
    assert_eq!(code_count(&txt, "KRV-E305"), 1, "expected E305: {}", txt);
    assert!(txt.contains("\"message\":\"condition must be Bool, found Int\""), "bad E305: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E306"), 1, "expected E306: {}", txt);
    assert!(
        txt.contains("\"message\":\"nullable condition must be Bool; add a null check\""),
        "bad E306: {}",
        txt
    );
    assert!(
        txt.contains("\"state\":\"fix\"") && txt.contains("\"new\":\"b != null\""),
        "E306 fix must add the null check: {}",
        txt
    );
    assert_eq!(code_count(&txt, "KRV-E352"), 5, "expected five E352: {}", txt);
    assert!(txt.contains("\"message\":\"?: branch has type String, expected Int\""), "bad E352 mix: {}", txt);
    assert!(txt.contains("\"message\":\"?: branch has type Null, expected Int\""), "bad E352 expected Int: {}", txt);
    assert!(txt.contains("\"message\":\"?: branch has type Int, expected String\""), "bad E352 expected String: {}", txt);
    assert!(
        txt.contains("\"message\":\"?: branch has type String, expected Int | Null\""),
        "bad E352 nullable mix: {}",
        txt
    );
    assert!(
        txt.contains("\"message\":\"?: branch has type Int | Null, expected Int\""),
        "bad E352 expected mismatch: {}",
        txt
    );
    assert!(txt.contains("\"state\":\"no-fix\""), "E352 must be no-fix: {}", txt);

    check_ok(
        &work,
        "ok.kriv",
        r#"fn f(cond: Bool, mb: Int | Null) -> Null {
  let a = cond ? 1 : mb
  let b: Int | Null = a
  let c = cond ? null : 1
  let d: Int | Null = cond ? mb : null
  let xs: [Int] = cond ? [1] : []
  let _ = b
  let _ = c
  let _ = d
  let _ = xs
  return null
}
"#,
    );

    let txt = check_err(
        &work,
        "empty.kriv",
        "fn f(cond: Bool) -> Null {\n  let x = cond ? [] : [1]\n  return null\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E328"), 1, "expected E328: {}", txt);

    let txt = check_err(
        &work,
        "cond_narrow.kriv",
        "fn f(cond: Bool, mb: Int | Null) -> Int {\n  let a = cond ? 1 : mb\n  return a\n}\n",
    );
    assert_eq!(code_count(&txt, "KRV-E324"), 1, "expected E324 for nullable result: {}", txt);

    let txt = check_err(
        &work,
        "cond_no_branch_narrow.kriv",
        "fn f(mb: Int | Null) -> Int {\n  let x: Int = mb != null ? mb : 0\n  return x\n}\n",
    );
    assert_eq!(
        code_count(&txt, "KRV-E352"),
        1,
        "?: branches must not narrow nullable locals: {}",
        txt
    );

    check_ok(
        &work,
        "headers.kriv",
        r#"fn headers(flag: Bool, a: [Int], b: [Int], n: Int) -> Int {
  let total = 0
  if flag ? n > 0 : false {
    total = total + 1
  }
  while flag ? false : n < 0 {
    break
  }
  for x in flag ? a : b {
    total = total + x
  }
  match flag ? a.len : n {
    0 => return total,
    _ => return total + 1,
  }
  return total
}
"#,
    );

    let header_fmt = fmt_text(
        &work,
        "headers_fmt.kriv",
        "fn h(flag: Bool, a: [Int], b: [Int]) {\n  if flag?a:b.len>0 {\n    a.push(1)\n  }\n  while flag?a.len>0:b.len>0 {\n    break\n  }\n  for x in flag?a:b {\n    a.push(x)\n  }\n  match flag?a.len:b.len {\n    0 => fail \"z\"\n  }\n}\n",
    );
    for needle in [
        "  if flag ? a : b.len > 0 {",
        "  while flag ? a.len > 0 : b.len > 0 {",
        "  for x in flag ? a : b {",
        "  match flag ? a.len : b.len {",
    ] {
        assert!(header_fmt.contains(needle), "header formatting missing {needle:?}:\n{header_fmt}");
    }
    let header_again = fmt_text(&work, "headers_fmt.kriv", &header_fmt);
    assert_eq!(header_again, header_fmt, "header formatting must be idempotent");
}

#[test]
fn conditional_runtime_evaluation() {
    let work = work_dir("v1-null-cond-runtime");
    test_ok(
        &work,
        "app.kriv",
        r#"fn pick(log: [Int], b: Bool, x: Int, y: Int) -> Int {
  log.push(1)
  return b ? x : y
}

fn side(log: [Int], v: Int) -> Int {
  log.push(1)
  return v
}

fn getb(log: [Int], b: Bool | Null) -> Bool | Null {
  log.push(1)
  return b
}

fn is_four(r: Int | Null) -> Bool {
  if r != null {
    return r == 4
  }
  return false
}

test "conditional runtime" {
  let log: [Int] = []
  expect pick(log, true, 1, 2) == 1
  expect log.len == 1
  expect pick(log, false, 1, 2) == 2
  expect log.len == 2

  let cond = true
  expect (cond ? side(log, 10) : side(log, 20)) == 10
  expect log.len == 3
  expect (not cond ? side(log, 10) : side(log, 20)) == 20
  expect log.len == 4

  expect (true ? 1 : false ? 2 : 3) == 1
  expect (false ? 1 : false ? 2 : 3) == 3
  expect (true ? false ? 1 : 2 : 3) == 2
  expect (false ? true ? 1 : 2 : 3) == 3

  let c: Int | Null = 4
  let r: Int | Null = cond ? c : null
  expect is_four(r)
  let xs: [Int] = cond ? [1] : []
  expect xs.len == 1

  let g = getb(log, true)
  expect log.len == 5
  let q = g != null ? true : false
  expect q
  expect log.len == 5
}
"#,
    );
}

#[test]
fn lexer_malformed_forms_and_v0_freeze() {
    let work = work_dir("v1-null-lexer");

    let txt = check_err(&work, "concat_eq.kriv", "fn main() {\n  let a = 1\n  let b = null\n  let c = b ??= a\n}\n");
    assert!(txt.contains("KRV-E007"), "??= must be a syntax error: {}", txt);
    assert!(!txt.contains("KRV-E001"), "? must never be E001 in v1: {}", txt);
    assert!(code_count(&txt, "KRV-E007") >= 1, "expected E007: {}", txt);
    for bad in ["KRV-E101", "KRV-E301", "KRV-E302"] {
        assert!(!txt.contains(bad), "unexpected cascade {}: {}", bad, txt);
    }

    let txt = check_err(&work, "missing_colon.kriv", "fn main() {\n  let x = true ? 1\n}\n");
    assert!(txt.contains("KRV-E007"), "missing colon must be E007: {}", txt);
    assert!(!txt.contains("KRV-E001"), "? must never be E001 in v1: {}", txt);

    let txt = check_err(&work, "optional_call.kriv", "fn f(x: String | Null) {\n  let y = x?.(1)\n}\n");
    assert!(txt.contains("KRV-E007"), "optional call must be E007: {}", txt);
    assert!(txt.contains("member name or"), "malformed ?. must name the expected form: {}", txt);
    assert!(!txt.contains("KRV-E001"), "? must never be E001 in v1: {}", txt);

    let txt = check_err(&work, "space_dot.kriv", "fn main() {\n  let x = true ? . 1 : 2\n}\n");
    assert!(txt.contains("KRV-E007"), "internal whitespace in ?. must be E007: {}", txt);
    assert!(!txt.contains("KRV-E001"), "? must never be E001 in v1: {}", txt);

    let txt = check_err(&work, "dangling.kriv", "fn f(x: String | Null) {\n  let y = x?.\n}\n");
    assert!(txt.contains("KRV-E007"), "dangling ?. must be E007: {}", txt);
    assert!(!txt.contains("KRV-E001"), "? must never be E001 in v1: {}", txt);

    check_ok(
        &work,
        "valid.kriv",
        "type P = { a: Int }\nfn f(p: P | Null, xs: [Int] | Null, n: Int | Null, b: Bool, s: String | Null) -> Null {\n  let x = p?.a\n  let y = xs?.[0]\n  let z = s?.len\n  let w = n ?? 0\n  let v = b ? 1 : 2\n  let u = s?.slice(0, 1)\n  return null\n}\n",
    );

    fs::write(work.join("v0.kriv"), "fn main() {\n  let x = true ? 1 : 2\n}\n").unwrap();
    let out = run_v0(&["check", "--json", "v0.kriv"], &work);
    let txt = stdout(&out);
    assert_eq!(out.status.code(), Some(1));
    assert!(txt.contains("KRV-E001"), "v0 must keep E001 for ?: {}", txt);
    assert!(txt.contains("unexpected character ?"), "v0 must keep the E001 message: {}", txt);
}

#[test]
fn null_formatter_spacing_precedence_and_idempotence() {
    let work = work_dir("v1-null-fmt");
    let source = "fn f() {\n  let a = x??y\n  let b = x ?? y ? 1 : 2\n  let c = p ? q ? r : s : t\n  let d = p ? q : r ? s : t\n  let e = o ?. m ?.[ i ]\n  let g = o?.m ( 1 , 2 )\n  let h = ( x ?? y ) ?? z\n  let i = x ?? ( y ?? z )\n  let j = x ? ( y ? 1 : 2 ) : 3\n}\n";
    let expected = "fn f() {\n  let a = x ?? y\n  let b = x ?? y ? 1 : 2\n  let c = p ? (q ? r : s) : t\n  let d = p ? q : r ? s : t\n  let e = o?.m?.[i]\n  let g = o?.m(1, 2)\n  let h = (x ?? y) ?? z\n  let i = x ?? (y ?? z)\n  let j = x ? (y ? 1 : 2) : 3\n}\n";
    let formatted = fmt_text(&work, "app.kriv", source);
    assert_eq!(formatted, expected, "unexpected null-form formatting");
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatter is not idempotent");
    let chk = run_v1(&["fmt", "--check", "app.kriv"], &work);
    assert!(chk.status.success(), "fmt --check must pass: {}", stdout(&chk));
}

#[test]
fn v1_spec_lists_new_codes_rules_and_reference() {
    let work = work_dir("v1-null-spec");
    let out = run_v1(&["spec"], &work);
    assert!(out.status.success(), "kriv-v1 spec failed: {}", stderr(&out));
    let txt = stdout(&out);
    for line in [
        "- `KRV-E349` no-fix — `?. needs a nullable base, found {found}`",
        "- `KRV-E350` no-fix — `?? needs a nullable left, found {found}`",
        "- `KRV-E351` no-fix — `?? right has type {found}, expected {needed}`",
        "- `KRV-E352` no-fix — `?: branch has type {found}, expected {needed}`",
    ] {
        assert!(txt.contains(line), "kriv-v1 spec missing: {}", line);
    }
    for rule in [
        "- `KRV-E349` — Safe access needs a nullable base with an underlying value type.",
        "- `KRV-E350` — Coalescing is only for nullable values.",
        "- `KRV-E351` — The right must fit `T | Null`, with no conversion.",
        "- `KRV-E352` — The branches need one type, with no conversion.",
    ] {
        assert!(txt.contains(rule), "kriv-v1 spec missing no-fix reason: {}", rule);
    }
    assert!(
        txt.contains("Precedence low→high: `?:` (right); `??` (right);"),
        "reference must list the new precedence"
    );
    assert!(
        txt.contains("Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in`"),
        "reference keyword list must include interface and while"
    );
    let reference = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../spec/v1/reference.md"),
    )
    .unwrap();
    assert!(reference.contains("`while`"), "v1 reference must include while");
    assert!(
        reference.contains("`from`: field, parameter or local name (not top-level)"),
        "v1 reference must give the from exception"
    );
    assert!(!reference.contains("KRV-E344"), "v1 reference must not cite E344");
}

// ---------------------------------------------------------------------------
// Example program
// ---------------------------------------------------------------------------

#[test]
fn example_program_tests_and_formatter_output() {
    let work = work_dir("v1-core-example");
    let src = repo_root().join("examples/v1-core-syntax");
    fs::copy(src.join("app.kriv"), work.join("app.kriv")).unwrap();
    fs::copy(src.join("route.kriv"), work.join("route.kriv")).unwrap();

    let test = run_v1(&["test", "app.kriv"], &work);
    assert!(
        test.status.success(),
        "example tests failed: {}{}",
        stdout(&test),
        stderr(&test)
    );
    assert!(stdout(&test).contains("3 test(s): 3 passed"), "example report: {}", stdout(&test));

    let route_src = fs::read_to_string(work.join("route.kriv")).unwrap();
    let app_src = fs::read_to_string(work.join("app.kriv")).unwrap();
    let route_fmt = fmt_text(&work, "route.kriv", &route_src);
    let app_fmt = fmt_text(&work, "app.kriv", &app_src);

    for needle in [
        "type Edge = { from: String, to: String, cost: Int }",
        "type Plan = Found { from: String, to: String, steps: Int } | Missing { from: String }",
        "fn next_edge(edges: [Edge], from: String) -> Edge | Null {",
        "  while i < edges.len {",
        "  while current != to {",
        "      continue",
        "      break",
        "  match edge {\n    null => {\n      fail \"no edge from \" + from\n    },\n    e => {\n      if e != null {\n        return e\n      }\n    },\n  }",
        "    match edge {\n      null => {\n        return Plan.Missing { from: current }\n      },\n      found => {\n        if found != null and found.cost > 100 {\n          return Plan.Missing { from: current }\n        }\n      },\n    }",
        "    current = edge?.to ?? current",
        "    Plan.Found { from, to, steps } => from + \"->\" + to + \" in \" + str.from_int(steps),",
        "    Plan.Missing { from } => \"missing \" + from,",
    ] {
        assert!(route_fmt.contains(needle), "formatted route missing {needle:?}:\n{route_fmt}");
    }
    assert!(!route_fmt.contains("null => fail"), "bare fail arm must become a block:\n{route_fmt}");
    assert!(!route_fmt.contains("null => return"), "bare return arm must become a block:\n{route_fmt}");
    assert!(!route_fmt.contains("{\n\n"), "block arms must not have a blank line:\n{route_fmt}");

    for needle in [
        "import { Edge, Plan, find_plan, next_edge, plan_text, require_edge } from \"./route.kriv\"",
        "  let cost = edge?.cost ?? 0",
        "  return cost > 0 ? cost : 1",
        "  let from = start",
        "  let target = edge?.to ?? \"none\"",
        "  for from in names {",
        "  expect total_cost(edges, [\"a\", \"b\", \"z\"]) == 7",
    ] {
        assert!(app_fmt.contains(needle), "formatted app missing {needle:?}:\n{app_fmt}");
    }

    let route_again = fmt_text(&work, "route.kriv", &route_fmt);
    assert_eq!(route_again, route_fmt, "route formatting is not idempotent");
    let app_again = fmt_text(&work, "app.kriv", &app_fmt);
    assert_eq!(app_again, app_fmt, "app formatting is not idempotent");

    fs::write(work.join("route.kriv"), &route_fmt).unwrap();
    fs::write(work.join("app.kriv"), &app_fmt).unwrap();
    let test_again = run_v1(&["test", "app.kriv"], &work);
    assert!(
        test_again.status.success(),
        "formatted example tests failed: {}{}",
        stdout(&test_again),
        stderr(&test_again)
    );
}
