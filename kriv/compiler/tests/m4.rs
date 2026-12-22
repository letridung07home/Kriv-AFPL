//! M4 integration tests: fix coverage, new safe fixes, multi-file patches, no-fix list.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn kriv() -> &'static str {
    env!("CARGO_BIN_EXE_kriv")
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(kriv()).args(args).current_dir(cwd).output().expect("run kriv")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn catalog_fix_codes() -> BTreeSet<String> {
    let errors = fs::read_to_string(root().join("spec/errors.md")).expect("read errors.md");
    let mut out = BTreeSet::new();
    for line in errors.lines() {
        if !line.starts_with("| KRV-E") {
            continue;
        }
        let replaced = line.replace("\\|", "\u{0}");
        let cells: Vec<String> = replaced
            .split('|')
            .map(|c| c.trim().replace('\u{0}', "|"))
            .collect();
        if cells.len() < 6 {
            continue;
        }
        if cells[4] == "fix" {
            out.insert(cells[1].to_string());
        }
    }
    out
}

#[test]
fn every_fix_class_has_a_repair_fixture() {
    let fix_codes = catalog_fix_codes();
    assert_eq!(fix_codes.len(), 17, "expected 17 fix classes, got {:?}", fix_codes);
    let repairs = root().join("spec/repairs");
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut count = 0;
    for entry in fs::read_dir(&repairs).expect("read repairs") {
        let path = entry.unwrap().path();
        if !path.is_dir() {
            continue;
        }
        count += 1;
        let text = fs::read_to_string(path.join("error.json")).expect("read error.json");
        let code = text
            .lines()
            .find_map(|l| l.trim().strip_prefix("\"code\": \""))
            .and_then(|rest| rest.split('"').next())
            .expect("error.json has a code")
            .to_string();
        covered.insert(code);
    }
    assert_eq!(count, 19, "expected 19 repair fixtures");
    assert_eq!(covered, fix_codes, "fixture codes and catalog fix classes differ");
}

#[test]
fn ts_style_draft_is_repaired_by_one_fix_run() {
    let work = work_dir("m4-draft");
    fs::write(
        work.join("util.kriv"),
        "fn pad(value: String) -> String {\n  return \"[\" + value + \"]\"\n}\n",
    )
    .unwrap();
    fs::write(
        work.join("app.kriv"),
        r#"import { pad } from "./util"

fn label(tag: string, count: number) -> String {
  console.log(tag.toUpperCase())
  let parts = tag.toUpperCase().split(" ")
  let first = parts.len()
  return pad(tag) + ":" + count + ":" + first
}

fn main() {
  label("a b", 3)
}
"#,
    )
    .unwrap();

    let before = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(before.status.code(), Some(1), "draft must fail check");
    let before_txt = stdout(&before);
    for code in ["KRV-E342", "KRV-E341", "KRV-E337", "KRV-E101"] {
        assert!(before_txt.contains(code), "expected {} in first check: {}", code, before_txt);
    }

    let fixed = run(&["fix", "app.kriv"], &work);
    assert!(fixed.status.success(), "kriv fix did not clear the draft: {}{}", stdout(&fixed), stderr(&fixed));
    let fixed_txt = stdout(&fixed);
    assert!(fixed_txt.contains("no errors remain"), "unexpected fix output: {}", fixed_txt);
    for code in ["KRV-E342", "KRV-E341", "KRV-E337", "KRV-E318", "KRV-E204", "KRV-E338"] {
        assert!(fixed_txt.contains(&format!("fixed {} ", code)), "expected {} to be applied: {}", code, fixed_txt);
    }

    let after = run(&["check", "--json", "app.kriv"], &work);
    assert!(after.status.success(), "check after fix failed: {}", stdout(&after));
    assert_eq!(stdout(&after).trim(), "[]");
    let text = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(text.contains("import { pad } from \"./util.kriv\""), "import path not fixed: {}", text);
    assert!(text.contains("fn label(tag: String, count: Int) -> String needs { console } {"), "signature/needs not fixed: {}", text);
    assert!(text.contains("console.print(tag.to_upper())"), "console.log and toUpperCase not fixed: {}", text);
    assert!(text.contains("let first = parts.len\n"), "len() not fixed: {}", text);
    assert!(
        text.contains("return pad(tag) + \":\" + str.from_int(count) + \":\" + str.from_int(first)"),
        "string + int not fixed: {}",
        text
    );
    assert!(text.contains("fn main() needs { console } {"), "main needs not fixed: {}", text);
}

#[test]
fn typescript_members_fix_and_unmapped_members_stay_no_fix() {
    let work = work_dir("m4-members");
    fs::write(
        work.join("app.kriv"),
        r#"fn main() needs { console } {
  let text = "Hello World"
  console.log(text.toLowerCase())
  console.log(text.startsWith("He") and text.endsWith("ld") and text.includes("o") and text.indexOf("W") == 6)
  let m: Map<Int> = { "a": 1 }
  console.log(str.from_int(m.size))
  let b = m.delete("a")
  console.log(str.from_int(m.size()))
  let xs = [1, 2]
  let _ = xs.includes(1)
  let _ = "x".trimStart()
  let _ = text.startsWith(1)
  let _ = m.delete("a", 1)
  let _ = b
}
"#,
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E337"), "missing E337: {}", txt);
    assert!(txt.contains("KRV-E307"), "List.includes must stay E307: {}", txt);
    assert!(txt.contains("\"line\":10"), "expected E307 on the List.includes line: {}", txt);
    assert!(txt.contains("\"line\":11"), "expected E307 on the trimStart line: {}", txt);
    assert!(
        txt.contains("argument 1 of String.starts_with needs String, found Int"),
        "mapped member call must check arguments like the Kriv method: {}",
        txt
    );
    assert!(
        txt.contains("Map.remove takes 1 argument(s), found 2"),
        "mapped member call must check argument count: {}",
        txt
    );

    let fx = run(&["fix", "app.kriv"], &work);
    assert_eq!(fx.status.code(), Some(1), "one no-fix error must remain: {}{}", stdout(&fx), stderr(&fx));
    let after = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(after.contains("console.print(text.to_lower())"), "{}", after);
    assert!(after.contains("text.starts_with(\"He\") and text.ends_with(\"ld\") and text.contains(\"o\") and text.index_of(\"W\") == 6"), "{}", after);
    assert_eq!(after.matches("console.print(str.from_int(m.len))").count(), 2, "both .size forms must become .len: {}", after);
    assert!(after.contains("let b = m.remove(\"a\")"), "{}", after);
    assert!(!after.contains("m.size"), "no .size may remain: {}", after);
    assert!(after.contains("let _ = xs.includes(1)"), "unmapped List.includes was changed: {}", after);
    assert!(after.contains("let _ = \"x\".trimStart()"), "unmapped trimStart was changed: {}", after);
    assert!(after.contains("let _ = text.starts_with(str.from_int(1))"), "mapped call argument was not fixed: {}", after);
    assert!(after.contains("let _ = m.remove(\"a\", 1)"), "mapped member was not renamed: {}", after);

    let rest = run(&["check", "--json", "app.kriv"], &work);
    let rtxt = stdout(&rest);
    assert!(rtxt.contains("KRV-E307"), "remaining E307 expected: {}", rtxt);
    assert!(rtxt.contains("KRV-E322"), "remaining E322 expected: {}", rtxt);
    assert!(!rtxt.contains("KRV-E337"), "no E337 may remain: {}", rtxt);
}

#[test]
fn dot_len_with_parentheses_fixes_and_with_arguments_stays_e307() {
    let work = work_dir("m4-dot-len");
    fs::write(
        work.join("app.kriv"),
        "fn sizeOf(text: String, xs: [Int]) -> Int {\n  let a: Int = text.len()\n  let b: Int = xs.len()\n  return a + b\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E338"), "missing E338: {}", txt);
    assert!(txt.contains("\"message\":\".len is a property; remove the ()\""), "bad E338 message: {}", txt);
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    let after = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(after.contains("let a: Int = text.len\n"), "{}", after);
    assert!(after.contains("let b: Int = xs.len\n"), "{}", after);

    fs::write(
        work.join("bad.kriv"),
        "fn f(xs: [Int]) -> Int {\n  return xs.len(1)\n}\n",
    )
    .unwrap();
    let bad = run(&["check", "--json", "bad.kriv"], &work);
    let btxt = stdout(&bad);
    assert!(btxt.contains("KRV-E307"), ".len with arguments must be E307: {}", btxt);
    assert!(!btxt.contains("KRV-E338"), "E338 must not fire with arguments: {}", btxt);
}

#[test]
fn int_argument_for_string_parameter_is_wrapped() {
    let work = work_dir("m4-string-arg");
    fs::write(
        work.join("app.kriv"),
        r#"fn show(text: String) -> String {
  return text
}

fn main() needs { console } {
  let count = 4
  console.print(show(count + 1))
  console.print(7)
  fail 9
}
"#,
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E339"), "missing E339: {}", txt);
    assert!(txt.contains("\"message\":\"argument 1 of show needs String, found Int; wrap it with str.from_int\""), "bad E339 message: {}", txt);
    assert!(txt.contains("\"message\":\"argument 1 of console.print needs String, found Int; wrap it with str.from_int\""), "bad E339 message: {}", txt);
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    let after = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(after.contains("console.print(show(str.from_int(count + 1)))"), "{}", after);
    assert!(after.contains("console.print(str.from_int(7))"), "{}", after);
    assert!(after.contains("fail str.from_int(9)"), "{}", after);

    fs::write(
        work.join("bool.kriv"),
        "fn take(b: Bool) -> Bool {\n  return b\n}\nfn main() {\n  let _ = take(1)\n}\n",
    )
    .unwrap();
    let bool_chk = run(&["check", "--json", "bool.kriv"], &work);
    let btxt = stdout(&bool_chk);
    assert!(btxt.contains("KRV-E323"), "Bool mismatch must stay E323: {}", btxt);
    assert!(!btxt.contains("KRV-E339"), "E339 must only apply to String parameters: {}", btxt);
}

#[test]
fn missing_nullable_field_is_filled_and_non_nullable_stays_no_fix() {
    let work = work_dir("m4-nullable-field");
    fs::write(
        work.join("app.kriv"),
        r#"type Result = Ok { value: Int, note: String | Null } | Err(String)

fn main() {
  let r = Result.Ok { value: 1 }
  let _ = r
}
"#,
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E340"), "missing E340: {}", txt);
    assert!(
        txt.contains("\"message\":\"missing field note of Result.Ok; add note: null\""),
        "bad E340 message: {}",
        txt
    );
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    let after = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(after.contains("let r = Result.Ok { value: 1, note: null }"), "{}", after);

    // Trailing comma in the literal must not create a double comma.
    fs::write(
        work.join("comma.kriv"),
        "type Result = Ok { value: Int, note: String | Null } | Err(String)\nfn main() {\n  let r = Result.Ok { value: 1, }\n  let _ = r\n}\n",
    )
    .unwrap();
    let fx = run(&["fix", "comma.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    let ctext = fs::read_to_string(work.join("comma.kriv")).unwrap();
    assert!(ctext.contains("Result.Ok { value: 1, note: null }"), "bad comma handling: {}", ctext);

    fs::write(
        work.join("plain.kriv"),
        "type Point = { x: Int, y: Int }\nfn main() {\n  let p = Point { x: 1 }\n  let _ = p\n}\n",
    )
    .unwrap();
    let plain = run(&["check", "--json", "plain.kriv"], &work);
    let ptxt = stdout(&plain);
    assert!(ptxt.contains("KRV-E310"), "non-nullable missing field must stay E310: {}", ptxt);
    assert!(!ptxt.contains("KRV-E340"), "E340 must not fire for a non-nullable field: {}", ptxt);
    let nofix = run(&["fix", "plain.kriv"], &work);
    assert_eq!(nofix.status.code(), Some(1), "E310 has no fix");
    assert!(stdout(&nofix).contains("no safe fix available"), "{}", stdout(&nofix));

    // A literal with a missing value must not get a field inserted after `}`.
    let broken_text = "type Result = Ok { value: Int, note: String | Null } | Err(String)\nfn main() {\n  let r = Result.Ok { value: }\n  let _ = r\n}\n";
    fs::write(work.join("broken.kriv"), broken_text).unwrap();
    let broken = run(&["check", "--json", "broken.kriv"], &work);
    let btxt = stdout(&broken);
    assert!(btxt.contains("KRV-E310"), "broken literal must stay E310: {}", btxt);
    assert!(!btxt.contains("KRV-E340"), "broken literal must not get E340: {}", btxt);
    let bfx = run(&["fix", "broken.kriv"], &work);
    assert_eq!(bfx.status.code(), Some(1), "broken literal has no safe fix");
    assert_eq!(fs::read_to_string(work.join("broken.kriv")).unwrap(), broken_text);
}

#[test]
fn typescript_base_type_names_are_replaced() {
    let work = work_dir("m4-types");
    fs::write(
        work.join("app.kriv"),
        r#"type Box = { label: string, ok: boolean, n: number }

fn make(n: number) -> Box {
  return Box { label: "x", ok: true, n: n }
}

fn main() {
  let b = make(1)
  let _ = b
}
"#,
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E341"), "missing E341: {}", txt);
    assert!(txt.contains("\"message\":\"number is not a Kriv type; use Int\""), "{}", txt);
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    let after = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert!(after.contains("type Box = { label: String, ok: Bool, n: Int }"), "{}", after);
    assert!(after.contains("fn make(n: Int) -> Box {"), "{}", after);
    let ok = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(stdout(&ok).trim(), "[]");

    fs::write(
        work.join("other.kriv"),
        "fn f(x: object) -> Int {\n  return 1\n}\nfn main() {}\n",
    )
    .unwrap();
    let other = run(&["check", "--json", "other.kriv"], &work);
    let otxt = stdout(&other);
    assert!(otxt.contains("KRV-E110"), "unknown type must stay E110: {}", otxt);
    assert!(!otxt.contains("KRV-E341"), "E341 must only map number/string/boolean: {}", otxt);
}

#[test]
fn import_path_forms_are_fixed_and_bad_paths_stay_no_fix() {
    let work = work_dir("m4-import");
    fs::write(work.join("math.kriv"), "fn double(x: Int) -> Int {\n  return x * 2\n}\n").unwrap();
    for (i, path) in ["./math", "math.kriv", "math"].iter().enumerate() {
        let name = format!("app{}.kriv", i);
        fs::write(
            work.join(&name),
            format!("import {{ double }} from \"{}\"\n\nfn main() {{\n  let _ = double(2)\n}}\n", path),
        )
        .unwrap();
        let chk = run(&["check", "--json", &name], &work);
        let txt = stdout(&chk);
        assert!(txt.contains("KRV-E342"), "import {}: expected E342, got {}", path, txt);
        let expected_msg = format!("\"message\":\"cannot import {}; use ./math.kriv\"", path);
        assert!(txt.contains(&expected_msg), "import {}: bad E342 message: {}", path, txt);
        let fx = run(&["fix", &name], &work);
        assert!(fx.status.success(), "import {}: fix failed: {}{}", path, stdout(&fx), stderr(&fx));
        let after = fs::read_to_string(work.join(&name)).unwrap();
        assert!(after.contains("from \"./math.kriv\""), "import {}: not fixed: {}", path, after);
        let ok = run(&["check", "--json", &name], &work);
        assert_eq!(stdout(&ok).trim(), "[]", "import {}: errors remain", path);
    }

    // A parent-relative path keeps its ../ prefix and only gains .kriv.
    fs::create_dir_all(work.join("sub")).unwrap();
    fs::write(
        work.join("sub/app.kriv"),
        "import { double } from \"../math\"\n\nfn main() {\n  let _ = double(2)\n}\n",
    )
    .unwrap();
    let sub_chk = run(&["check", "--json", "sub/app.kriv"], &work);
    let sub_txt = stdout(&sub_chk);
    assert!(sub_txt.contains("KRV-E342"), "../ path: expected E342, got {}", sub_txt);
    assert!(
        sub_txt.contains("\"message\":\"cannot import ../math; use ../math.kriv\""),
        "../ path: bad E342 message: {}",
        sub_txt
    );
    let sub_fx = run(&["fix", "sub/app.kriv"], &work);
    assert!(sub_fx.status.success(), "../ path: fix failed: {}{}", stdout(&sub_fx), stderr(&sub_fx));
    let sub_after = fs::read_to_string(work.join("sub/app.kriv")).unwrap();
    assert!(sub_after.contains("from \"../math.kriv\""), "../ path: not fixed: {}", sub_after);
    let sub_ok = run(&["check", "--json", "sub/app.kriv"], &work);
    assert_eq!(stdout(&sub_ok).trim(), "[]", "../ path: errors remain");

    for (i, path) in ["./missing", "/abs/math.kriv"].iter().enumerate() {
        let name = format!("bad{}.kriv", i);
        fs::write(work.join(&name), format!("import {{ double }} from \"{}\"\nfn main() {{}}\n", path)).unwrap();
        let chk = run(&["check", "--json", &name], &work);
        let txt = stdout(&chk);
        assert!(txt.contains("KRV-E104"), "path {}: expected E104, got {}", path, txt);
        assert!(!txt.contains("KRV-E342"), "path {}: E342 must not fire: {}", path, txt);
        assert!(!txt.contains("\"fix\""), "path {}: E104 must have no fix: {}", path, txt);
    }
}

#[test]
fn cross_file_capability_chain_is_one_patch_with_two_edits() {
    let work = work_dir("m4-cross");
    fs::write(
        work.join("util.kriv"),
        "fn stamp() -> Int {\n  return time.now_ms()\n}\n",
    )
    .unwrap();
    fs::write(
        work.join("app.kriv"),
        "import { stamp } from \"./util.kriv\"\n\nfn main() {\n  stamp()\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E204"), "missing E204: {}", txt);
    assert!(txt.contains("\"file\":\"util.kriv\",\"line\":1,\"column\":19"), "E204 place: {}", txt);
    assert!(txt.contains("\"file\":\"app.kriv\",\"line\":3,\"column\":11"), "E204 edit in app.kriv: {}", txt);
    assert!(txt.contains("\"file\":\"util.kriv\",\"line\":1,\"column\":19"), "E204 edit in util.kriv: {}", txt);

    let fx = run(&["fix", "--json", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    let ftxt = stdout(&fx);
    assert!(
        ftxt.contains("\"applied\":[{\"code\":\"KRV-E204\",\"file\":\"app.kriv\",\"edits\":2}]"),
        "multi-file patch not reported as one patch: {}",
        ftxt
    );
    assert!(ftxt.contains("\"remaining\":[]"), "errors remain: {}", ftxt);
    assert_eq!(
        fs::read_to_string(work.join("util.kriv")).unwrap(),
        "fn stamp() -> Int needs { time } {\n  return time.now_ms()\n}\n"
    );
    assert_eq!(
        fs::read_to_string(work.join("app.kriv")).unwrap(),
        "import { stamp } from \"./util.kriv\"\n\nfn main() needs { time } {\n  stamp()\n}\n"
    );
}

#[test]
fn missing_nullable_field_keeps_comments_and_line_breaks() {
    let work = work_dir("m4-nullable-layout");
    fs::write(
        work.join("app.kriv"),
        "type P = { a: Int, b: String | Null }\nfn main() {\n  let p = P { a: 1, # note\n  }\n  let _ = p\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E340"), "comment literal: expected E340, got {}", txt);
    assert!(txt.contains("P { a: 1, b: null # note\\n  }"), "comment literal: bad needed: {}", txt);
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "comment literal: fix failed: {}{}", stdout(&fx), stderr(&fx));
    assert_eq!(
        fs::read_to_string(work.join("app.kriv")).unwrap(),
        "type P = { a: Int, b: String | Null }\nfn main() {\n  let p = P { a: 1, b: null # note\n  }\n  let _ = p\n}\n"
    );
    let ok = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(stdout(&ok).trim(), "[]");

    fs::write(
        work.join("multi.kriv"),
        "type R = Ok { a: Int, b: Int | Null } | Err(String)\nfn main() {\n  let r = R.Ok {\n    a: 1\n  }\n  let _ = r\n}\n",
    )
    .unwrap();
    let mfx = run(&["fix", "multi.kriv"], &work);
    assert!(mfx.status.success(), "multiline literal: fix failed: {}{}", stdout(&mfx), stderr(&mfx));
    assert_eq!(
        fs::read_to_string(work.join("multi.kriv")).unwrap(),
        "type R = Ok { a: Int, b: Int | Null } | Err(String)\nfn main() {\n  let r = R.Ok {\n    a: 1, b: null\n  }\n  let _ = r\n}\n"
    );
    let mok = run(&["check", "--json", "multi.kriv"], &work);
    assert_eq!(stdout(&mok).trim(), "[]");
}

#[test]
fn console_log_records_console_needs_and_checks_arguments() {
    let work = work_dir("m4-console-log");
    fs::write(
        work.join("app.kriv"),
        "fn main() needs { console } {\n  console.log(42)\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E337"), "missing E337: {}", txt);
    assert!(txt.contains("KRV-E339"), "console.log argument must be checked as console.print: {}", txt);
    assert!(
        txt.contains("argument 1 of console.print needs String, found Int; wrap it with str.from_int"),
        "bad E339 callee: {}",
        txt
    );
    assert!(!txt.contains("KRV-E205"), "console.log must count as console use: {}", txt);
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    assert_eq!(
        fs::read_to_string(work.join("app.kriv")).unwrap(),
        "fn main() needs { console } {\n  console.print(str.from_int(42))\n}\n"
    );
    let ok = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(stdout(&ok).trim(), "[]");

    fs::write(
        work.join("helper.kriv"),
        "fn helper() {\n  console.log(\"hi\")\n}\n\nfn main() needs { console } {\n  helper()\n}\n",
    )
    .unwrap();
    let hchk = run(&["check", "--json", "helper.kriv"], &work);
    let htxt = stdout(&hchk);
    assert!(htxt.contains("KRV-E337"), "helper: missing E337: {}", htxt);
    assert!(htxt.contains("KRV-E204"), "helper: missing E204 for console: {}", htxt);
    assert!(!htxt.contains("KRV-E205"), "helper: main's console is used through helper: {}", htxt);
    let hfx = run(&["fix", "helper.kriv"], &work);
    assert!(hfx.status.success(), "helper: fix failed: {}{}", stdout(&hfx), stderr(&hfx));
    assert_eq!(
        fs::read_to_string(work.join("helper.kriv")).unwrap(),
        "fn helper() needs { console } {\n  console.print(\"hi\")\n}\n\nfn main() needs { console } {\n  helper()\n}\n"
    );
    let hok = run(&["check", "--json", "helper.kriv"], &work);
    assert_eq!(stdout(&hok).trim(), "[]");
}

#[test]
fn spec_prints_the_no_fix_list_matching_the_generated_doc() {
    let root = root();
    let out = run(&["spec"], &root);
    assert!(out.status.success(), "spec failed: {}", stderr(&out));
    let text = stdout(&out);
    let marker = "# No-fix compile codes (generated from compiler tables)";
    let pos = text.find(marker).expect("kriv spec has no no-fix section");
    let section = &text[pos..];

    let doc = fs::read_to_string(root.join("spec/no-fix.md")).expect("read no-fix.md");
    let mut rows = 0;
    for line in doc.lines() {
        if !line.starts_with("| `KRV-E") {
            continue;
        }
        let replaced = line.replace("\\|", "\u{0}");
        let parts: Vec<String> = replaced.split('|').map(|c| c.trim().replace('\u{0}', "|")).collect();
        assert_eq!(parts.len(), 5, "no-fix.md row shape: {}", line);
        let code = parts[1].trim_matches('`');
        let rule = &parts[3];
        let expected = format!("- `{}` — {}", code, rule);
        assert!(section.contains(&expected), "kriv spec is missing no-fix line: {}", expected);
        rows += 1;
    }
    assert_eq!(rows, 56, "expected 56 no-fix compile codes in no-fix.md");
    assert!(doc.contains("17 of 73 compile classes have a safe one-patch fix"), "counts in no-fix.md");
    for code in catalog_fix_codes() {
        assert!(
            !section.contains(&format!("- `{}` —", code)),
            "fix code {} must not appear in the no-fix list",
            code
        );
    }
}

#[test]
fn while_loop_reports_no_fix_and_recovers() {
    let work = work_dir("m4-while");
    fs::write(
        work.join("app.kriv"),
        r#"fn first(n: Int) -> Int {
  let i = 0
  while i < n {
    while i < 2 {
      i = i + 1
    }
    i = i + 1
  }
  return i
}

fn second(n: Int) -> Int {
  let i = 0
  while (i < n) {
    i = i + 1
  }
  return i
}

fn wrapped(n: Int, m: Int) -> Int {
  let i = 0
  while i < n and
        i < m {
    i = i + 1
  }
  return i
}

fn wrapped_leading(n: Int, m: Int) -> Int {
  let i = 0
  while i < n
    and i < m {
    i = i + 1
  }
  return i
}

while first(3) < 10 {
  let _ = first(2)
}

fn main() {
  let _ = first(3)
  let _ = second(3)
  let _ = wrapped(3, 4)
  let _ = wrapped_leading(3, 4)
}
"#,
    )
    .unwrap();
    let out = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(out.status.code(), Some(1), "while must fail check: {}{}", stdout(&out), stderr(&out));
    let txt = stdout(&out);
    assert_eq!(txt.matches("\"code\":\"KRV-E344\"").count(), 5, "expected five E344 errors: {}", txt);
    assert_eq!(txt.matches("\"code\":\"KRV-").count(), 5, "expected no other compile errors: {}", txt);
    for expected in [
        r#"{"code":"KRV-E344","file":"app.kriv","line":3,"column":3,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}"#,
        r#"{"code":"KRV-E344","file":"app.kriv","line":14,"column":3,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}"#,
        r#"{"code":"KRV-E344","file":"app.kriv","line":22,"column":3,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}"#,
        r#"{"code":"KRV-E344","file":"app.kriv","line":31,"column":3,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}"#,
        r#"{"code":"KRV-E344","file":"app.kriv","line":38,"column":1,"state":"no-fix","message":"Kriv uses for loops, not while","found":"while","needed":"for"}"#,
    ] {
        assert!(txt.contains(expected), "E344 data differs: {}\noutput: {}", expected, txt);
    }
    for bad in ["KRV-E007", "KRV-E101", "KRV-E303"] {
        assert!(!txt.contains(bad), "while must not report {} or break later statements: {}", bad, txt);
    }
}

#[test]
fn zero_arg_calls_report_e322_at_the_call_site() {
    let work = work_dir("m4-e322-place");
    fs::write(
        work.join("app.kriv"),
        "fn take(x: Int) -> Int {\n  return x\n}\n\nfn main() needs { console } {\n  let _ = take()\n  console.print()\n  let xs = [1]\n  let _ = xs.push()\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert_eq!(txt.matches("\"code\":\"KRV-E322\"").count(), 3, "expected three E322 errors: {}", txt);
    for expected in [
        r#"{"code":"KRV-E322","file":"app.kriv","line":6,"column":11,"state":"no-fix","message":"take takes 1 argument(s), found 0","found":"0","needed":"1"}"#,
        r#"{"code":"KRV-E322","file":"app.kriv","line":7,"column":3,"state":"no-fix","message":"console.print takes 1 argument(s), found 0","found":"0","needed":"1"}"#,
        r#"{"code":"KRV-E322","file":"app.kriv","line":9,"column":11,"state":"no-fix","message":"List.push takes 1 argument(s), found 0","found":"0","needed":"1"}"#,
    ] {
        assert!(txt.contains(expected), "missing E322 at the call site: {}\noutput: {}", expected, txt);
    }
    assert!(!txt.contains("\"file\":\"\""), "E322 must not report an empty file: {}", txt);
}
