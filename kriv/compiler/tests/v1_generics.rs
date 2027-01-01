//! v1 Phase 1 tests for growth set 3: generics, interfaces, type aliases,
//! bounds, and generic functions. The default `kriv` binary keeps v0 rules.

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
// Parser, keyword, formatter, and spec baseline (7 tests)
// ---------------------------------------------------------------------------

#[test]
fn interface_keyword_v1_and_v0_identifier() {
    let work = work_dir("g3-interface-keyword");
    let ident = "fn main() {\n  let interface = 1\n}\n";
    fs::write(work.join("v0-ident.kriv"), ident).unwrap();
    let out = run_v0(&["check", "--json", "v0-ident.kriv"], &work);
    assert!(
        out.status.success(),
        "v0 must keep interface as an ordinary name: {}{}",
        stdout(&out),
        stderr(&out)
    );
    assert_eq!(stdout(&out).trim(), "[]");
    let v1_ident = check_err(&work, "v1-ident.kriv", ident);
    assert!(
        v1_ident.contains("KRV-E007") || v1_ident.contains("KRV-E001"),
        "v1 must reject interface as a local name: {}",
        v1_ident
    );
    let iface = "interface Fmt { format: fn(Int) -> String }\n\ntype P = { format: fn(Int) -> String }\n\nfn render<T: Fmt>(x: T) -> String {\n  return x.format(1)\n}\n";
    check_ok(&work, "iface.kriv", iface);
    fs::write(work.join("v0-iface.kriv"), "interface Fmt { format: fn(Int) -> String }\n").unwrap();
    let v0_iface = run_v0(&["check", "--json", "v0-iface.kriv"], &work);
    assert_eq!(v0_iface.status.code(), Some(1), "v0 must reject interface declarations");
    assert!(
        stdout(&v0_iface).contains("KRV-E007"),
        "v0 interface declaration must be a syntax error: {}",
        stdout(&v0_iface)
    );
}

#[test]
fn parse_generic_parameter_lists_and_nested_type_arguments() {
    let work = work_dir("g3-parse-generics");
    let src = r#"type Box<T> = { value: T }

type Pair<A, B> = { first: A, second: B }

interface Show<T> { show: fn(T) -> String }

fn id<T>(x: T) -> T {
  return x
}

fn pair_of<A, B>(a: A, b: B) -> Pair<A, B> {
  return Pair<A, B> { first: a, second: b }
}

fn main() {
  let map_box: Box<Map<[Int]>> = Box<Map<[Int]>> { value: {} }
  let nested: Box<Box<Int>> = Box<Box<Int>> { value: Box<Int> { value: 1 } }
  let p: Pair<Int, String> = pair_of(1, "x")
  let _ = p
  let _ = id(1)
}
"#;
    check_ok(&work, "app.kriv", src);
}

#[test]
fn alias_versus_union_disambiguation_examples() {
    let work = work_dir("g3-alias-union");
    let src = r#"type Maybe<T> = T | Null

type MaybeUnion<T> = Some(T) | None

type Side = White | Black

type Alias = Side

type Res<T> = Ok(T) | Err(String)

type Header = String | Null

type Bad = A | B

type Box<T> = { value: T }

test "alias versus union" {
  let m: Maybe<Int> = null
  let n: Maybe<Int> = 4
  expect (m ?? 0) == 0
  expect (n ?? 0) == 4
  let u: MaybeUnion<Int> = MaybeUnion<Int>.Some(3)
  let uv = match u {
    MaybeUnion.Some(v) => v,
    MaybeUnion.None => 0,
  }
  expect uv == 3
  let s: Side = Side.White
  let ok = match s {
    Side.White => true,
    Side.Black => false,
  }
  expect ok
  let a: Alias = Side.Black
  let is_black = match a {
    Side.Black => true,
    Side.White => false,
  }
  expect is_black
  let r: Res<Int> = Res<Int>.Err("bad")
  let msg = match r {
    Res.Ok(v) => str.from_int(v),
    Res.Err(e) => e,
  }
  expect msg == "bad"
  let h: Header = null
  expect h == null
  let b: Bad = Bad.A
  let is_a = match b {
    Bad.A => true,
    Bad.B => false,
  }
  expect is_a
  let boxed: Box<Int> = Box<Int> { value: 9 }
  expect boxed.value == 9
}
"#;
    let txt = test_ok(&work, "app.kriv", src);
    assert!(txt.contains("1 test(s): 1 passed, 0 failed"), "bad report: {}", txt);
}

#[test]
fn generic_literals_aliases_and_comparison_disambiguation() {
    let work = work_dir("g3-literal-disambig");
    let src = r#"type Box<T> = { value: T }

type Maybe<T> = Some(T) | None

type IntBox = Box<Int>

type MaybeInt = Maybe<Int>

fn neg(x: Bool) -> Bool {
  return not x
}

test "literals and comparisons" {
  let a = 1
  let b = 2
  let c = 3
  let less = a < b
  expect less
  expect not neg(a < b)
  let cmp: Bool = a < b
  expect cmp
  let boxed = Box<Int> { value: 1 }
  let nested = Box<Box<Int>> { value: boxed }
  expect nested.value.value == 1
  let ib = IntBox { value: 4 }
  expect ib.value == 4
  let one = MaybeInt.Some(1)
  let none: MaybeInt = MaybeInt.None
  let v = match one {
    Maybe.Some(x) => x,
    Maybe.None => 0,
  }
  expect v == 1
  let w = match none {
    Maybe.Some(x) => x,
    Maybe.None => 0,
  }
  expect w == 0
}
"#;
    test_ok(&work, "app.kriv", src);
    let chain = "fn main() {\n  let a = 1\n  let b = 2\n  let c = 3\n  let ok = a < b > c\n}\n";
    let txt = check_err(&work, "chain.kriv", chain);
    assert!(!txt.contains("KRV-E007"), "a < b > c must stay comparisons: {}", txt);
    assert!(
        txt.contains("KRV-E317") || txt.contains("KRV-E319"),
        "a < b > c must be a type comparison error: {}",
        txt
    );
}

#[test]
fn malformed_generic_syntax_e007() {
    let work = work_dir("g3-malformed");
    let cases: &[(&str, &str)] = &[
        (
            "pattern.kriv",
            "type Maybe<T> = Some(T) | None\n\nfn f(m: Maybe<Int>) -> Int {\n  return match m {\n    Maybe<Int>.Some(v) => v,\n    Maybe.None => 0,\n  }\n}\n",
        ),
        (
            "bounds-sum.kriv",
            "interface A { x: Int }\n\ninterface B { y: Int }\n\nfn f<T: A + B>(x: T) {\n}\n",
        ),
        ("empty-iface.kriv", "interface Empty {\n}\n"),
        ("empty-params.kriv", "fn f<>(x: Int) {\n}\n"),
        (
            "type-bound.kriv",
            "interface A { x: Int }\n\ntype Box<T: A> = { value: T }\n",
        ),
        (
            "alias-bound.kriv",
            "interface A { x: Int }\n\ntype Alias<T: A> = T\n",
        ),
        (
            "iface-bound.kriv",
            "interface A { x: Int }\n\ninterface Wrap<T: A> { value: T }\n",
        ),
    ];
    for (name, src) in cases {
        let txt = check_err(&work, name, src);
        assert!(code_count(&txt, "KRV-E007") >= 1, "{} must report E007: {}", name, txt);
    }
}

#[test]
fn formatter_generics_interfaces_aliases_idempotent() {
    let work = work_dir("g3-formatter");
    let messy = "type Box<T> = {value:T}\n\ntype Maybe<T> = Some(T)|None\n\ninterface Fmt {format:fn(Int)->String}\n\ntype P = {format:fn(Int)->String}\n\nfn to_str(n:Int)->String {\n  return str.from_int(n)\n}\n\nfn render<T:Fmt>(x:T,n:Int)->String{return x.format(n)}\n\ntype IntBox = Box<Int>\n\nfn main(){\n  let b = Box<Int>{value:1}\n  let ib:IntBox = IntBox{value:2}\n  let m:Maybe<Int> = Maybe<Int>.Some(3)\n  let v = match m{Maybe.Some(x)=>x,Maybe.None=>0}\n  let p = P{format:to_str}\n  let _ = render(p,v)\n}\n";
    let expected = "type Box<T> = { value: T }\n\ntype Maybe<T> = Some(T) | None\n\ninterface Fmt { format: fn(Int) -> String }\n\ntype P = { format: fn(Int) -> String }\n\nfn to_str(n: Int) -> String {\n  return str.from_int(n)\n}\n\nfn render<T: Fmt>(x: T, n: Int) -> String {\n  return x.format(n)\n}\n\ntype IntBox = Box<Int>\n\nfn main() {\n  let b = Box<Int> { value: 1 }\n  let ib: IntBox = IntBox { value: 2 }\n  let m: Maybe<Int> = Maybe<Int>.Some(3)\n  let v = match m {\n    Maybe.Some(x) => x,\n    Maybe.None => 0,\n  }\n  let p = P { format: to_str }\n  let _ = render(p, v)\n}\n";
    let formatted = fmt_canonical(&work, "app.kriv", messy);
    assert_eq!(formatted, expected, "canonical formatter output");
}

#[test]
fn v1_g3_spec_catalog_keyword_baseline() {
    let work = work_dir("g3-spec");
    let out = run_v1(&["spec"], &work);
    assert!(out.status.success(), "kriv-v1 spec failed: {}", stderr(&out));
    let txt = stdout(&out);
    assert!(
        txt.contains("Keywords: `fn` `type` `interface` `import` `from` `test` `needs` `let` `if` `else` `for` `while` `in`"),
        "v1 keyword list must include interface"
    );
    for code in [
        "KRV-E355", "KRV-E356", "KRV-E357", "KRV-E358", "KRV-E359", "KRV-E360", "KRV-E361",
    ] {
        assert!(
            txt.contains(&format!("- `{}` no-fix", code)),
            "v1 catalog missing {}",
            code
        );
    }
    assert!(txt.contains("- `List.fold(init: U, f: fn(U, T) -> U) -> U` — left fold"));
    assert!(txt.contains("- `List.filter(pred: fn(T) -> Bool) -> [T]` — new list"));
    let v0_spec = run_v0(&["spec"], &work);
    assert!(v0_spec.status.success(), "v0 spec failed");
    let v0_txt = stdout(&v0_spec);
    assert!(!v0_txt.contains("KRV-E355"), "v0 spec must not list G3 rows");
    assert!(
        !v0_txt.contains("Keywords: `fn` `type` `interface`"),
        "v0 keyword list must stay frozen"
    );
}

// ---------------------------------------------------------------------------
// Type aliases (5 tests)
// ---------------------------------------------------------------------------

#[test]
fn transparent_aliases_fit_and_operate() {
    let work = work_dir("g3-alias-transparent");
    let src = r#"type UserId = Int

type Ids = [UserId]

type Directory = Map<UserId>

type Handler = fn(UserId) -> String

type MaybeId = UserId | Null

type A = Int

type B = A

type C = B

fn show(id: UserId) -> String {
  return str.from_int(id)
}

fn bump(x: C) -> C {
  return x + 1
}

test "transparent aliases" {
  let id: UserId = 7
  expect id + 1 == 8
  expect bump(id) == 8
  let xs: Ids = [id, 2]
  expect xs[0] == 7
  let m: Directory = {"a": id}
  let got = m.get("a")
  if got == null {
    fail "missing"
  }
  expect got == 7
  let f: Handler = show
  expect f(3) == "3"
  let n: MaybeId = null
  let d: MaybeId = 5
  expect n == null
  expect (d ?? 0) == 5
}
"#;
    test_ok(&work, "app.kriv", src);
    let diag = "type A = Int\n\ntype B = A\n\ntype C = B\n\nfn f(x: C) -> String {\n  return x\n}\n";
    let txt = check_err_exact(&work, "diag.kriv", diag, "KRV-E302");
    assert!(txt.contains("\"found\":\"Int\""), "alias must expand in diagnostics: {}", txt);
    assert!(txt.contains("\"needed\":\"String\""), "alias must expand in diagnostics: {}", txt);
}

#[test]
fn complex_and_generic_aliases() {
    let work = work_dir("g3-alias-complex");
    let src = r#"type Table<T> = Map<[T]>

type FormatterFn = fn(Int) -> String needs { console }

type Maybe<T> = T | Null

fn print_num(n: Int) -> String needs { console } {
  console.print(str.from_int(n))
  return "ok"
}

fn apply_fmt(f: FormatterFn, n: Int) -> String needs { console } {
  return f(n)
}

test "complex aliases" {
  let t: Table<Int> = {}
  let xs: [Int] = [1, 2]
  t.set("a", xs)
  let row = t.get("a")
  if row == null {
    fail "missing"
  }
  expect row == [1, 2]
  let f: FormatterFn = print_num
  expect f(1) == "ok"
  expect apply_fmt(print_num, 2) == "ok"
  expect fake.output() == ["1", "2"]
  let m: Maybe<String> = null
  expect (m ?? "d") == "d"
}
"#;
    test_ok(&work, "app.kriv", src);
    let fmt_src = "type Table<T> = Map<[T]>\n\ntype FormatterFn = fn(Int) -> String needs { console }\n\ntype Maybe<T> = T | Null\n";
    let out = fmt_canonical(&work, "fmt.kriv", fmt_src);
    assert_eq!(out, fmt_src, "alias spelling must be kept by the formatter");
}

#[test]
fn aliases_struct_union_generic_instance_literals_patterns() {
    let work = work_dir("g3-alias-literals");
    let src = r#"type Box<T> = { value: T }

type Pair<T> = { first: T, second: T }

type IntBox = Box<Int>

type PairAlias<T> = Pair<T>

type Maybe<T> = Some(T) | None

type MaybeInt = Maybe<Int>

type Row = { a: Int }

type RowAlias = Row

fn first_of(p: Pair<Int>) -> Int {
  return p.first
}

test "alias literals and patterns" {
  let ib: IntBox = IntBox { value: 4 }
  expect ib.value == 4
  let pa: PairAlias<Int> = PairAlias<Int> { first: 1, second: 2 }
  expect first_of(pa) == 1
  let r: RowAlias = RowAlias { a: 3 }
  expect r.a == 3
  let m: MaybeInt = MaybeInt.Some(5)
  let v = match m {
    MaybeInt.Some(x) => x,
    MaybeInt.None => 0,
  }
  expect v == 5
  let none: MaybeInt = MaybeInt.None
  let w = match none {
    MaybeInt.Some(x) => x,
    MaybeInt.None => 0,
  }
  expect w == 0
  let m2: MaybeInt = Maybe<Int>.Some(6)
  let v2 = match m2 {
    Maybe.Some(x) => x,
    Maybe.None => 0,
  }
  expect v2 == 6
}
"#;
    test_ok(&work, "app.kriv", src);
}

#[test]
fn alias_cycles_exact_e357_and_legal_recursive_structs() {
    let work = work_dir("g3-alias-cycle");
    let direct = check_err_exact(&work, "direct.kriv", "type A = A\n", "KRV-E357");
    assert!(
        direct.contains("type alias cycle: app.kriv.A -> app.kriv.A") || direct.contains("type alias cycle: direct.kriv.A -> direct.kriv.A"),
        "direct cycle chain: {}",
        direct
    );
    let mutual = check_err_exact(&work, "mutual.kriv", "type A = B\n\ntype B = A\n", "KRV-E357");
    assert!(mutual.contains("KRV-E357"), "mutual cycle: {}", mutual);
    assert!(mutual.contains("A -> ") && mutual.contains("B -> "), "mutual chain: {}", mutual);
    let arg = "type Box<T> = { value: T }\n\ntype A = Box<A>\n";
    let argtxt = check_err_exact(&work, "arg.kriv", arg, "KRV-E357");
    assert!(argtxt.contains("A -> "), "type-argument cycle chain: {}", argtxt);
    // A cycle in an imported module surfaces when another module uses the alias.
    fs::write(work.join("b.kriv"), "type X = Y\n\ntype Y = X\n").unwrap();
    fs::write(work.join("a.kriv"), "import { X } from \"./b.kriv\"\n\nfn f(x: X) {\n}\n").unwrap();
    let out = run_v1(&["check", "--json", "a.kriv"], &work);
    let txt = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "imported-module cycle must fail: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E357"), 1, "one cross-module E357: {}", txt);
    assert!(txt.contains("b.kriv.X -> b.kriv.Y -> b.kriv.X") || (txt.contains("X -> ") && txt.contains("Y -> ")), "cross-module chain: {}", txt);
    // Legal recursive generic and non-generic structs.
    let legal = r#"type Node<T> = { value: T, next: Node<T> | Null }

type List = { head: Int, tail: List | Null }

test "recursive structs" {
  let n: Node<Int> = Node<Int> { value: 1, next: Node<Int> { value: 2, next: null } }
  let next = n.next
  if next == null {
    fail "none"
  }
  expect next.value == 2
  let l: List = List { head: 1, tail: List { head: 2, tail: null } }
  expect l.head == 1
}
"#;
    test_ok(&work, "legal.kriv", legal);
}

#[test]
fn alias_arity_and_import_rules() {
    let work = work_dir("g3-alias-imports");
    let lib = "type Pair<T> = { a: T, b: T }\n\ntype Alias = Int\n";
    fs::write(work.join("lib.kriv"), lib).unwrap();
    let clean = "import { Pair, Alias } from \"./lib.kriv\"\n\ntest \"t\" {\n  let p: Pair<Int> = Pair<Int> { a: 1, b: 2 }\n  let a: Alias = 3\n  expect p.a + a == 4\n}\n";
    test_ok(&work, "clean.kriv", clean);
    let missing = "import { Pair } from \"./lib.kriv\"\n\nfn f(p: Pair) {\n}\n";
    let txt = check_err_exact(&work, "missing.kriv", missing, "KRV-E112");
    assert!(txt.contains("\"found\":\"Pair\""), "missing args found: {}", txt);
    assert!(txt.contains("\"needed\":\"Pair<T>\""), "missing args needed: {}", txt);
    let extra = "import { Pair } from \"./lib.kriv\"\n\nfn f(p: Pair<Int, String>) {\n}\n";
    let txt = check_err_exact(&work, "extra.kriv", extra, "KRV-E112");
    assert!(txt.contains("\"found\":\"Pair<Int, String>\""), "extra args found: {}", txt);
    assert!(txt.contains("\"needed\":\"Pair<T>\""), "extra args needed: {}", txt);
    let dup = "import { Alias, Alias } from \"./lib.kriv\"\n\nfn main() {\n}\n";
    let txt = check_err(&work, "dup.kriv", dup);
    assert!(txt.contains("KRV-E108"), "duplicate imported name must be E108: {}", txt);
    let missing_name = "import { Nope } from \"./lib.kriv\"\n\nfn main() {\n}\n";
    let txt = check_err(&work, "missing-name.kriv", missing_name);
    assert!(txt.contains("KRV-E105"), "unknown import must be E105: {}", txt);
    let dup_top = "type A = Int\n\ntype A = String\n";
    let txt = check_err(&work, "dup-top.kriv", dup_top);
    assert!(txt.contains("KRV-E102"), "duplicate top-level alias must be E102: {}", txt);
    let used_unimported = "import { Pair } from \"./lib.kriv\"\n\nfn f(a: Alias) {\n}\n";
    let txt = check_err(&work, "used.kriv", used_unimported);
    assert!(txt.contains("KRV-E103"), "unimported alias use must be E103: {}", txt);
    assert!(txt.contains("\"state\":\"fix\""), "E103 must be fix: {}", txt);
    assert!(txt.contains("Alias"), "E103 item: {}", txt);
}

// ---------------------------------------------------------------------------
// Generic types and declarations (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn generic_struct_instances_fields_literals_nominal_identity() {
    let work = work_dir("g3-generic-struct");
    let src = r#"type Box<T> = { value: T }

fn get_int(b: Box<Int>) -> Int {
  return b.value
}

test "generic structs" {
  let a: Box<Int> = Box<Int> { value: 1 }
  let b: Box<String> = Box<String> { value: "x" }
  expect get_int(a) == 1
  expect b.value == "x"
  let inner: Box<Int> = Box<Int> { value: 2 }
  let outer: Box<Box<Int>> = Box<Box<Int>> { value: inner }
  expect outer.value.value == 2
  let same: Box<Int> = Box<Int> { value: 1 }
  expect get_int(same) == 1
}
"#;
    test_ok(&work, "app.kriv", src);
    let mismatch = "type Box<T> = { value: T }\n\nfn get_int(b: Box<Int>) -> Int {\n  return b.value\n}\n\nfn main() {\n  let b: Box<String> = Box<String> { value: \"x\" }\n  let _ = get_int(b)\n}\n";
    let txt = check_err_exact(&work, "mismatch.kriv", mismatch, "KRV-E323");
    assert!(txt.contains("\"found\":\"Box<String>\""), "nominal found: {}", txt);
    assert!(txt.contains("\"needed\":\"Box<Int>\""), "nominal needed: {}", txt);
    let variance1 = "type Box<T> = { value: T }\n\nfn take(b: Box<Int | Null>) {\n}\n\nfn main() {\n  let b: Box<Int> = Box<Int> { value: 1 }\n  take(b)\n}\n";
    let txt = check_err(&work, "variance1.kriv", variance1);
    assert!(txt.contains("KRV-E323") || txt.contains("KRV-E301"), "no covariance: {}", txt);
    assert!(txt.contains("\"found\":\"Box<Int>\"") && txt.contains("\"needed\":\"Box<Int | Null>\""), "variance found/needed: {}", txt);
    let variance2 = "type Box<T> = { value: T }\n\nfn take(b: Box<Int>) {\n}\n\nfn main() {\n  let b: Box<Int | Null> = Box<Int | Null> { value: null }\n  take(b)\n}\n";
    let txt = check_err(&work, "variance2.kriv", variance2);
    assert!(txt.contains("KRV-E323") || txt.contains("KRV-E301"), "no contravariance: {}", txt);
    let eq = "type Box<T> = { value: T }\n\nfn same(a: Box<Int>, b: Box<Int>) -> Bool {\n  return a == b\n}\n";
    check_ok(&work, "eq.kriv", eq);
}

#[test]
fn generic_union_variants_match_exhaustive_patterns() {
    let work = work_dir("g3-generic-union");
    let src = r#"type Maybe<T> = Some(T) | None

type Shape<T> = Circle(T) | Rect { w: Int, h: T } | Empty

type Alias<T> = Maybe<T>

type IntMaybe = Maybe<Int>

test "generic unions" {
  let m: Maybe<Int> = Maybe<Int>.Some(4)
  let v = match m {
    Maybe.Some(x) => x,
    Maybe.None => 0,
  }
  expect v == 4
  let av = match m {
    Alias.Some(x) => x,
    Alias.None => 0,
  }
  expect av == 4
  let im: IntMaybe = IntMaybe.Some(9)
  let iv = match im {
    Alias.Some(x) => x,
    Alias.None => 0,
  }
  expect iv == 9
  let s: Shape<Int> = Shape<Int>.Rect { w: 2, h: 3 }
  let r = match s {
    Shape.Circle(x) => x,
    Shape.Rect { w, h } => w + h,
    Shape.Empty => 0,
  }
  expect r == 5
  let c: Shape<String> = Shape<String>.Circle("c")
  let name = match c {
    Shape.Circle(label) => label,
    Shape.Rect { w: _, h: _ } => "rect",
    Shape.Empty => "empty",
  }
  expect name == "c"
}
"#;
    test_ok(&work, "app.kriv", src);
    let wrong = "type Maybe<T> = Some(T) | None\n\nfn main() {\n  let m: Maybe<Int> = Maybe<Int>.Nope\n}\n";
    let txt = check_err(&work, "wrong.kriv", wrong);
    assert!(txt.contains("KRV-E312"), "wrong variant must be E312: {}", txt);
    let badpat = "type Maybe<T> = Some(T) | None\n\nfn f(m: Maybe<Int>) -> Int {\n  return match m {\n    Maybe.Nope => 0,\n    Maybe.Some(v) => v,\n    Maybe.None => 0,\n  }\n}\n";
    let txt = check_err(&work, "wrong-pat.kriv", badpat);
    assert!(txt.contains("KRV-E315"), "unknown pattern variant must be E315: {}", txt);
    let missing = "type Maybe<T> = Some(T) | None\n\nfn f(m: Maybe<Int>) -> Int {\n  return match m {\n    Maybe.Some(v) => v,\n  }\n}\n";
    let txt = check_err(&work, "missing.kriv", missing);
    assert!(txt.contains("KRV-E313"), "missing arm must be E313: {}", txt);
    let mismatch = "type Maybe<T> = Some(T) | None\n\nfn f(m: Maybe<Int>) -> Int {\n  return match m {\n    Maybe.Some(\"x\") => 0,\n    Maybe.None => 0,\n  }\n}\n";
    let txt = check_err(&work, "mismatch.kriv", mismatch);
    assert!(txt.contains("KRV-E315"), "payload pattern mismatch must be E315: {}", txt);
}

#[test]
fn recursive_generic_node_memoization_equality() {
    let work = work_dir("g3-recursive-node");
    let src = r#"type Node<T> = { value: T, next: Node<T> | Null }

fn total(n: Node<Int>) -> Int {
  let next = n.next
  if next == null {
    return n.value
  }
  return n.value + total(next)
}

fn length<T>(n: Node<T>) -> Int {
  let next = n.next
  if next == null {
    return 1
  }
  return 1 + length<T>(next)
}

test "recursive generic node" {
  let n: Node<Int> = Node<Int> { value: 1, next: Node<Int> { value: 2, next: null } }
  expect total(n) == 3
  let text: Node<String> = Node<String> { value: "a", next: null }
  expect text.value == "a"
}
"#;
    // Remove the explicit call type argument (syntax not allowed).
    let src = src.replace("length<T>(next)", "length(next)");
    test_ok(&work, "app.kriv", &src);
    let mismatch = "type Node<T> = { value: T, next: Node<T> | Null }\n\nfn total(n: Node<Int>) -> Int {\n  return n.value\n}\n\nfn main() {\n  let s: Node<String> = Node<String> { value: \"x\", next: null }\n  let _ = total(s)\n}\n";
    let txt = check_err(&work, "mismatch.kriv", mismatch);
    assert!(txt.contains("KRV-E323"), "nominal recursive mismatch: {}", txt);
}

#[test]
fn polymorphic_type_recursion_cap_e360() {
    let work = work_dir("g3-type-cap");
    let src = "type Loop<T> = { next: Loop<[T]> }\n\nfn make() -> Loop<Int> {\n  fail \"none\"\n}\n";
    let txt = check_err_exact(&work, "cap.kriv", src, "KRV-E360");
    assert!(
        txt.contains("\"line\":1,\"column\":6"),
        "E360 must be placed at the declaration name: {}",
        txt
    );
    assert!(txt.contains("Loop"), "E360 names the declaration: {}", txt);
    let alt = "type Box<T> = { value: T }\n\ntype Alias<T> = Box<T>\n\ninterface Wrap<T> { item: T }\n\nfn use_it<U: Wrap<Int>>(x: U) -> Int {\n  return x.item\n}\n\nfn main() {\n  let b: Box<Int> = Alias<Int> { value: 1 }\n  if b.value != 1 {\n    fail \"x\"\n  }\n}\n";
    check_ok(&work, "cap-alias.kriv", alt);
    let mut params = Vec::new();
    let mut ty = String::from("T");
    for i in 0..65 {
        ty = format!("Box<{}>", ty);
        params.push(format!("p{}: {}", i, ty));
    }
    let many = format!("type Box<T> = {{ value: T }}\n\nfn many<T>({}) {{\n}}\n", params.join(", "));
    check_ok(&work, "symbolic.kriv", &many);
    let cyc = "type Box<T> = { value: T }\n\ntype A = Box<A>\n";
    let txt = check_err_exact(&work, "cycle.kriv", cyc, "KRV-E357");
    assert!(txt.contains("A -> "), "alias cycle through type args: {}", txt);
}

#[test]
fn nested_generic_types_canonical_type_text() {
    let work = work_dir("g3-nested-types");
    let bad = r#"type Box<T> = { value: T }

fn main() {
  let a: Box<Box<Int>> = 1
  let b: Box<[Int | Null]> = 1
  let c: Box<Map<[Int]>> = 1
  let d: [Box<Int>] = 1
  let e: Box<fn(Int) -> String> = 1
  let f: (fn(Box<Int>) -> [String]) | Null = 1
}
"#;
    let txt = check_err(&work, "canon.kriv", bad);
    for needed in [
        "Box<Box<Int>>",
        "Box<[Int | Null]>",
        "Box<Map<[Int]>>",
        "[Box<Int>]",
        "Box<fn(Int) -> String>",
        "(fn(Box<Int>) -> [String]) | Null",
    ] {
        assert!(
            txt.contains(&format!("\"needed\":\"{}\"", needed)),
            "canonical type text missing {}: {}",
            needed,
            txt
        );
    }
    let good = r#"type Box<T> = { value: T }

test "nested generic values" {
  let a: Box<Map<[Int]>> = Box<Map<[Int]>> { value: {} }
  let b: Box<[Int | Null]> = Box<[Int | Null]> { value: [null, 1] }
  let c: [Box<Int>] = [Box<Int> { value: 1 }]
  let d: Box<fn(Int) -> Int> = Box<fn(Int) -> Int> { value: fn(x: Int) -> Int { return x + 1 } }
  expect a.value.len == 0
  let b1 = b.value[1]
  if b1 == null {
    fail "null item"
  }
  expect b1 == 1
  expect c[0].value == 1
  let f = d.value
  expect f(1) == 2
}
"#;
    test_ok(&work, "good.kriv", good);
}

#[test]
fn generic_literal_field_payload_checks() {
    let work = work_dir("g3-literal-checks");
    let src = r#"type Box<T> = { value: T }

type Maybe<T> = Some(T) | Named { value: T }
"#;
    let missing = format!("{}\nfn main() {{\n  let b = Box<Int> {{ }}\n}}\n", src);
    let txt = check_err(&work, "missing.kriv", &missing);
    assert!(txt.contains("KRV-E310"), "missing field must be E310: {}", txt);
    let dup = format!("{}\nfn main() {{\n  let b = Box<Int> {{ value: 1, value: 2 }}\n}}\n", src);
    let txt = check_err(&work, "dup.kriv", &dup);
    assert!(txt.contains("KRV-E311"), "duplicate field must be E311: {}", txt);
    let wrong = format!("{}\nfn main() {{\n  let b = Box<Int> {{ value: \"x\" }}\n}}\n", src);
    let txt = check_err(&work, "wrong.kriv", &wrong);
    assert!(
        txt.contains("KRV-E323") || txt.contains("KRV-E301") || txt.contains("KRV-E310"),
        "wrong field type must be a normal type mismatch: {}",
        txt
    );
    let payload = format!("{}\nfn main() {{\n  let m = Maybe<Int>.Some(\"x\")\n}}\n", src);
    let txt = check_err(&work, "payload.kriv", &payload);
    assert!(
        txt.contains("KRV-E323") || txt.contains("KRV-E301"),
        "wrong payload type must be a normal mismatch: {}",
        txt
    );
    let vmissing = format!("{}\nfn main() {{\n  let m = Maybe<Int>.Named {{ }}\n}}\n", src);
    let txt = check_err(&work, "vmissing.kriv", &vmissing);
    assert!(txt.contains("KRV-E310"), "named variant missing field must be E310: {}", txt);
    let vdup = format!("{}\nfn main() {{\n  let m = Maybe<Int>.Named {{ value: 1, value: 2 }}\n}}\n", src);
    let txt = check_err(&work, "vdup.kriv", &vdup);
    assert!(txt.contains("KRV-E311"), "named variant duplicate field must be E311: {}", txt);
}

#[test]
fn type_parameter_duplicate_reserved_arity_e107_e108_e112_e110_e113_e114() {
    let work = work_dir("g3-type-params");
    let reserved = "type Box<Int> = { value: Int }\n";
    let txt = check_err(&work, "reserved.kriv", reserved);
    assert!(txt.contains("KRV-E107"), "reserved type parameter must be E107: {}", txt);
    let reserved2 = "fn f<T, String>(x: T, y: String) {\n}\n";
    let txt = check_err(&work, "reserved2.kriv", reserved2);
    assert!(txt.contains("KRV-E107"), "reserved builtin type parameter must be E107: {}", txt);
    let dup = "type Pair<T, T> = { a: T, b: T }\n";
    let txt = check_err(&work, "dup.kriv", dup);
    assert!(txt.contains("KRV-E108"), "duplicate type parameter must be E108: {}", txt);
    let shadow = "type T = Int\n\ntype Box<T> = { value: T }\n\nfn f<T>(x: T) -> T {\n  return x\n}\n";
    check_ok(&work, "shadow.kriv", shadow);
    let outside = "type Box<T> = { value: T }\n\nfn f(x: T) {\n}\n";
    let txt = check_err(&work, "outside.kriv", outside);
    assert!(txt.contains("KRV-E110"), "type parameter outside scope must be E110: {}", txt);
    let base = "type Box<T> = { value: T }\n\ntype Point = { x: Int }\n\n";
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "missing",
            "fn f(x: Box) {\n}\n",
            "Box",
            "Box<T>",
        ),
        (
            "extra",
            "fn f(x: Box<Int, String>) {\n}\n",
            "Box<Int, String>",
            "Box<T>",
        ),
        (
            "nongeneric",
            "fn f(p: Point<Int>) {\n}\n",
            "Point<Int>",
            "Point",
        ),
        (
            "param",
            "fn f<T>(x: T<Int>) {\n}\n",
            "T<Int>",
            "T",
        ),
        (
            "literal-missing",
            "fn main() {\n  let b = Box { value: 1 }\n}\n",
            "Box",
            "Box<T>",
        ),
        (
            "literal-extra",
            "fn main() {\n  let p = Point<Int> { x: 1 }\n}\n",
            "Point<Int>",
            "Point",
        ),
    ];
    for (tag, body, found, needed) in cases {
        let src = format!("{}{}", base, body);
        let txt = check_err_exact(&work, &format!("arity-{}.kriv", tag), &src, "KRV-E112");
        assert!(txt.contains("type argument(s)"), "E112 message {}: {}", tag, txt);
        assert!(txt.contains(&format!("\"found\":\"{}\"", found)), "E112 found {}: {}", tag, txt);
        assert!(txt.contains(&format!("\"needed\":\"{}\"", needed)), "E112 needed {}: {}", tag, txt);
    }
    let map_missing = "fn main() {\n  let m: Map = {}\n}\n";
    let txt = check_err(&work, "map-missing.kriv", map_missing);
    assert_eq!(code_count(&txt, "KRV-E112"), 1, "missing Map argument is one E112: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E328"), 0, "no cascaded E328 for an empty map: {}", txt);
    assert_eq!(err_total(&txt), 1, "only E112 for Map = {{}}: {}", txt);
    let unknown = "fn f(x: Nope) {\n}\n";
    let txt = check_err_exact(&work, "unknown.kriv", unknown, "KRV-E110");
    assert!(txt.contains("\"found\":\"Nope\""), "unknown found: {}", txt);
    let dup_iface = "interface I { a: Int, a: String }\n";
    let txt = check_err(&work, "dup-iface.kriv", dup_iface);
    assert!(txt.contains("KRV-E113"), "duplicate interface field must be E113: {}", txt);
    let dup_variant = "type U = A | A\n";
    let txt = check_err(&work, "dup-variant.kriv", dup_variant);
    assert!(txt.contains("KRV-E114"), "duplicate variant must be E114: {}", txt);
    let dup_named = "type U<T> = Named { x: T, x: T } | None\n";
    let txt = check_err(&work, "dup-named.kriv", dup_named);
    assert!(txt.contains("KRV-E113"), "duplicate generic named variant field must be E113: {}", txt);
}

#[test]
fn generic_equality_e354_and_cross_module_generic_types() {
    let work = work_dir("g3-generic-eq-modules");
    let src = r#"type Box<T> = { value: T }

type FBox<T> = { f: fn(T) -> Int }

fn same_null(a: Box<Int> | Null, b: Box<Int> | Null) -> Bool {
  return a == b
}

fn same_fnbox(a: FBox<Int>, b: FBox<Int>) -> Bool {
  return a == b
}

fn main() {
  let n: Box<Int> | Null = null
  if n != null {
    fail "expected null"
  }
}
"#;
    let txt = check_err(&work, "app.kriv", src);
    assert_eq!(code_count(&txt, "KRV-E354"), 1, "one E354 for generic function field: {}", txt);
    assert_eq!(err_total(&txt), 1, "only E354 expected: {}", txt);
    assert!(txt.contains("FBox<Int>"), "E354 found concrete generic text: {}", txt);
    fs::write(work.join("lib.kriv"), "type Box<T> = { value: T }\n\ntype Maybe<T> = Some(T) | None\n\nfn unbox<T>(b: Box<T>) -> T {\n  return b.value\n}\n").unwrap();
    let app = r#"import { Box, Maybe, unbox } from "./lib.kriv"

test "cross-module generics" {
  let b: Box<String> = Box<String> { value: "v" }
  expect unbox(b) == "v"
  let m: Maybe<Int> = Maybe<Int>.Some(5)
  let x = match m {
    Maybe.Some(v) => v,
    Maybe.None => 0,
  }
  expect x == 5
}
"#;
    test_ok(&work, "app.kriv", app);
    let missing_import = "import { unbox } from \"./lib.kriv\"\n\nfn f(b: Box<Int>) {\n}\n";
    let txt = check_err_exact(&work, "missing-import.kriv", missing_import, "KRV-E103");
    assert!(txt.contains("\"state\":\"fix\""), "missing import fix: {}", txt);
    assert!(txt.contains("Box"), "missing import names Box: {}", txt);
}

// ---------------------------------------------------------------------------
// Generic functions and inference (11 tests)
// ---------------------------------------------------------------------------

#[test]
fn generic_calls_inference_direct_nested_nullable() {
    let work = work_dir("g3-infer-basic");
    let src = r#"type Box<T> = { value: T }

fn id<T>(x: T) -> T {
  return x
}

fn head<T>(xs: [T]) -> T {
  return xs[0]
}

fn get_or<T>(m: Map<T>, k: String, d: T) -> T {
  let v = m.get(k)
  if v == null {
    return d
  }
  return v
}

fn box<T>(x: T) -> Box<T> {
  return Box<T> { value: x }
}

fn unwrap_or<T>(v: T | Null, d: T) -> T {
  if v == null {
    return d
  }
  return v
}

fn call_fn<T>(f: fn(T) -> T, x: T) -> T {
  return f(x)
}

test "generic inference" {
  expect id(1) == 1
  expect id("s") == "s"
  let xs = [1, 2]
  expect head(xs) == 1
  let m: Map<Int> = {"a": 1}
  expect get_or(m, "a", 0) == 1
  expect get_or(m, "b", 9) == 9
  let b = box(5)
  expect b.value == 5
  let u = unwrap_or(null, 9)
  expect u == 9
  expect unwrap_or(4, 9) == 4
  expect call_fn(fn(x: Int) -> Int { return x + 1 }, 2) == 3
  let nl = id(null)
  expect nl == null
  let nv: Null = nl
  let _ = nv
}
"#;
    test_ok(&work, "app.kriv", src);
}

#[test]
fn generic_multiple_params_results_transitive_templates() {
    let work = work_dir("g3-infer-multi");
    let src = r#"type Box<T> = { value: T }

type Pair<A, B> = { first: A, second: B }

fn wrap<T>(x: T) -> Box<T> {
  return Box<T> { value: x }
}

fn outer<T>(x: T) -> Box<Box<T>> {
  return wrap(wrap(x))
}

fn both<A, B>(a: A, b: B) -> Pair<A, B> {
  return Pair<A, B> { first: a, second: b }
}

test "transitive generic calls" {
  let o = outer(3)
  expect o.value.value == 3
  let os = outer("x")
  expect os.value.value == "x"
  let p = both(1, "x")
  expect p.first == 1
  expect p.second == "x"
}
"#;
    test_ok(&work, "app.kriv", src);
}

#[test]
fn inference_order_pair_mismatch_nullable_null_unbound() {
    let work = work_dir("g3-infer-order");
    let mismatch = "fn same<T>(a: T, b: T) -> T {\n  return a\n}\n\nfn main() {\n  let x = same(1, \"x\")\n}\n";
    let txt = check_err_exact(&work, "mismatch.kriv", mismatch, "KRV-E323");
    assert!(txt.contains("\"line\":6,\"column\":19"), "E323 at argument 2: {}", txt);
    assert!(txt.contains("\"found\":\"String\"") && txt.contains("\"needed\":\"Int\""));
    let pick = r#"fn pick<T>(v: T | Null, d: T) -> T {
  if v == null {
    return d
  }
  return v
}

fn maybe<T>(v: T | Null) -> T {
  fail "none"
}

test "nullable inference" {
  expect pick(null, 4) == 4
  expect pick(2, 4) == 2
}
"#;
    test_ok(&work, "pick.kriv", pick);
    let unbound = "fn maybe<T>(v: T | Null) -> T {\n  fail \"none\"\n}\n\nfn main() {\n  let x = maybe(null)\n}\n";
    let txt = check_err_exact(&work, "unbound.kriv", unbound, "KRV-E359");
    assert!(txt.contains("\"line\":6"), "E359 at call: {}", txt);
    assert!(txt.contains("cannot infer type parameter T"), "E359 message: {}", txt);
}

#[test]
fn lambda_callback_and_generic_function_argument_e359() {
    let work = work_dir("g3-infer-callback");
    let src = r#"fn id<T>(x: T) -> T {
  return x
}

fn apply<T, U>(f: fn(T) -> U, x: T) -> U {
  return f(x)
}

fn apply_twice<T>(f: fn(T) -> T, x: T) -> T {
  return f(f(x))
}

fn inc(x: Int) -> Int {
  return x + 1
}

test "callbacks" {
  expect apply(fn(n: Int) -> Int { return n * 2 }, 4) == 8
  expect apply(fn(x: String) -> Int { return x.len }, "abc") == 3
  expect apply(inc, 1) == 2
  expect apply_twice(fn(x: Int) -> Int { return x + 1 }, 1) == 3
}
"#;
    test_ok(&work, "app.kriv", src);
    let bad = "fn id<T>(x: T) -> T {\n  return x\n}\n\nfn apply_twice<T>(f: fn(T) -> T, x: T) -> T {\n  return f(f(x))\n}\n\nfn main() {\n  let x = apply_twice(id, 1)\n}\n";
    let txt = check_err_exact(&work, "bad.kriv", bad, "KRV-E359");
    assert!(txt.contains("\"line\":10"), "E359 at id argument: {}", txt);
    let col = bad.lines().nth(9).unwrap().find("id").unwrap() + 1;
    assert!(
        txt.contains(&format!("\"line\":10,\"column\":{}", col)),
        "E359 place must be id: {}",
        txt
    );
}

#[test]
fn empty_list_map_literals_generic_expected_and_e328() {
    let work = work_dir("g3-infer-empty");
    let src = r#"fn count<T>(x: T, xs: [T]) -> Int {
  return xs.len
}

fn mcount<T>(x: T, m: Map<T>) -> Int {
  return m.len
}

test "empty literals" {
  expect count(1, []) == 0
  expect mcount(1, {}) == 0
}
"#;
    test_ok(&work, "app.kriv", src);
    let bare = "fn main() {\n  let xs = []\n}\n";
    let txt = check_err_exact(&work, "bare.kriv", bare, "KRV-E328");
    assert!(txt.contains("[]"), "E328 empty list: {}", txt);
    let bare_map = "fn main() {\n  let m = {}\n}\n";
    let txt = check_err_exact(&work, "bare-map.kriv", bare_map, "KRV-E328");
    assert!(txt.contains("{}"), "E328 empty map: {}", txt);
    let list_first = "fn count<T>(x: T, xs: [T]) -> Int {\n  return xs.len\n}\n\nfn main() {\n  let n = count([], 1)\n}\n";
    let txt = check_err(&work, "list-first.kriv", list_first);
    assert!(txt.contains("KRV-E328"), "empty list before binding must be E328: {}", txt);
    let map_first = "fn mcount<T>(x: T, m: Map<T>) -> Int {\n  return m.len\n}\n\nfn main() {\n  let n = mcount({}, 1)\n}\n";
    let txt = check_err(&work, "map-first.kriv", map_first);
    assert!(txt.contains("KRV-E328"), "empty map before binding must be E328: {}", txt);
}

#[test]
fn interface_bound_generic_calls_function_field_calls() {
    let work = work_dir("g3-bound-calls");
    let src = r#"interface Formatter { format: fn(Int) -> String }

interface Keyed<K> { key: K }

type Prefix = { prefix: String, format: fn(Int) -> String }

type KeyRow = { key: String, extra: Int }

fn show<T: Formatter>(x: T, n: Int) -> String {
  return x.format(n)
}

fn key_of<T: Keyed<String>>(x: T) -> String {
  return x.key
}

test "bounds at calls" {
  let f = Prefix { prefix: "v", format: fn(n: Int) -> String { return "v:" + str.from_int(n) } }
  expect show(f, 3) == "v:3"
  let row = KeyRow { key: "abc", extra: 1 }
  expect key_of(row) == "abc"
}
"#;
    test_ok(&work, "app.kriv", src);
}

#[test]
fn unresolved_type_params_e359_calls_values_bounds_results() {
    let work = work_dir("g3-unresolved");
    let value = "fn id<T>(x: T) -> T {\n  return x\n}\n\nfn main() {\n  let f = id\n}\n";
    let txt = check_err_exact(&work, "value.kriv", value, "KRV-E359");
    assert!(txt.contains("\"line\":6,\"column\":11"), "E359 at generic value name: {}", txt);
    assert!(txt.contains("cannot infer type parameter T"), "E359 message: {}", txt);
    let bound_only = "interface Fmt { format: fn(Int) -> String }\n\nfn only_bound<T: Fmt>(x: Int) -> Int {\n  return x\n}\n\nfn main() {\n  let n = only_bound(1)\n}\n";
    let txt = check_err_exact(&work, "bound.kriv", bound_only, "KRV-E359");
    assert!(txt.contains("\"line\":8"), "E359 at call for bound-only param: {}", txt);
    let result_only = "fn make<T>(x: Int) -> [T] {\n  fail \"none\"\n}\n\nfn main() {\n  let v = make(1)\n}\n";
    let txt = check_err_exact(&work, "result.kriv", result_only, "KRV-E359");
    assert!(txt.contains("\"line\":6"), "E359 at call for result-only param: {}", txt);
    let symbolic_only = "fn make<T>(x: Int) -> [T] {\n  fail \"none\"\n}\n\nfn outer<U>(u: U) -> U {\n  let v = make(1)\n  return u\n}\n";
    let txt = check_err(&work, "symbolic.kriv", symbolic_only);
    assert!(txt.contains("KRV-E359"), "unresolved inner call must be E359: {}", txt);
}

#[test]
fn generic_function_values_expected_types_symbolic_templates_and_needs() {
    let work = work_dir("g3-fn-values");
    let src = r#"type Box<T> = { value: T }

fn id<T>(x: T) -> T {
  return x
}

fn use_id<T>(x: T) -> T {
  let f: fn(T) -> T = id
  return f(x)
}

fn constant<T>(x: T) -> fn() -> T {
  return fn() -> T { return x }
}

fn loud<T>(x: T) -> T needs { console } {
  console.print("x")
  return x
}

test "generic function values" {
  let f: fn(Int) -> Int = id
  expect f(4) == 4
  let make: fn(Int) -> fn() -> Int = constant
  let g = make(5)
  expect g() == 5
  expect use_id(7) == 7
  expect use_id("v") == "v"
  let h: fn(String) -> String = use_id
  expect h("s") == "s"
  let with_needs: fn(Int) -> Int needs { console } = loud
  expect with_needs(1) == 1
  expect fake.output() == ["x"]
}
"#;
    test_ok(&work, "app.kriv", src);
    let mismatch = "fn id<T>(x: T) -> T {\n  return x\n}\n\nfn main() {\n  let g: fn(Int) -> String = id\n}\n";
    let txt = check_err_exact(&work, "mismatch.kriv", mismatch, "KRV-E301");
    assert!(txt.contains("\"found\":\"fn(Int) -> Int\"") || txt.contains("\"found\":\"fn(Int) -> String\""), "generic value mismatch: {}", txt);
    let bad_bound = "interface Fmt { format: fn(Int) -> String }\n\ntype Row = { n: Int }\n\nfn show<T: Fmt>(x: T) -> String {\n  return x.format(1)\n}\n\nfn main() {\n  let f: fn(Row) -> String = show\n}\n";
    let txt = check_err(&work, "bad-bound.kriv", bad_bound);
    assert_eq!(code_count(&txt, "KRV-E358"), 1, "bound failure at generic value: {}", txt);
    assert_eq!(err_total(&txt), 1, "only E358 expected at matching value type: {}", txt);
    assert!(txt.contains("\"line\":10"), "E358 at function-name value: {}", txt);
    assert!(txt.contains("\"found\":\"Row\"") && txt.contains("\"needed\":\"Fmt\""), "E358 fields: {}", txt);
}

#[test]
fn allowed_type_preserving_uses_of_unbounded_t() {
    let work = work_dir("g3-opaque-uses");
    let src = r#"type Box<T> = { value: T }

type Maybe<T> = Some(T) | None

fn identity<U>(u: U) -> U {
  return u
}

fn keep<T>(x: T, n: Int) -> T {
  let y = x
  let xs: [T] = [y, x]
  let m: Map<T> = {"a": x, "b": y}
  let b: Box<T> = Box<T> { value: x }
  let got = b.value
  let mb: Maybe<T> = Maybe<T>.Some(x)
  let from = match mb {
    Maybe.Some(v) => v,
    Maybe.None => y,
  }
  let taken = xs[0]
  let mapped = m.get("a")
  if mapped != null {
    return mapped
  }
  let again = identity(keep(x, 0))
  let _ = [x]
  let _ = {"k": x}
  if n < 0 {
    fail "neg"
  }
  let _ = from
  let _ = taken
  let _ = again
  return got
}

fn stop<T>(x: T) -> T {
  fail "stop"
}

test "type preserving uses" {
  expect keep(5, 1) == 5
  expect keep("s", 3) == "s"
}
"#;
    let txt = test_ok(&work, "app.kriv", src);
    assert!(txt.contains("0 failed"), "bad report: {}", txt);
}

#[test]
fn equality_on_type_parameters_e355_precedence_null_narrowing() {
    let work = work_dir("g3-eq-type-param");
    let src = r#"type Box<T> = { value: T }

fn eq_plain<T>(a: T, b: T) -> Bool {
  return a == b
}

fn eq_list<T>(a: [T], b: [T]) -> Bool {
  return a == b
}

fn eq_box<T>(a: Box<T>, b: Box<T>) -> Bool {
  return a == b
}

fn eq_fn<T>(a: fn(T) -> Int, b: fn(T) -> Int) -> Bool {
  return a == b
}

fn eq_fn2<T>(a: fn(T) -> T, b: fn(T) -> T) -> Bool {
  return a != b
}

fn eq_nullable<T>(a: T | Null, b: T | Null) -> Bool {
  return a == b
}

fn mismatch<T>(a: T, b: Int) -> Bool {
  return a == b
}
"#;
    let txt = check_err(&work, "app.kriv", src);
    assert_eq!(code_count(&txt, "KRV-E355"), 6, "six E355 errors: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E354"), 0, "E355 has precedence over E354: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E319"), 1, "one E319 mismatch: {}", txt);
    for found in ["T", "[T]", "Box<T>", "fn(T) -> Int", "fn(T) -> T", "T | Null"] {
        assert!(txt.contains(&format!("\"found\":\"{}\"", found)), "E355 found {}: {}", found, txt);
    }
    assert!(txt.contains("\"needed\":\"a type without type parameters\""), "E355 needed: {}", txt);
    assert!(txt.contains("\"needed\":\"Int\""), "E319 needed: {}", txt);
    let mismatch_only = "fn mismatch<T>(a: T, b: Int) -> Bool {\n  return a == b\n}\n";
    let txt = check_err_exact(&work, "e319.kriv", mismatch_only, "KRV-E319");
    assert!(txt.contains("\"found\":\"T\"") && txt.contains("\"needed\":\"Int\""), "E319 fields: {}", txt);
    let nullable = r#"fn check_or<T>(x: T | Null, d: T) -> T {
  if x == null {
    return d
  }
  return x
}

fn check_not<T>(x: T | Null, d: T) -> T {
  if x != null {
    return x
  }
  return d
}

test "nullable null checks" {
  expect check_or(null, 5) == 5
  expect check_or(3, 5) == 3
  expect check_not("a", "d") == "a"
  expect check_not(null, "d") == "d"
}
"#;
    test_ok(&work, "nullable.kriv", nullable);
}

#[test]
fn forbidden_operations_on_bare_t_and_recursive_generic_runtime() {
    let work = work_dir("g3-opaque-errors");
    let src = r#"type Box<T> = { value: T }

type Maybe<T> = Some(T) | None

fn member<T>(x: T) {
  let _ = x.f
}

fn index<T>(x: T) {
  let _ = x[0]
}

fn iterate<T>(x: T) {
  for y in x {
    let _ = y
  }
}

fn call_it<T>(x: T) {
  x(1)
}

fn condition<T>(x: T) -> Int {
  if x {
    return 1
  }
  return 0
}

fn add<T>(x: T) -> Int {
  return x + 1
}

fn order<T>(x: T) -> Bool {
  return x < 1
}

fn negate<T>(x: T) -> T {
  return -x
}

fn pat_lit<T>(x: T) -> Int {
  return match x {
    1 => 1,
    _ => 0,
  }
}

fn pat_var<T>(x: T) -> Int {
  return match x {
    Maybe.Some(v) => 1,
    _ => 0,
  }
}
"#;
    let txt = check_err(&work, "app.kriv", src);
    for code in ["KRV-E307", "KRV-E321", "KRV-E327", "KRV-E353", "KRV-E305", "KRV-E315"] {
        assert!(code_count(&txt, code) >= 1, "missing {}: {}", code, txt);
    }
    assert_eq!(code_count(&txt, "KRV-E307"), 1, "one E307: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E321"), 1, "one E321: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E327"), 1, "one E327: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E353"), 1, "one E353: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E305"), 1, "one E305: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E317"), 3, "three E317: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E315"), 2, "two E315: {}", txt);
    assert!(txt.contains("\"found\":\"T\""), "bare T found: {}", txt);
    let runtime = r#"type Box<T> = { value: T }

fn count_down<T>(x: T, n: Int) -> Int {
  if n == 0 {
    return 0
  }
  return count_down(x, n - 1)
}

fn first_arg<T>(a: T, b: T) -> T {
  return a
}

fn make<T>(value: T) -> fn() -> T {
  return fn() -> T { return value }
}

fn unwrap_ok<T>(v: T, ok: Bool) -> T {
  if not ok {
    fail "bad"
  }
  return v
}

test "generic runtime" {
  expect count_down("x", 3) == 0
  let log: [Int] = []
  let record = fn(n: Int) -> Int {
    log.push(n)
    return n
  }
  let got = first_arg(record(1), record(2))
  expect got == 1
  expect log == [1, 2]
  let fi: fn() -> Int = make(5)
  let fs: fn() -> String = make("v")
  expect fi() == 5
  expect fs() == "v"
  expect unwrap_ok(7, true) == 7
  expect_fail unwrap_ok(1, false), "bad"
}
"#;
    test_ok(&work, "runtime.kriv", runtime);
    let main_gen = "fn main<T>() {\n}\n";
    let txt = check_err_exact(&work, "main.kriv", main_gen, "KRV-E331");
    assert!(txt.contains("main must take no type parameters, parameters, or result"), "E331 message: {}", txt);
    assert!(txt.contains("\"found\":\"main header\""), "E331 found: {}", txt);
    assert!(txt.contains("\"needed\":\"fn main()\""), "E331 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E331 state: {}", txt);
}

// ---------------------------------------------------------------------------
// Interfaces, bounds, and modules (8 tests)
// ---------------------------------------------------------------------------

#[test]
fn interface_declarations_fields_from_duplicates_empty_params() {
    let work = work_dir("g3-interface-decl");
    let src = r#"interface Keyed<K> { key: K }

interface HasFrom { from: String, note: fn(String) -> String }

type Row = { from: String, extra: Int, note: fn(String) -> String }

type KeyRow = { key: Int }

fn note_fn(s: String) -> String {
  return s
}

fn get_from<T: HasFrom>(x: T) -> String {
  return x.from
}

fn get_key<T: Keyed<Int>>(x: T) -> Int {
  return x.key
}

test "interface declarations" {
  let row = Row { from: "v", extra: 1, note: note_fn }
  expect get_from(row) == "v"
  let kr = KeyRow { key: 4 }
  expect get_key(kr) == 4
}
"#;
    test_ok(&work, "app.kriv", src);
    let dup = "interface I { a: Int, a: String }\n";
    let txt = check_err(&work, "dup.kriv", dup);
    assert!(txt.contains("KRV-E113"), "duplicate interface field must be E113: {}", txt);
    let empty = "interface Empty {\n}\n";
    let txt = check_err(&work, "empty.kriv", empty);
    assert!(txt.contains("KRV-E007"), "empty interface must be E007: {}", txt);
    let dup_param = "interface Keyed<K, K> { key: K }\n";
    let txt = check_err(&work, "dup-param.kriv", dup_param);
    assert!(txt.contains("KRV-E108"), "duplicate interface param must be E108: {}", txt);
    let reserved_param = "interface Keyed<String> { key: String }\n";
    let txt = check_err(&work, "reserved-param.kriv", reserved_param);
    assert!(txt.contains("KRV-E107"), "reserved interface param must be E107: {}", txt);
    let bound_param = "interface A { x: Int }\n\ninterface Wrap<T: A> { value: T }\n";
    let txt = check_err(&work, "bound-param.kriv", bound_param);
    assert!(txt.contains("KRV-E007"), "interface bound is a syntax error: {}", txt);
}

#[test]
fn interface_only_as_bound_e356_e330_e358_e361_e110_e112_e007() {
    let work = work_dir("g3-interface-bound-only");
    let positions: &[(&str, &str, u32, u32)] = &[
        (
            "param.kriv",
            "interface I { x: Int }\nfn a(x: I) {\n}\n",
            2,
            9,
        ),
        (
            "result.kriv",
            "interface I { x: Int }\nfn b() -> I {\n  fail \"x\"\n}\n",
            2,
            11,
        ),
        (
            "field.kriv",
            "interface I { x: Int }\ntype S = { i: I }\n",
            2,
            15,
        ),
        (
            "alias.kriv",
            "interface I { x: Int }\ntype A = I\n",
            2,
            10,
        ),
        (
            "list.kriv",
            "interface I { x: Int }\nfn f(xs: [I]) {\n}\n",
            2,
            11,
        ),
        (
            "map.kriv",
            "interface I { x: Int }\nfn f(m: Map<I>) {\n}\n",
            2,
            13,
        ),
        (
            "box.kriv",
            "type Box<T> = { value: T }\ninterface I { x: Int }\nfn f(b: Box<I>) {\n}\n",
            3,
            13,
        ),
        (
            "struct-lit.kriv",
            "interface I { x: Int }\nfn main() {\n  let v = I { x: 1 }\n}\n",
            3,
            11,
        ),
    ];
    for (name, src, line, col) in positions {
        let txt = check_err_exact(&work, name, src, "KRV-E356");
        assert!(txt.contains("\"found\":\"I\""), "E356 found {}: {}", name, txt);
        assert!(txt.contains("\"needed\":\"a type\""), "E356 needed {}: {}", name, txt);
        assert!(
            txt.contains(&format!("\"line\":{},\"column\":{}", line, col)),
            "E356 place {}: {}",
            name,
            txt
        );
        assert!(txt.contains("is an interface, not a type"), "E356 message {}: {}", name, txt);
    }
    let iface_pat = "interface I { x: Int }\n\ntype Maybe<T> = Some(T) | None\n\nfn f(m: Maybe<Int>) -> Int {\n  return match m {\n    I.Some(v) => v,\n    Maybe.Some(x) => x,\n    Maybe.None => 0,\n  }\n}\n";
    let txt = check_err_exact(&work, "iface-pat.kriv", iface_pat, "KRV-E356");
    assert!(txt.contains("\"found\":\"I\""), "interface pattern E356 found: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E101"), 0, "no E101 cascade from interface pattern: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E313"), 0, "no E313 cascade from interface pattern: {}", txt);
    let bare = "interface I { x: Int }\nfn main() {\n  let v = I\n}\n";
    let txt = check_err_exact(&work, "bare.kriv", bare, "KRV-E330");
    assert!(txt.contains("\"found\":\"I\""), "E330 value found: {}", txt);
    let callee = "interface I { x: Int }\nfn main() {\n  let v = I(1)\n}\n";
    let txt = check_err_exact(&work, "callee.kriv", callee, "KRV-E330");
    assert!(txt.contains("\"found\":\"I\""), "E330 callee found: {}", txt);
    let struct_lit = "interface I { x: Int }\nfn main() {\n  let v = I { x: 1 }\n}\n";
    let txt = check_err_exact(&work, "lit.kriv", struct_lit, "KRV-E356");
    assert!(txt.contains("\"found\":\"I\""), "E356 struct literal: {}", txt);
    let non_iface = "type P = { x: Int }\nfn f<T: P>(x: T) {\n}\n";
    let txt = check_err_exact(&work, "e361.kriv", non_iface, "KRV-E361");
    assert!(txt.contains("bound must be an interface, found P"), "E361 message: {}", txt);
    assert!(txt.contains("\"found\":\"P\"") && txt.contains("\"needed\":\"declared interface\""), "E361 fields: {}", txt);
    let builtin_bound = "fn f<T: Int>(x: T) {\n}\n";
    let txt = check_err_exact(&work, "e361b.kriv", builtin_bound, "KRV-E361");
    assert!(txt.contains("bound must be an interface, found Int"), "E361 builtin message: {}", txt);
    let undeclared = "fn f<T: Nope>(x: T) {\n}\n";
    let txt = check_err_exact(&work, "e110.kriv", undeclared, "KRV-E110");
    assert!(txt.contains("\"found\":\"Nope\""), "E110 bound found: {}", txt);
    let missing_args = "interface Keyed<K> { key: K }\nfn f<T: Keyed>(x: T) {\n}\n";
    let txt = check_err_exact(&work, "e112a.kriv", missing_args, "KRV-E112");
    assert!(txt.contains("Keyed takes 1 type argument(s)"), "E112 bound message: {}", txt);
    assert!(txt.contains("\"found\":\"Keyed\"") && txt.contains("\"needed\":\"Keyed<K>\""), "E112 bound fields: {}", txt);
    let extra_args = "interface Keyed<K> { key: K }\nfn f<T: Keyed<Int, String>>(x: T) {\n}\n";
    let txt = check_err_exact(&work, "e112b.kriv", extra_args, "KRV-E112");
    assert!(txt.contains("\"found\":\"Keyed<Int, String>\"") && txt.contains("\"needed\":\"Keyed<K>\""), "E112 extra bound fields: {}", txt);
    let nongeneric_args = "interface Fmt { format: fn(Int) -> String }\nfn f<T: Fmt<Int>>(x: T) {\n}\n";
    let txt = check_err_exact(&work, "e112c.kriv", nongeneric_args, "KRV-E112");
    assert!(txt.contains("\"found\":\"Fmt<Int>\"") && txt.contains("\"needed\":\"Fmt\""), "E112 non-generic bound fields: {}", txt);
    let two_bounds = "interface A { x: Int }\n\ninterface B { y: Int }\n\nfn f<T: A + B>(x: T) {\n}\n";
    let txt = check_err(&work, "e007.kriv", two_bounds);
    assert_eq!(code_count(&txt, "KRV-E007"), 1, "multiple bounds is one E007: {}", txt);
}

#[test]
fn structural_conformance_extra_fields_alias_generic_builtin_needs_subset() {
    let work = work_dir("g3-conformance-ok");
    let src = r#"interface Named { name: String }

interface Fmt { format: fn(Int) -> String }

interface NeedsLogger { log: fn(String) needs { console } }

interface MethodUrl { method: String, url: String }

interface HasStatus { status: Int }

type AliasName = String

type Person = { age: Int, name: AliasName, extra: Bool }

type Wrap<T> = { flag: Bool, format: fn(Int) -> String, tag: T }

type Quiet = { log: fn(String) }

type Logger = { log: fn(String) needs { console } }

fn greet<T: Named>(x: T) -> String {
  return "hi " + x.name
}

fn render<T: Fmt>(x: T, n: Int) -> String {
  return x.format(n)
}

fn emit<T: NeedsLogger>(x: T, msg: String) needs { console } {
  x.log(msg)
}

fn url_of<T: MethodUrl>(x: T) -> String {
  return x.url
}

fn uses_request(r: HttpRequest) -> String {
  return url_of(r)
}

fn status_of<T: HasStatus>(x: T) -> Int {
  return x.status
}

fn uses_response(r: HttpResponse) -> Int {
  return status_of(r)
}

fn quiet(msg: String) {
}

test "structural conformance" {
  let p = Person { name: "a", age: 1, extra: true }
  expect greet(p) == "hi a"
  let w: Wrap<Int> = Wrap<Int> { flag: true, format: fn(n: Int) -> String { return str.from_int(n) }, tag: 7 }
  expect render(w, 3) == "3"
  let q = Quiet { log: quiet }
  emit(q, "x")
  expect fake.output().len == 0
  let l = Logger { log: fn(msg: String) { console.print(msg) } }
  emit(l, "y")
  expect fake.output() == ["y"]
  let _ = uses_request
  let _ = uses_response
}
"#;
    test_ok(&work, "app.kriv", src);
}

#[test]
fn conformance_failures_e358_exact_calls_and_values() {
    let work = work_dir("g3-conformance-err");
    let missing = r#"interface Fmt { format: fn(Int) -> String }

type NoFmt = { n: Int }

fn render<T: Fmt>(x: T) -> String {
  return x.format(1)
}

fn main() {
  let x = NoFmt { n: 1 }
  let s = render(x)
}
"#;
    let txt = check_err_exact(&work, "missing.kriv", missing, "KRV-E358");
    assert!(txt.contains("type NoFmt does not implement Fmt"), "E358 message: {}", txt);
    assert!(txt.contains("\"found\":\"NoFmt\"") && txt.contains("\"needed\":\"Fmt\""), "E358 fields: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E358 state: {}", txt);
    assert!(txt.contains("\"line\":11,\"column\":11"), "E358 callee place: {}", txt);
    let wrong_type = r#"interface Fmt { format: fn(Int) -> String }

type BadFmt = { format: fn(String) -> String }

fn render<T: Fmt>(x: T) -> String {
  return x.format(1)
}

fn main() {
  let x = BadFmt { format: fn(s: String) -> String { return s } }
  let s = render(x)
}
"#;
    let txt = check_err_exact(&work, "wrong.kriv", wrong_type, "KRV-E358");
    assert!(txt.contains("\"found\":\"BadFmt\"") && txt.contains("\"needed\":\"Fmt\""), "E358 wrong field type: {}", txt);
    let needs = r#"interface Pure { format: fn(Int) -> String }

type Loud = { format: fn(Int) -> String needs { console } }

fn loud(n: Int) -> String needs { console } {
  console.print("x")
  return str.from_int(n)
}

fn render<T: Pure>(x: T) -> String {
  return x.format(1)
}

fn main() {
  let x = Loud { format: loud }
  let s = render(x)
}
"#;
    let txt = check_err_exact(&work, "needs.kriv", needs, "KRV-E358");
    assert!(txt.contains("\"found\":\"Loud\"") && txt.contains("\"needed\":\"Pure\""), "E358 needs subset: {}", txt);
    let scalar = r#"interface Fmt { format: fn(Int) -> String }

fn render<T: Fmt>(x: T) -> String {
  return x.format(1)
}

fn main() {
  let s = render(1)
}
"#;
    let txt = check_err_exact(&work, "scalar.kriv", scalar, "KRV-E358");
    assert!(txt.contains("type Int does not implement Fmt"), "E358 non-struct message: {}", txt);
    assert!(txt.contains("\"found\":\"Int\"") && txt.contains("\"needed\":\"Fmt\""), "E358 non-struct fields: {}", txt);
    let value = r#"interface Fmt { format: fn(Int) -> String }

type Row = { n: Int }

fn show<T: Fmt>(x: T) -> String {
  return x.format(1)
}

fn main() {
  let f: fn(Row) -> String = show
}
"#;
    let txt = check_err_exact(&work, "value.kriv", value, "KRV-E358");
    assert!(txt.contains("\"found\":\"Row\"") && txt.contains("\"needed\":\"Fmt\""), "E358 value fields: {}", txt);
    assert!(txt.contains("\"line\":10,\"column\":30"), "E358 value name place: {}", txt);
}

#[test]
fn bound_propagation_symbolic_checks_interface_fit_generic_struct() {
    let work = work_dir("g3-bound-propagation");
    let clean = r#"interface Formatter { format: fn(Int) -> String }

interface Smaller { format: fn(Int) -> String }

interface Bigger { format: fn(Int) -> String, extra: Int }

interface HasInt { value: Int }

type IntWrap<T> = { tag: T, value: Int }

type Full = { format: fn(Int) -> String, extra: Int }

fn render<T: Formatter>(x: T, n: Int) -> String {
  return x.format(n)
}

fn describe<T: Formatter>(x: T, n: Int) -> String {
  return render(x, n)
}

fn take_small<T: Smaller>(x: T) -> String {
  return x.format(1)
}

fn pass_big<T: Bigger>(x: T) -> String {
  return take_small(x)
}

fn need_int<T: HasInt>(x: T) -> Int {
  return x.value
}

fn wrap_need<U>(u: U) -> Int {
  return need_int(IntWrap<U> { tag: u, value: 1 })
}

test "bound propagation" {
  let f = Full { format: fn(n: Int) -> String { return str.from_int(n) }, extra: 1 }
  expect describe(f, 2) == "2"
  expect pass_big(f) == "1"
  expect wrap_need("x") == 1
  expect wrap_need(4) == 1
}
"#;
    test_ok(&work, "app.kriv", clean);
    let bad = r#"interface Formatter { format: fn(Int) -> String }

interface Other { n: Int }

fn render<T: Formatter>(x: T, n: Int) -> String {
  return x.format(n)
}

fn bad_none<T>(x: T) -> String {
  return render(x, 1)
}

fn bad_weak<T: Other>(x: T) -> String {
  return render(x, 1)
}
"#;
    let txt = check_err(&work, "bad.kriv", bad);
    assert_eq!(code_count(&txt, "KRV-E358"), 2, "two symbolic E358: {}", txt);
    assert_eq!(err_total(&txt), 2, "only the two E358: {}", txt);
    assert!(txt.contains("\"found\":\"T\"") && txt.contains("\"needed\":\"Formatter\""), "symbolic E358 fields: {}", txt);
    assert!(txt.contains("\"line\":10,\"column\":10"), "bad_none place at callee: {}", txt);
    assert!(txt.contains("\"line\":14,\"column\":10"), "bad_weak place at callee: {}", txt);
}

#[test]
fn bound_field_reads_calls_mutation_and_errors() {
    let work = work_dir("g3-bound-fields");
    let src = r#"interface Formatter { format: fn(Int) -> String }

interface Keyed<K> { key: K }

interface Sink { put: fn(String) }

interface MaybeFmt { maybe_format: (fn(Int) -> String) | Null }

interface Holder { inner: Cell, xs: [Int] }

type Cell = { n: Int }

type Impl = { inner: Cell, xs: [Int] }

type Fmt = { format: fn(Int) -> String }

type MaybeImpl = { maybe_format: (fn(Int) -> String) | Null }

fn show<T: Formatter>(x: T) -> String {
  return x.format(2)
}

fn call_narrow<T: MaybeFmt>(x: T) -> String {
  let f = x.maybe_format
  if f == null {
    fail "none"
  }
  return f(1)
}

fn mutate<T: Holder>(h: T) {
  h.inner.n = 5
  h.xs[0] = 9
}

test "bound fields" {
  let f = Fmt { format: fn(n: Int) -> String { return str.from_int(n) } }
  expect show(f) == "2"
  let present = MaybeImpl { maybe_format: fn(n: Int) -> String { return "n" + str.from_int(n) } }
  expect call_narrow(present) == "n1"
  let absent = MaybeImpl { maybe_format: null }
  expect_fail call_narrow(absent), "none"
  let h = Impl { inner: Cell { n: 1 }, xs: [0, 1] }
  mutate(h)
  expect h.inner.n == 5
  expect h.xs[0] == 9
}
"#;
    test_ok(&work, "app.kriv", src);
    let args = "interface Formatter { format: fn(Int) -> String }\n\nfn bad<T: Formatter>(f: T) {\n  let _ = f.format(\"x\")\n}\n";
    let txt = check_err_exact(&work, "args.kriv", args, "KRV-E323");
    assert!(txt.contains("\"found\":\"String\"") && txt.contains("\"needed\":\"Int\""), "E323 field arg fields: {}", txt);
    let e339 = "interface Sink { put: fn(String) }\n\nfn bad<T: Sink>(s: T) {\n  s.put(1)\n}\n";
    let txt = check_err_exact(&work, "e339.kriv", e339, "KRV-E339");
    assert!(txt.contains("needs String, found Int"), "E339 message: {}", txt);
    assert!(txt.contains("\"found\":\"1\"") && txt.contains("\"needed\":\"str.from_int(1)\""), "E339 fields: {}", txt);
    assert!(txt.contains("\"state\":\"fix\""), "E339 fix state: {}", txt);
    assert!(txt.contains("str.from_int(1)"), "E339 fix patch: {}", txt);
    let e322 = "interface Sink { put: fn(String) }\n\nfn bad<T: Sink>(s: T) {\n  s.put()\n}\n";
    let txt = check_err_exact(&work, "e322.kriv", e322, "KRV-E322");
    assert!(txt.contains("s.put"), "E322 callee text: {}", txt);
    assert!(txt.contains("\"found\":\"0\"") || txt.contains("takes 1"), "E322 arity: {}", txt);
    let non_fn = "interface Keyed<K> { key: K }\n\nfn bad<T: Keyed<String>>(x: T) {\n  let _ = x.key(1)\n}\n";
    let txt = check_err_exact(&work, "nonfn.kriv", non_fn, "KRV-E353");
    assert!(txt.contains("\"found\":\"String\""), "E353 non-function field: {}", txt);
    let nullable = "interface MaybeFmt { maybe_format: (fn(Int) -> String) | Null }\n\nfn bad<T: MaybeFmt>(x: T) {\n  let _ = x.maybe_format(1)\n}\n";
    let txt = check_err_exact(&work, "nullable.kriv", nullable, "KRV-E353");
    assert!(txt.contains("(fn(Int) -> String) | Null"), "E353 nullable function field: {}", txt);
    let unknown = "interface Fmt { format: fn(Int) -> String }\n\nfn bad<T: Fmt>(x: T) {\n  let _ = x.nope\n}\n";
    let txt = check_err_exact(&work, "unknown.kriv", unknown, "KRV-E307");
    assert!(txt.contains("nope"), "E307 unknown bound field: {}", txt);
    let assign = "interface Keyed<K> { key: K }\n\nfn bad<T: Keyed<String>>(x: T, v: String) {\n  x.key = v\n}\n";
    let txt = check_err_exact(&work, "assign.kriv", assign, "KRV-E326");
    assert!(txt.contains("cannot assign to x.key"), "E326 message: {}", txt);
    assert!(txt.contains("\"found\":\"x.key\""), "E326 found: {}", txt);
    assert!(txt.contains("\"needed\":\"assignable name, field or list element\""), "E326 needed: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E326 no-fix: {}", txt);
}

#[test]
fn generic_interface_bounds_with_args_substitution() {
    let work = work_dir("g3-generic-bounds");
    let src = r#"interface Keyed<K> { key: K }

type KeyString = { key: String, n: Int }

type KeyInt = { key: Int }

fn key_from<A, T: Keyed<A>>(a: A, x: T) -> A {
  return x.key
}

fn key_string<T: Keyed<String>>(x: T) -> String {
  return x.key
}

test "generic interface bounds" {
  let s = KeyString { key: "k", n: 1 }
  expect key_from("z", s) == "k"
  let i = KeyInt { key: 4 }
  expect key_from(0, i) == 4
  let get: fn(KeyString) -> String = key_string
  expect get(s) == "k"
}
"#;
    test_ok(&work, "app.kriv", src);
    let bad = "interface Keyed<K> { key: K }\n\ntype KeyInt = { key: Int }\n\nfn key_string<T: Keyed<String>>(x: T) -> String {\n  return x.key\n}\n\nfn main() {\n  let get: fn(KeyInt) -> String = key_string\n}\n";
    let txt = check_err(&work, "bad.kriv", bad);
    assert!(txt.contains("KRV-E358"), "wrong generic bound argument: {}", txt);
    assert!(txt.contains("\"found\":\"KeyInt\""), "bound failure found concrete struct: {}", txt);
    assert!(txt.contains("Keyed<String>"), "bound failure needed substituted bound: {}", txt);
}

#[test]
fn interface_imports_module_boundary_and_e103_fix() {
    let work = work_dir("g3-interface-modules");
    fs::write(
        work.join("lib.kriv"),
        r#"interface Fmt { format: fn(Int) -> String }

interface Keyed<K> { key: K }

type Good = { extra: Int, format: fn(Int) -> String }

fn render<T: Fmt>(x: T) -> String {
  return x.format(1)
}
"#,
    )
    .unwrap();
    let app = r#"import { Fmt, Good, render } from "./lib.kriv"

type Local = { format: fn(Int) -> String }

fn describe<T: Fmt>(x: T) -> String {
  return x.format(2)
}

test "module interfaces" {
  let good = Good { extra: 1, format: fn(n: Int) -> String { return str.from_int(n) } }
  expect render(good) == "1"
  let local = Local { format: fn(n: Int) -> String { return str.from_int(n) } }
  expect describe(local) == "2"
}
"#;
    test_ok(&work, "app.kriv", app);
    let no_iface_import = r#"import { Good, render } from "./lib.kriv"

test "imported bound" {
  let good = Good { extra: 1, format: fn(n: Int) -> String { return str.from_int(n) } }
  expect render(good) == "1"
}
"#;
    test_ok(&work, "no-iface.kriv", no_iface_import);
    let missing = r#"import { Good, render } from "./lib.kriv"

fn describe<T: Fmt>(x: T) {
}

fn main() {
}
"#;
    let txt = check_err_exact(&work, "missing.kriv", missing, "KRV-E103");
    assert!(txt.contains("\"state\":\"fix\""), "E103 fix state: {}", txt);
    assert!(txt.contains("Fmt, Good, render"), "E103 sorted fix: {}", txt);
    assert!(txt.contains("Good, render"), "E103 old line: {}", txt);
}

// ---------------------------------------------------------------------------
// Needs, exact errors, example, and validation (9 tests)
// ---------------------------------------------------------------------------

#[test]
fn generic_needs_direct_transitive_values_bound_fields() {
    let work = work_dir("g3-needs");
    let clean = r#"interface Logger { log: fn(String) needs { console } }

type ConsoleLogger = { log: fn(String) needs { console } }

type Holder = { run: fn(Int) needs { console } }

fn print_msg(msg: String) needs { console } {
  console.print(msg)
}

fn show<T>(x: T, n: Int) needs { console } {
  console.print(str.from_int(n))
}

fn emit<T: Logger>(l: T, msg: String) needs { console } {
  l.log(msg)
}

fn log_val<T>(x: T) needs { console } {
  console.print("v")
}

test "needs through generics" {
  show(1, 2)
  let l = ConsoleLogger { log: print_msg }
  emit(l, "hi")
  let f: fn(Int) needs { console } = log_val
  f(1)
  expect fake.output() == ["2", "hi", "v"]
}
"#;
    test_ok(&work, "app.kriv", clean);
    let chain = r#"fn helper<T>(x: T, n: Int) needs { console } {
  console.print(str.from_int(n))
}

fn mid<T>(x: T, n: Int) {
  helper(x, n)
}

fn top<T>(x: T, n: Int) {
  mid(x, n)
}

fn main() {
  top(1, 2)
}
"#;
    fs::write(work.join("chain.kriv"), chain).unwrap();
    let out = run_v1(&["check", "--json", "chain.kriv"], &work);
    let txt = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "chain needs check must fail");
    assert_eq!(code_count(&txt, "KRV-E204"), 1, "one chained E204 with all edits: {}", txt);
    assert_eq!(err_total(&txt), 1, "only E204 in chain: {}", txt);
    assert!(txt.contains("mid calls helper, which needs console. mid does not list it."), "mid message: {}", txt);
    assert!(txt.contains("\"edits\":3") || txt.matches("\"old\":\"{\"").count() == 3, "chain fix covers three functions: {}", txt);
    assert!(txt.contains("\"state\":\"fix\""), "E204 fix state: {}", txt);
    let fix = run_v1(&["fix", "--json", "chain.kriv"], &work);
    assert!(fix.status.success(), "chain fix failed: {}{}", stdout(&fix), stderr(&fix));
    let fixed = fs::read_to_string(work.join("chain.kriv")).unwrap();
    assert!(fixed.contains("fn mid<T>(x: T, n: Int) needs { console } {"), "mid fixed: {}", fixed);
    assert!(fixed.contains("fn top<T>(x: T, n: Int) needs { console } {"), "top fixed: {}", fixed);
    assert!(fixed.contains("fn main() needs { console } {"), "main fixed: {}", fixed);
    check_clean(&work, "chain.kriv");
    let e205 = "fn quiet<T>(x: T) needs { console } {\n}\n\nfn main() {\n  quiet(1)\n}\n";
    let txt = check_err(&work, "unused.kriv", e205);
    assert_eq!(code_count(&txt, "KRV-E205"), 1, "one E205: {}", txt);
    assert!(txt.contains("quiet lists console, but nothing in it needs console."), "E205 message: {}", txt);
    assert!(txt.contains("\"old\":\" needs { console }\",\"new\":\"\""), "E205 removal fix: {}", txt);
    let net = r#"interface Net { connect: fn(String, Int) -> Tcp needs { net } }

type NetImpl = { connect: fn(String, Int) -> Tcp needs { net } }

fn dial(h: String, p: Int) -> Tcp needs { net } {
  return net.connect(h, p)
}

fn open<T: Net>(x: T) needs { net } {
  let _ = x.connect("h", 1)
}

test "net through generic" {
  let n = NetImpl { connect: dial }
  open(n)
}
"#;
    let txt = check_err(&work, "net.kriv", net);
    assert_eq!(code_count(&txt, "KRV-E401"), 1, "one E401 in the test root: {}", txt);
    assert!(txt.contains("test needs net, which has no fake provider"), "E401 message: {}", txt);
    assert!(txt.contains("\"state\":\"no-fix\""), "E401 no-fix: {}", txt);
}

#[test]
fn new_error_rows_exact_message_found_needed_state_nofix() {
    let work = work_dir("g3-new-rows");
    let spec = run_v1(&["spec"], &work);
    let txt = stdout(&spec);
    let templates = [
        "- `KRV-E355` no-fix — `cannot compare {found}; it contains a type parameter`",
        "- `KRV-E356` no-fix — `{found} is an interface, not a type`",
        "- `KRV-E357` no-fix — `type alias cycle: {chain}`",
        "- `KRV-E358` no-fix — `type {found} does not implement {needed}`",
        "- `KRV-E359` no-fix — `cannot infer type parameter {name}`",
        "- `KRV-E360` no-fix — `generic instantiation limit exceeded for {name}`",
        "- `KRV-E361` no-fix — `bound must be an interface, found {found}`",
    ];
    for line in templates {
        assert!(txt.contains(line), "missing v1 spec template: {}", line);
    }
    let reasons = [
        "- `KRV-E355` — Equality needs a concrete type without type parameters; only `null` checks are allowed on a nullable type parameter; instantiate for other comparisons.",
        "- `KRV-E356` — Interfaces are field contracts usable only as generic function type-parameter bounds, not values or runtime types.",
        "- `KRV-E357` — Alias expansion must end at a concrete type; break the cycle.",
        "- `KRV-E358` — A bound requires a struct with every interface field at a fitting type; add missing fields or fix field types; at a symbolic check, a type parameter satisfies the bound only through a same-or-fitting declared interface bound, or a substituted generic struct field set.",
        "- `KRV-E359` — No argument or expected type fixes this parameter, and explicit type arguments do not exist in this set.",
        "- `KRV-E360` — Each distinct generic type or function instance expands at codegen; generic type and function declarations may have at most 64 concrete instances; aliases and interface bounds emit no code and are not counted; remove polymorphic recursion or use a non-generic helper.",
        "- `KRV-E361` — Only interface names can constrain a generic function type parameter; use an interface declaration.",
    ];
    for line in reasons {
        assert!(txt.contains(line), "missing v1 spec no-fix reason: {}", line);
    }
    let cases: &[(&str, &str, &str, &str, &str, &str)] = &[
        (
            "e355.kriv",
            "fn same<T>(a: T, b: T) -> Bool {\n  return a == b\n}\n",
            "KRV-E355",
            "cannot compare T; it contains a type parameter",
            "T",
            "a type without type parameters",
        ),
        (
            "e356.kriv",
            "interface I { x: Int }\nfn f(x: I) {\n}\n",
            "KRV-E356",
            "I is an interface, not a type",
            "I",
            "a type",
        ),
        (
            "e357.kriv",
            "type A = A\n",
            "KRV-E357",
            "type alias cycle: e357.kriv.A -> e357.kriv.A",
            "e357.kriv.A -> e357.kriv.A",
            "acyclic aliases",
        ),
        (
            "e358.kriv",
            "interface Fmt { format: fn(Int) -> String }\n\ntype Row = { n: Int }\n\nfn show<T: Fmt>(x: T) -> String {\n  return x.format(1)\n}\n\nfn main() {\n  let f: fn(Row) -> String = show\n}\n",
            "KRV-E358",
            "type Row does not implement Fmt",
            "Row",
            "Fmt",
        ),
        (
            "e359.kriv",
            "fn id<T>(x: T) -> T {\n  return x\n}\n\nfn main() {\n  let f = id\n}\n",
            "KRV-E359",
            "cannot infer type parameter T",
            "T",
            "a typed argument or expected function type",
        ),
        (
            "e360.kriv",
            "type Loop<T> = { next: Loop<[T]> }\n\nfn main() {\n  let l: Loop<Int> = Loop<Int> { next: null }\n}\n",
            "KRV-E360",
            "generic instantiation limit exceeded for Loop",
            "Loop",
            "at most 64 distinct instantiations",
        ),
        (
            "e361.kriv",
            "type P = { x: Int }\nfn f<T: P>(x: T) {\n}\n",
            "KRV-E361",
            "bound must be an interface, found P",
            "P",
            "declared interface",
        ),
    ];
    for (name, src, code, message, found, needed) in cases {
        let out = check_err(&work, name, src);
        assert!(out.contains(&format!("\"code\":\"{}\"", code)), "row {} code missing: {}", code, out);
        assert!(out.contains("\"state\":\"no-fix\""), "row {} state: {}", code, out);
        assert!(out.contains(&format!("\"message\":\"{}\"", message)), "row {} message: {}", code, out);
        assert!(out.contains(&format!("\"found\":\"{}\"", found)), "row {} found: {}", code, out);
        assert!(out.contains(&format!("\"needed\":\"{}\"", needed)), "row {} needed: {}", code, out);
    }
}

#[test]
fn updated_error_rows_and_independent_errors_no_cascades() {
    let work = work_dir("g3-independent-errors");
    let src = r#"type Box<T> = { value: T }

interface Fmt { format: fn(Int) -> String }

type Bad = { n: Int }

fn render<T: Fmt>(x: T) -> String {
  return x.format(1)
}

fn same<T>(a: T, b: T) -> Bool {
  return a == b
}

fn main() {
  let s: String = 1
  let bad = Bad { n: 1 }
  let x = render(bad)
  let box = Box<Int> { value: "x" }
  let pick = same(1, 1)
  let z: Int = pick
  let _ = s
  let _ = x
  let _ = box
  let _ = z
}
"#;
    let txt = check_err(&work, "app.kriv", src);
    assert_eq!(code_count(&txt, "KRV-E355"), 1, "generic body E355 once: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E358"), 1, "call E358 once: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E323"), 0, "field mismatch uses E301: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E301"), 3, "two let mismatches and one field mismatch: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E319"), 0, "no cascaded E319: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E307"), 0, "no cascaded E307: {}", txt);
    assert_eq!(code_count(&txt, "KRV-E302"), 0, "no cascaded E302: {}", txt);
    assert_eq!(err_total(&txt), 5, "five independent errors: {}", txt);
}

#[test]
fn runtime_evaluation_order_and_failure_propagation() {
    let work = work_dir("g3-runtime-order");
    let src = r#"type Box<T> = { value: T }

type Pair<A, B> = { first: A, second: B }

type Maybe<T> = Some(T) | None

fn pair<A, B>(a: A, b: B) -> Pair<A, B> {
  return Pair<A, B> { first: a, second: b }
}

fn make_pair<A, B>(a: A, b: B) -> Pair<A, B> {
  return pair(a, b)
}

fn id<T>(x: T) -> T {
  return x
}

fn boom<T>(x: T) -> T {
  fail "boom"
}

test "runtime order" {
  let log: [Int] = []
  let step = fn(n: Int) -> Int {
    log.push(n)
    return n
  }
  let b = Box<Int> { value: step(1) }
  expect b.value == 1
  let p = make_pair(step(2), step(3))
  expect p.first == 2
  expect p.second == 3
  let m: Maybe<Int> = Maybe<Int>.Some(step(4))
  let v = match m {
    Maybe.Some(x) => x,
    Maybe.None => 0,
  }
  expect v == 4
  let f: fn(Int) -> Int = id
  expect f(step(5)) == 5
  expect log == [1, 2, 3, 4, 5]
  expect_fail boom(step(6)), "boom"
  expect log == [1, 2, 3, 4, 5, 6]
}
"#;
    test_ok(&work, "app.kriv", src);
}

#[test]
fn formatter_edge_cases_generics_comments_idempotence() {
    let work = work_dir("g3-formatter-edge");
    let messy = r#"# keep this comment


type Box<T> = { value: T } # box

interface Keyed<K> { key: K, from: String }


type Pair<A, B> = { first: A, second: B }


type Maybe<T> = Some(T) | None


type Alias = Box<Box<Int>>


fn show<T: Keyed<String>>(x: T, n: Int) -> String {
  return x.from
}


fn main() {
  let b = Box<Box<Int>> { value: Box<Int> { value: 1 }, }
  let p = Pair<Int, String> { first: 1, second: "x", }
  let m: Maybe<Int> = Maybe<Int>.Some(2)
  let v = match m {
    Maybe.Some(x) => x,
    Maybe.None => 0,
  }
  let _ = v
  let _ = p
  let _ = b
}
"#;
    let formatted = fmt_canonical(&work, "app.kriv", messy);
    assert!(formatted.contains("# keep this comment"), "comment preserved: {}", formatted);
    assert!(formatted.contains("# box"), "inline comment preserved: {}", formatted);
    assert!(formatted.contains("interface Keyed<K> { key: K, from: String }"), "interface canonical: {}", formatted);
    assert!(formatted.contains("type Alias = Box<Box<Int>>"), "alias canonical: {}", formatted);
    assert!(formatted.contains("fn show<T: Keyed<String>>(x: T, n: Int) -> String {"), "bound canonical: {}", formatted);
    assert!(formatted.contains("Box<Box<Int>> { value: Box<Int> { value: 1 } }"), "generic literal canonical: {}", formatted);
    assert!(formatted.contains("Maybe.Some(x) => x,"), "pattern without type args canonical: {}", formatted);
    assert!(formatted.ends_with('\n') && !formatted.contains("  \n"), "whitespace canonical");
    let again = fmt_text(&work, "app.kriv", &formatted);
    assert_eq!(again, formatted, "formatting twice must be identical");
}

#[test]
fn v0_gating_and_v0_spec_catalog_frozen() {
    let work = work_dir("g3-v0-frozen");
    let cases: &[&str] = &[
        "type Box<T> = { value: T }\n",
        "interface Fmt { format: fn(Int) -> String }\n",
        "fn id<T>(x: T) -> T {\n  return x\n}\n",
        "type A = Int\n\nfn main() {\n  let x: A = 1\n}\n",
    ];
    for (i, src) in cases.iter().enumerate() {
        let name = format!("v0-{}.kriv", i);
        fs::write(work.join(&name), src).unwrap();
        let out = run_v0(&["check", "--json", &name], &work);
        assert_eq!(out.status.code(), Some(1), "v0 must reject G3 source {}", name);
        let txt = stdout(&out);
        for code in ["KRV-E355", "KRV-E356", "KRV-E357", "KRV-E358", "KRV-E359", "KRV-E360", "KRV-E361"] {
            assert!(!txt.contains(code), "v0 must not know {}: {}", code, txt);
        }
        assert!(
            txt.contains("KRV-E007") || txt.contains("KRV-E110") || txt.contains("KRV-E111") || txt.contains("KRV-E301"),
            "v0 syntax/type error {}: {}",
            name,
            txt
        );
    }
    let spec = run_v0(&["spec"], &work);
    assert!(spec.status.success(), "v0 spec failed: {}", stderr(&spec));
    let txt = stdout(&spec);
    assert!(!txt.contains("KRV-E355"), "v0 catalog must not list G3 rows");
    assert!(!txt.contains("Keywords: `fn` `type` `interface`"), "v0 keyword list frozen");
    let v0_reference = fs::read_to_string(repo_root().join("spec/reference.md")).unwrap();
    assert!(!v0_reference.contains("KRV-E355"), "v0 reference frozen");
    assert!(v0_reference.contains("Keywords: `fn` `type` `import` `from`"), "v0 reference keyword line frozen");
}

#[test]
fn example_program_test_and_formatter_roundtrip() {
    let work = work_dir("g3-example");
    let src = repo_root().join("examples/v1-generics");
    let names = ["contracts.kriv", "ops.kriv", "app.kriv"];
    for name in names {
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
    let check = run_v1(&["check", "--json", "app.kriv"], &work);
    assert!(check.status.success(), "example check failed: {}{}", stdout(&check), stderr(&check));
    assert_eq!(stdout(&check).trim(), "[]");
    for label in ["normal", "second"] {
        let out = run_v1(&["test", "app.kriv"], &work);
        let txt = stdout(&out);
        assert!(
            out.status.success(),
            "example tests failed ({}): {}{}",
            label,
            txt,
            stderr(&out)
        );
        assert!(txt.contains("3 test(s): 3 passed, 0 failed"), "bad report ({}): {}", label, txt);
        assert!(txt.contains("PASS  generic types and aliases"), "missing test 1: {}", txt);
        assert!(txt.contains("PASS  interfaces and bounds"), "missing test 2: {}", txt);
        assert!(txt.contains("PASS  first and needs"), "missing test 3: {}", txt);
    }
    // Reverse the order of the three tests in a temp copy and run again.
    let app_text = fs::read_to_string(work.join("app.kriv")).unwrap();
    let tests: Vec<&str> = app_text.split("\n\ntest \"").collect();
    assert_eq!(tests.len(), 4, "expected header and three tests");
    let header = tests[0].to_string();
    let mut reversed = header.clone();
    for i in (1..4).rev() {
        reversed.push_str("\n\ntest \"");
        reversed.push_str(tests[i]);
    }
    reversed.push('\n');
    let rev = test_ok(&work, "app-reversed.kriv", &reversed);
    assert!(rev.contains("3 test(s): 3 passed, 0 failed"), "reversed report: {}", rev);
}

#[test]
fn generic_type_and_function_cap_placement_and_boundary_cases() {
    let work = work_dir("g3-cap-function");
    let src = "fn grow<T>(x: T) {\n  let _ = grow([x])\n}\n\nfn main() {\n  grow(1)\n}\n";
    let txt = check_err_exact(&work, "cap.kriv", src, "KRV-E360");
    assert!(
        txt.contains("\"line\":1,\"column\":4"),
        "function cap E360 at declaration name: {}",
        txt
    );
    assert!(txt.contains("generic instantiation limit exceeded for grow"), "function cap message: {}", txt);
    assert!(txt.contains("\"found\":\"grow\"") && txt.contains("\"needed\":\"at most 64 distinct instantiations\""), "function cap fields: {}", txt);
    let ok = r#"fn id<T>(x: T) -> T {
  return x
}

test "reuse" {
  expect id(1) == 1
  expect id("s") == "s"
  expect id(1) == 1
}
"#;
    test_ok(&work, "reuse.kriv", ok);
    let cycle = "type A = B\n\ntype B = C\n\ntype C = A\n";
    let txt = check_err(&work, "cycle.kriv", cycle);
    assert_eq!(code_count(&txt, "KRV-E357"), 1, "one cycle E357: {}", txt);
    assert!(txt.contains("A -> ") && txt.contains("B -> ") && txt.contains("C -> "), "cycle chain: {}", txt);
    let unknown = "type Box<T> = { value: T }\n\nfn main() {\n  let b: Box<Nope> = 1\n}\n";
    let txt = check_err(&work, "unknown.kriv", unknown);
    assert!(txt.contains("KRV-E110"), "unknown type argument must be E110: {}", txt);
}

#[test]
fn generated_tables_and_v1_verifier_check() {
    let root = repo_root();
    let verify = Command::new("node")
        .args(["spec/v1/verify.mjs"])
        .current_dir(&root)
        .output()
        .expect("run v1 verify");
    let vtxt = String::from_utf8_lossy(&verify.stdout);
    assert!(
        verify.status.success(),
        "v1 verify failed: {}{}",
        vtxt,
        String::from_utf8_lossy(&verify.stderr)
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
        String::from_utf8_lossy(&v0.stdout),
        String::from_utf8_lossy(&v0.stderr)
    );
}
