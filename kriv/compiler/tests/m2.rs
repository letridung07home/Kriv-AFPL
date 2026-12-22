//! M2 integration tests: repair fixtures, sample program, generated spec tables.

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

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("mkdir");
    for entry in fs::read_dir(src).expect("read dir") {
        let entry = entry.expect("dir entry");
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir(&from, &to);
        } else {
            fs::copy(&from, &to).expect("copy file");
        }
    }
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

/// Remove whitespace outside of strings so pretty and compact JSON compare equal.
fn strip_json_ws(text: &str) -> String {
    let mut out = String::new();
    let mut in_str = false;
    let mut esc = false;
    for ch in text.chars() {
        if in_str {
            out.push(ch);
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
            out.push(ch);
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

fn base_name(p: &Path) -> String {
    p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string()
}

#[test]
fn repairs_check_json_exact_and_fix_to_clean() {
    let repairs = root().join("spec/repairs");
    let mut dirs: Vec<PathBuf> = fs::read_dir(&repairs)
        .expect("read repairs")
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    assert_eq!(dirs.len(), 19, "expected 19 repair fixtures");

    for dir in dirs {
        let name = base_name(&dir);
        let work = work_dir(&format!("repair-{}", name));
        copy_dir(&dir.join("broken"), &work);

        let out = run(&["check", "--json", "app.kriv"], &work);
        assert_eq!(out.status.code(), Some(1), "{}: check exit code, stderr: {}", name, stderr(&out));
        let expected_raw = fs::read_to_string(dir.join("error.json")).expect("error.json");
        let expected = format!("[{}]", strip_json_ws(&expected_raw));
        assert_eq!(
            strip_json_ws(stdout(&out).trim()),
            expected,
            "{}: error data differs from error.json",
            name
        );

        let fixed = run(&["fix", "app.kriv"], &work);
        assert!(fixed.status.success(), "{}: kriv fix failed: {}{}", name, stdout(&fixed), stderr(&fixed));

        let after = run(&["check", "--json", "app.kriv"], &work);
        assert!(after.status.success(), "{}: check after fix failed: {}", name, stdout(&after));
        assert_eq!(stdout(&after).trim(), "[]", "{}: errors remain after fix", name);

        let fixed_dir = dir.join("fixed");
        for entry in fs::read_dir(&fixed_dir).expect("read fixed") {
            let entry = entry.expect("fixed entry");
            let rel = entry.file_name();
            let got = fs::read(work.join(&rel)).expect("read repaired file");
            let want = fs::read(fixed_dir.join(&rel)).expect("read fixed file");
            assert_eq!(got, want, "{}: repaired {} differs from fixed/", name, rel.to_string_lossy());
        }
    }
}

#[test]
fn sample_tests_pass_builds_native_binary_and_runs() {
    let root = root();
    let sample = root.join("examples/sample/app.kriv");
    let sample_s = sample.to_str().unwrap();

    let chk = run(&["check", sample_s], &root);
    assert!(chk.status.success(), "check failed: {}", stderr(&chk));

    let fmt = run(
        &[
            "fmt",
            "--check",
            "examples/sample/app.kriv",
            "examples/sample/util.kriv",
            "examples/sample-broken/app.kriv",
            "examples/sample-broken/util.kriv",
        ],
        &root,
    );
    assert!(fmt.status.success(), "examples are not formatted: {}{}", stdout(&fmt), stderr(&fmt));

    let t = run(&["test", sample_s], &root);
    assert!(t.status.success(), "sample tests failed: {}{}", stdout(&t), stderr(&t));
    assert!(
        stdout(&t).contains("4 test(s): 4 passed, 0 failed"),
        "unexpected test summary: {}",
        stdout(&t)
    );

    let tj = run(&["test", "--json", sample_s], &root);
    assert!(tj.status.success(), "sample json tests failed: {}", stdout(&tj));
    assert!(stdout(&tj).contains("\"ok\":true"), "json report not ok: {}", stdout(&tj));

    let work = work_dir("sample-build");
    let bin = work.join("sample-app");
    let b = run(&["build", sample_s, "-o", bin.to_str().unwrap()], &root);
    assert!(b.status.success(), "build failed: {}", stderr(&b));
    assert!(bin.exists(), "build did not create output binary");
    let ran = Command::new(&bin).output().expect("run native binary");
    assert!(ran.status.success(), "native binary failed: {}", stderr(&ran));

    let r = run(&["run", sample_s], &root);
    assert!(r.status.success(), "kriv run failed: {}", stderr(&r));
}

#[test]
fn broken_sample_is_repaired_by_one_patch() {
    let root = root();
    let work = work_dir("broken-sample");
    copy_dir(&root.join("examples/sample-broken"), &work);

    let before = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(before.status.code(), Some(1), "broken sample must fail check");
    let before_txt = stdout(&before);
    assert!(before_txt.contains("KRV-E318"), "expected E318, got {}", before_txt);

    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    assert!(stdout(&fx).contains("fixed KRV-E318"), "unexpected fix output: {}", stdout(&fx));

    let after = run(&["check", "--json", "app.kriv"], &work);
    assert!(after.status.success(), "check after fix failed: {}", stdout(&after));
    assert_eq!(stdout(&after).trim(), "[]");

    let repaired = fs::read(work.join("app.kriv")).expect("repaired app");
    let original = fs::read(root.join("examples/sample/app.kriv")).expect("sample app");
    assert_eq!(repaired, original, "repaired sample differs from kriv/examples/sample/app.kriv");

    let t = run(&["test", "app.kriv"], &work);
    assert!(t.status.success(), "repaired sample tests failed: {}{}", stdout(&t), stderr(&t));
    assert!(stdout(&t).contains("4 test(s): 4 passed, 0 failed"));
}

#[test]
fn spec_command_prints_reference_and_generated_tables() {
    let root = root();
    let out = run(&["spec"], &root);
    assert!(out.status.success(), "spec failed: {}", stderr(&out));
    let text = stdout(&out);

    let reference = fs::read_to_string(root.join("spec/reference.md")).expect("reference");
    assert!(
        text.starts_with(reference.trim_end()),
        "kriv spec must start with kriv/spec/reference.md"
    );

    let stdlib = fs::read_to_string(root.join("spec/stdlib.md")).expect("stdlib");
    let mut sig_count = 0;
    for line in stdlib.lines() {
        if line.starts_with("- `") {
            sig_count += 1;
            assert!(text.contains(line), "kriv spec is missing stdlib line: {}", line);
        }
    }
    assert_eq!(sig_count, 53, "expected 53 stdlib signatures");

    let errors = fs::read_to_string(root.join("spec/errors.md")).expect("errors");
    let mut code_count = 0;
    for line in errors.lines() {
        if !line.starts_with("| KRV-") {
            continue;
        }
        let cells: Vec<String> = {
            let replaced = line.replace("\\|", "\u{0}");
            let parts: Vec<String> = replaced.split('|').map(|c| c.trim().replace('\u{0}', "|")).collect();
            parts[1..parts.len() - 1].to_vec()
        };
        if cells.len() != 5 {
            continue;
        }
        let code = cells[0].as_str();
        let mut template = cells[1].as_str();
        if template.starts_with('`') && template.ends_with('`') && template.len() >= 2 {
            template = &template[1..template.len() - 1];
        }
        let state = cells[3].as_str();
        code_count += 1;
        let expected = format!("- `{}` {} — `{}`", code, state, template);
        assert!(text.contains(&expected), "kriv spec is missing error line: {}", expected);
    }
    assert_eq!(code_count, 87, "expected 87 error codes");
}

#[test]
fn world_calls_check_and_build_in_m3() {
    // M2 stopped world calls at codegen. Since M3 the real runtime builds and runs them.
    let work = work_dir("world");
    fs::write(
        work.join("world.kriv"),
        "fn main() needs { console } {\n  console.print(\"hi\")\n}\n",
    )
    .expect("write world.kriv");

    let chk = run(&["check", "world.kriv"], &work);
    assert!(chk.status.success(), "check of world program failed: {}", stderr(&chk));

    let b = run(&["build", "world.kriv"], &work);
    assert!(b.status.success(), "build of world program failed: {}", stderr(&b));
    let bin = work.join("world");
    let ran = Command::new(&bin).current_dir(&work).output().expect("run world binary");
    assert!(ran.status.success(), "world binary failed: {}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout).trim(), "hi");

    let r = run(&["run", "world.kriv"], &work);
    assert!(r.status.success(), "kriv run of world program failed: {}", stderr(&r));
    assert_eq!(stdout(&r).trim(), "hi");
}

#[test]
fn check_json_reports_all_independent_errors() {
    let work = work_dir("multi-error");
    fs::write(
        work.join("bad.kriv"),
        "fn main() {\n  let x: Int = \"no\"\n  let y = unknown_name\n}\n",
    )
    .expect("write bad.kriv");
    let out = run(&["check", "--json", "bad.kriv"], &work);
    assert_eq!(out.status.code(), Some(1));
    let txt = stdout(&out);
    assert!(txt.contains("KRV-E301"), "missing E301: {}", txt);
    assert!(txt.contains("KRV-E101"), "missing E101: {}", txt);
    let fixed = run(&["fix", "--json", "bad.kriv"], &work);
    assert_eq!(fixed.status.code(), Some(1), "fix --json must fail while errors remain");
    let ftxt = stdout(&fixed);
    assert!(ftxt.starts_with('['), "fix --json with no patch prints the remaining errors: {}", ftxt);
    assert!(ftxt.contains("KRV-E301") && ftxt.contains("KRV-E101"));
}

#[test]
fn fix_rounds_clear_multiple_unused_and_unsorted_caps() {
    let work = work_dir("fix-needs");
    fs::write(work.join("app.kriv"), "fn main() needs { console, time } {\n}\n").unwrap();
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "fix failed: {}{}", stdout(&fx), stderr(&fx));
    assert_eq!(fs::read_to_string(work.join("app.kriv")).unwrap(), "fn main() {\n}\n");

    fs::write(work.join("app.kriv"), "fn main() needs { time, console } {\n}\n").unwrap();
    let fx2 = run(&["fix", "app.kriv"], &work);
    assert!(fx2.status.success(), "fix failed: {}{}", stdout(&fx2), stderr(&fx2));
    assert_eq!(fs::read_to_string(work.join("app.kriv")).unwrap(), "fn main() {\n}\n");

    fs::write(
        work.join("app.kriv"),
        "fn main() needs { console, console } {\n  console.print(\"x\")\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert!(stdout(&chk).contains("KRV-E202"), "expected E202: {}", stdout(&chk));
    let fx3 = run(&["fix", "app.kriv"], &work);
    assert!(fx3.status.success(), "duplicate cap fix failed: {}{}", stdout(&fx3), stderr(&fx3));
    assert_eq!(
        fs::read_to_string(work.join("app.kriv")).unwrap(),
        "fn main() needs { console } {\n  console.print(\"x\")\n}\n"
    );
    let after = run(&["check", "--json", "app.kriv"], &work);
    assert!(after.status.success(), "errors remain after duplicate cap fix: {}", stdout(&after));
}

#[test]
fn duplicate_import_message_and_fix() {
    let work = work_dir("dup-import");
    fs::write(work.join("m.kriv"), "fn double(x: Int) -> Int {\n  return x * 2\n}\n").unwrap();
    fs::write(
        work.join("app.kriv"),
        "import { double } from \"./m.kriv\"\nimport { double } from \"./m.kriv\"\nfn main() {\n  let _ = double(2)\n}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert!(
        txt.contains("\"./m.kriv is imported more than once\""),
        "E109 message does not fill the path: {}",
        txt
    );
    assert!(!txt.contains("{path}"), "E109 left a placeholder: {}", txt);
    let fx = run(&["fix", "app.kriv"], &work);
    assert!(fx.status.success(), "E109 fix failed: {}{}", stdout(&fx), stderr(&fx));
    let after = run(&["check", "--json", "app.kriv"], &work);
    assert!(after.status.success(), "check after import fix: {}", stdout(&after));
    let text = fs::read_to_string(work.join("app.kriv")).unwrap();
    assert_eq!(text.matches("./m.kriv").count(), 1, "import not merged: {}", text);
}

#[test]
fn fmt_preserves_trailing_comments_and_is_idempotent() {
    let work = work_dir("fmt-comments");
    let src = "fn main() {\n  let x = 1 # after\n  if x == 1 { # branch\n    let y = x + 1 # inside\n  } else { # other\n    let z = 0 # zed\n  }\n}\n";
    fs::write(work.join("c.kriv"), src).unwrap();
    let out1 = run(&["fmt", "c.kriv"], &work);
    assert!(out1.status.success(), "fmt failed: {}", stderr(&out1));
    let text1 = stdout(&out1);
    assert!(text1.contains("let x = 1  # after"), "lost trailing comment: {}", text1);
    assert!(text1.contains("let y = x + 1  # inside"), "lost nested trailing comment: {}", text1);
    assert!(text1.contains("} else {"), "else layout broken: {}", text1);
    assert!(text1.contains("let z = 0  # zed"), "lost else trailing comment: {}", text1);
    fs::write(work.join("c.kriv"), &text1).unwrap();
    let check = run(&["fmt", "--check", "c.kriv"], &work);
    assert!(check.status.success(), "formatted text is not stable: {}{}", stdout(&check), stderr(&check));
    let out2 = run(&["fmt", "c.kriv"], &work);
    assert_eq!(stdout(&out2), text1, "fmt is not idempotent");
}

#[test]
fn nullable_add_reports_only_e324() {
    let work = work_dir("nullable-add");
    fs::write(
        work.join("n.kriv"),
        "fn f(x: Int | Null) -> Int {\n  return x + 1\n}\nfn main() {}\n",
    )
    .unwrap();
    let chk = run(&["check", "--json", "n.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1));
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E324"), "missing E324: {}", txt);
    assert!(!txt.contains("KRV-E302"), "false cascade error: {}", txt);
    assert!(!txt.contains("KRV-E301"), "false cascade error: {}", txt);
}

#[test]
fn unicode_case_mapping_and_compact_json_diff_path() {
    let work = work_dir("unicode-json");
    fs::write(
        work.join("u.kriv"),
        "test \"case\" {\n  expect \"\u{00DF}\".to_upper() == \"\u{1E9E}\"\n  expect \"\u{0130}\".to_lower() == \"i\"\n}\nfn main() {}\n",
    )
    .unwrap();
    let ok = run(&["test", "u.kriv"], &work);
    assert!(ok.status.success(), "unicode case test failed: {}{}", stdout(&ok), stderr(&ok));

    fs::write(
        work.join("j.kriv"),
        "fn main() {}\ntest \"json path\" {\n  expect Json.Obj({ \"user\": Json.Obj({ \"name\": Json.Str(\"ann\") }) }) == Json.Obj({ \"user\": Json.Obj({ \"name\": Json.Str(\"bob\") }) })\n}\n",
    )
    .unwrap();
    let fail = run(&["test", "j.kriv"], &work);
    assert_eq!(fail.status.code(), Some(1));
    let out = stdout(&fail);
    assert!(
        out.contains("first difference: {\"user\"}{\"name\"}index 0"),
        "unexpected first difference path: {}",
        out
    );
    assert!(!out.contains("[0]{\"user\"}"), "Json payload index leaked into path: {}", out);
}

#[test]
fn import_cycle_chain_e310_text_and_build_cleans_temp() {
    let work = work_dir("cycle-build");
    fs::write(
        work.join("a.kriv"),
        "import { bfn } from \"./b.kriv\"\nfn afn() -> Int {\n  return bfn()\n}\nfn main() {}\n",
    )
    .unwrap();
    fs::write(
        work.join("b.kriv"),
        "import { afn } from \"./a.kriv\"\nfn bfn() -> Int {\n  return afn()\n}\n",
    )
    .unwrap();
    let cyc = run(&["check", "--json", "a.kriv"], &work);
    assert!(stdout(&cyc).contains("import cycle: a.kriv -> b.kriv -> a.kriv"), "bad cycle chain: {}", stdout(&cyc));

    fs::write(
        work.join("e.kriv"),
        "type Point = { x: Int, y: Int }\nfn main() {\n  let p = Point { x: 1 }\n}\n",
    )
    .unwrap();
    let e310 = run(&["check", "--json", "e.kriv"], &work);
    let etxt = stdout(&e310);
    assert!(etxt.contains("KRV-E310"), "missing E310: {}", etxt);
    assert!(etxt.contains("\"needed\":\"Point { x: 1, y: value }\""), "bad E310 needed: {}", etxt);

    fs::write(work.join("m.kriv"), "fn main() {\n}\n").unwrap();
    let tmp = work.join("tmpbuild");
    fs::create_dir_all(&tmp).unwrap();
    let out_bin = work.join("m-bin");
    let b = Command::new(kriv())
        .args(["build", "m.kriv", "-o", out_bin.to_str().unwrap()])
        .current_dir(&work)
        .env("TMPDIR", &tmp)
        .output()
        .unwrap();
    assert!(b.status.success(), "build failed: {}", stderr(&b));
    let leftovers: Vec<_> = fs::read_dir(&tmp).unwrap().map(|e| e.unwrap().path()).collect();
    assert!(leftovers.is_empty(), "build left temp files: {:?}", leftovers);
}

#[test]
fn else_if_conditions_keep_temporaries_in_scope() {
    let work = work_dir("else-if-temps");
    fs::write(
        work.join("e.kriv"),
        "fn classify(role: String, level: Int) -> Int {\n  if role == \"admin\" {\n    return 10\n  } else if role.starts_with(\"ed\") and level > 2 {\n    return 20\n  } else if role == \"viewer\" or role.ends_with(\"guest\") {\n    return 30\n  } else {\n    return 0\n  }\n}\n\nfn label(line: String) -> String {\n  let out = \"\"\n  if line.starts_with(\"a\") {\n    out = \"a\"\n  } else if line.starts_with(\"b\") {\n    out = \"b\"\n  } else if line.starts_with(\"c\") {\n    out = \"c\"\n  }\n  return out\n}\n\ntest \"else if temp conditions\" {\n  expect classify(\"admin\", 1) == 10\n  expect classify(\"editor\", 3) == 20\n  expect classify(\"viewer\", 1) == 30\n  expect classify(\"myguest\", 1) == 30\n  expect classify(\"other\", 1) == 0\n  expect label(\"a1\") == \"a\"\n  expect label(\"b1\") == \"b\"\n  expect label(\"c1\") == \"c\"\n  expect label(\"zz\") == \"\"\n}\n",
    )
    .unwrap();
    let out = run(&["test", "--json", "e.kriv"], &work);
    assert!(
        out.status.success(),
        "else-if condition tests failed: {}{}",
        stdout(&out),
        stderr(&out)
    );
    assert!(stdout(&out).contains("\"ok\":true"), "json report not ok: {}", stdout(&out));
}

/// Every exported runtime function must be declared in the C header, and no
/// header declaration may outlive its Rust export.
#[test]
fn runtime_header_matches_rust_exports() {
    let mut runtime_files: Vec<PathBuf> = Vec::new();
    let mut dirs = vec![root().join("runtime/src")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).expect("read runtime src") {
            let path = entry.expect("runtime entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().map(|e| e == "rs").unwrap_or(false) {
                runtime_files.push(path);
            }
        }
    }
    runtime_files.sort();
    let sources: Vec<String> = runtime_files
        .iter()
        .map(|p| fs::read_to_string(p).expect("read runtime source"))
        .collect();
    let h = fs::read_to_string(root().join("runtime/src/kriv_runtime.h")).expect("read header");
    let rust_exports: BTreeSet<String> = sources
        .iter()
        .flat_map(|rs| rs.lines())
        .filter_map(|line| line.split("extern \"C\" fn ").nth(1))
        .filter_map(|rest| rest.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next())
        .filter(|name| name.starts_with("kriv_"))
        .map(str::to_string)
        .collect();
    let header_decls: BTreeSet<String> = h
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("/*") && !l.starts_with('*') && !l.starts_with("//"))
        .filter_map(|l| {
            let pos = l.find("kriv_")?;
            let rest = &l[pos..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            rest[end..].trim_start().starts_with('(').then(|| rest[..end].to_string())
        })
        .collect();
    assert_eq!(rust_exports, header_decls, "runtime C header and exported functions differ");
    assert!(!rust_exports.is_empty());
}
