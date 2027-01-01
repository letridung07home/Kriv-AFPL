//! Command-line driver: check, fix, fmt, test, build, run, spec.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::ast::{Error, Program};
use crate::checker::{self, CheckOutput};
use crate::codegen::{self, GenMode};
use crate::fixer;
use crate::formatter;
use crate::loader::{self, LoadResult};

const RUNTIME_HEADER: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../runtime/src/kriv_runtime.h"));
const REFERENCE: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../spec/reference.md"));
const REFERENCE_V1: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../spec/v1/reference.md"));
const RUNTIME_A: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libkriv_runtime.a"));
const RUNTIME_A_FAKE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/libkriv_runtime_fake.a"));

static BUILD_COUNTER: AtomicU32 = AtomicU32::new(1);

pub fn run_cli(args: &[String]) -> u8 {
    crate::v1::set_enabled(false);
    run_cli_mode(args)
}

pub fn run_cli_v1(args: &[String]) -> u8 {
    crate::v1::set_enabled(true);
    run_cli_mode(args)
}

fn run_cli_mode(args: &[String]) -> u8 {
    if args.is_empty() {
        print_usage();
        return 2;
    }
    match args[0].as_str() {
        "check" => cmd_check(&args[1..]),
        "fix" => cmd_fix(&args[1..]),
        "fmt" => cmd_fmt(&args[1..]),
        "test" => cmd_test(&args[1..]),
        "build" => cmd_build(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "spec" => cmd_spec(&args[1..]),
        "version" | "--version" => {
            println!("{} {}", binary_name(), env!("CARGO_PKG_VERSION"));
            0
        }
        "help" | "--help" | "-h" => {
            print_usage();
            0
        }
        other => {
            eprintln!("unknown command: {}", other);
            print_usage();
            2
        }
    }
}

fn binary_name() -> &'static str {
    if crate::v1::enabled() {
        "kriv-v1"
    } else {
        "kriv"
    }
}

fn print_usage() {
    eprintln!(
        "usage: {} <command> [options]\n\
         \n\
         commands:\n\
         \x20 check [--json] <file>         type, name, effect and test checks\n\
         \x20 fix [--json] <file>           apply safe one-patch fixes and report what remains\n\
         \x20 fmt [--check|-w] <file>...    format files (default: print to stdout)\n\
         \x20 test [--json] <file>          build and run all tests, twice in reverse order\n\
         \x20 build <file> [-o <out>]       compile to a native binary\n\
         \x20 run <file>                    compile and run main\n\
         \x20 spec                          print the language reference and generated tables",
        binary_name()
    );
}

struct FrontEnd {
    load: LoadResult,
    check: CheckOutput,
    errors: Vec<Error>,
}

fn frontend(entry: &str) -> Result<FrontEnd, String> {
    let load = loader::load_entry(entry)?;
    let mut modules = load.modules;
    let check = checker::check_all(&load.sources, &mut modules);
    let mut errors = load.errors;
    errors.extend(check.errors.iter().cloned());
    Ok(FrontEnd {
        load: LoadResult { sources: load.sources, modules, errors: Vec::new() },
        check,
        errors,
    })
}

fn print_errors(errors: &[Error], json: bool) {
    if json {
        let mut out = String::from("[");
        for (i, e) in errors.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&e.to_json());
        }
        out.push(']');
        println!("{}", out);
    } else {
        for e in errors {
            eprint!("{}", e.text());
        }
    }
}

fn one_file_args(args: &[String], usage: &str) -> Result<(String, bool), u8> {
    let mut json = false;
    let mut files: Vec<String> = Vec::new();
    for a in args {
        if a == "--json" {
            json = true;
        } else if a.starts_with('-') {
            eprintln!("unknown option: {}", a);
            return Err(2);
        } else {
            files.push(a.clone());
        }
    }
    if files.len() != 1 {
        eprintln!("{}", usage);
        return Err(2);
    }
    Ok((files.remove(0), json))
}

fn cmd_check(args: &[String]) -> u8 {
    let (file, json) = match one_file_args(args, "usage: kriv check [--json] <file>") {
        Ok(v) => v,
        Err(code) => return code,
    };
    let fe = match frontend(&file) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {}", e);
            return 1;
        }
    };
    if fe.errors.is_empty() {
        if json {
            println!("[]");
        }
        return 0;
    }
    print_errors(&fe.errors, json);
    1
}

fn cmd_fix(args: &[String]) -> u8 {
    let (entry, json) = match one_file_args(args, "usage: kriv fix [--json] <file>") {
        Ok(v) => v,
        Err(code) => return code,
    };
    let first = match frontend(&entry) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {}", e);
            return 1;
        }
    };
    if first.errors.is_empty() {
        if json {
            println!("{{\"applied\":[],\"remaining\":[]}}");
        } else {
            println!("no errors");
        }
        return 0;
    }
    let mut applied_all: Vec<fixer::AppliedFix> = Vec::new();
    let mut remaining: Vec<Error> = Vec::new();
    let mut fe = first;
    for _round in 0..16 {
        if fe.errors.is_empty() {
            break;
        }
        let (applied, problems) = fixer::apply_fixes(&fe.load.sources, &fe.errors);
        for p in &problems {
            eprintln!("fix error: {}", p);
        }
        if applied.is_empty() {
            remaining = fe.errors.clone();
            break;
        }
        applied_all.extend(applied);
        fe = match frontend(&entry) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("error: {}", e);
                return 1;
            }
        };
    }
    if remaining.is_empty() {
        remaining = fe.errors.clone();
    }
    if json && applied_all.is_empty() {
        print_errors(&remaining, true);
        return 1;
    }
    if json {
        let mut out = String::from("{\"applied\":[");
        for (i, a) in applied_all.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!("{{\"code\":\"{}\",\"file\":\"{}\",\"edits\":{}}}", a.code, a.file, a.edits));
        }
        out.push_str("],\"remaining\":[");
        for (i, e) in remaining.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&e.to_json());
        }
        out.push_str("]}");
        println!("{}", out);
    } else {
        if applied_all.is_empty() {
            println!("no safe fix available");
        }
        for a in &applied_all {
            println!("fixed {} in {} ({} edit(s))", a.code, a.file, a.edits);
        }
        if remaining.is_empty() {
            println!("no errors remain");
        } else {
            print_errors(&remaining, false);
        }
    }
    if remaining.is_empty() {
        0
    } else {
        1
    }
}

fn cmd_fmt(args: &[String]) -> u8 {
    let mut check = false;
    let mut write = false;
    let mut files: Vec<String> = Vec::new();
    for a in args {
        match a.as_str() {
            "--check" => check = true,
            "-w" | "--write" => write = true,
            x if x.starts_with('-') => {
                eprintln!("unknown option: {}", x);
                return 2;
            }
            _ => files.push(a.clone()),
        }
    }
    if files.is_empty() {
        eprintln!("usage: kriv fmt [--check|-w] <file>...");
        return 2;
    }
    let mut status = 0u8;
    for f in &files {
        let path = PathBuf::from(f);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error: cannot read {}: {}", f, e);
                status = 1;
                continue;
            }
        };
        let (program, comments, sources, errors) = parse_program_text(f, text.clone());
        if !errors.is_empty() {
            print_errors(&errors, false);
            status = 1;
            continue;
        }
        let formatted = formatter::format_program(&program, &comments, &sources);
        if check {
            if formatted != text {
                println!("would reformat: {}", f);
                status = 1;
            }
        } else if write {
            if formatted != text {
                if let Err(e) = std::fs::write(&path, &formatted) {
                    eprintln!("error: cannot write {}: {}", f, e);
                    status = 1;
                }
            }
        } else {
            print!("{}", formatted);
        }
    }
    status
}

fn find_main(fe: &FrontEnd) -> bool {
    fe.check
        .infos
        .get(0)
        .and_then(|info| info.top.get("main"))
        .map(|item| matches!(item, checker::TopItem::Fn(_)))
        .unwrap_or(false)
}

fn temp_build_dir() -> Result<PathBuf, String> {
    let n = BUILD_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("kriv-build-{}-{}", std::process::id(), n));
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot create build folder: {}", e))?;
    Ok(dir)
}

fn compile_c(dir: &Path, c_source: &str, out_bin: &Path, fake: bool) -> Result<(), String> {
    std::fs::write(dir.join("program.c"), c_source).map_err(|e| format!("cannot write C output: {}", e))?;
    std::fs::write(dir.join("kriv_runtime.h"), RUNTIME_HEADER).map_err(|e| format!("cannot write runtime header: {}", e))?;
    let rt = dir.join("libkriv_runtime.a");
    let runtime_bytes: &[u8] = if fake { RUNTIME_A_FAKE } else { RUNTIME_A };
    std::fs::write(&rt, runtime_bytes).map_err(|e| format!("cannot write runtime library: {}", e))?;
    let cc = std::env::var("KRIV_CC").unwrap_or_else(|_| "cc".to_string());
    let mut cmd = Command::new(&cc);
    cmd.arg("-std=c11").arg("-O2").arg("-I").arg(dir).arg(dir.join("program.c")).arg(&rt).arg("-lm").arg("-lpthread");
    if cfg!(target_os = "linux") {
        cmd.arg("-ldl");
    }
    cmd.arg("-o").arg(out_bin);
    let output = cmd.output().map_err(|e| format!("cannot run C compiler `{}`: {}", cc, e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("C compiler failed:\n{}", stderr));
    }
    Ok(())
}

fn emit_and_compile(fe: &FrontEnd, mode: &GenMode, out_bin: &Path) -> Result<(), String> {
    let c = codegen::generate(
        &fe.load.sources,
        &fe.load.modules,
        &fe.check.fn_sigs,
        &fe.check.fn_instances,
        &fe.check.type_defs,
        &fe.check.lambda_captures,
        &fe.check.captured_bindings,
        mode,
    )?;
    let dir = temp_build_dir()?;
    let fake = matches!(mode, GenMode::Test(_));
    let res = compile_c(&dir, &c, out_bin, fake);
    let _ = std::fs::remove_dir_all(&dir);
    res
}

fn checked_main(entry: &str) -> Result<FrontEnd, u8> {
    let fe = match frontend(entry) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {}", e);
            return Err(1);
        }
    };
    if !fe.errors.is_empty() {
        print_errors(&fe.errors, false);
        return Err(1);
    }
    if !find_main(&fe) {
        eprintln!("error: no main function");
        return Err(1);
    }
    Ok(fe)
}

fn cmd_build(args: &[String]) -> u8 {
    let mut files: Vec<String> = Vec::new();
    let mut out: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "-o" || args[i] == "--out" {
            if i + 1 >= args.len() {
                eprintln!("missing value for -o");
                return 2;
            }
            out = Some(args[i + 1].clone());
            i += 2;
            continue;
        }
        if args[i].starts_with('-') {
            eprintln!("unknown option: {}", args[i]);
            return 2;
        }
        files.push(args[i].clone());
        i += 1;
    }
    if files.len() != 1 {
        eprintln!("usage: kriv build <file> [-o <out>]");
        return 2;
    }
    let fe = match checked_main(&files[0]) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let out_path = match out {
        Some(o) => PathBuf::from(o),
        None => {
            let p = Path::new(&files[0]);
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("a.out");
            PathBuf::from(stem)
        }
    };
    let abs_out = if out_path.is_absolute() {
        out_path.clone()
    } else {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(&out_path)
    };
    match emit_and_compile(&fe, &GenMode::Run, &abs_out) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {}", e);
            1
        }
    }
}

fn cmd_run(args: &[String]) -> u8 {
    let mut files: Vec<String> = Vec::new();
    for a in args {
        if a.starts_with('-') {
            eprintln!("unknown option: {}", a);
            return 2;
        }
        files.push(a.clone());
    }
    if files.len() != 1 {
        eprintln!("usage: kriv run <file>");
        return 2;
    }
    let fe = match checked_main(&files[0]) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let dir = match temp_build_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {}", e);
            return 1;
        }
    };
    let bin = dir.join("program");
    if let Err(e) = emit_and_compile(&fe, &GenMode::Run, &bin) {
        let _ = std::fs::remove_dir_all(&dir);
        eprintln!("error: {}", e);
        return 1;
    }
    let status = Command::new(&bin).status();
    let _ = std::fs::remove_dir_all(&dir);
    match status {
        Ok(s) => s.code().unwrap_or(1) as u8,
        Err(e) => {
            eprintln!("error: cannot run program: {}", e);
            1
        }
    }
}

fn collect_tests(fe: &FrontEnd) -> Vec<(usize, usize, String, String, u32)> {
    let mut out = Vec::new();
    for (mi, module) in fe.load.modules.iter().enumerate() {
        let file = fe.load.sources.file(module.file).display.clone();
        for (ii, item) in module.program.items.iter().enumerate() {
            if let crate::ast::Item::Test(td) = item {
                let line = fe.load.sources.pos(&td.span).0;
                out.push((mi, ii, td.name.clone(), file.clone(), line));
            }
        }
    }
    out
}

fn cmd_test(args: &[String]) -> u8 {
    let (file, json) = match one_file_args(args, "usage: kriv test [--json] <file>") {
        Ok(v) => v,
        Err(code) => return code,
    };
    let fe = match frontend(&file) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("error: {}", e);
            return 1;
        }
    };
    if !fe.errors.is_empty() {
        print_errors(&fe.errors, false);
        return 1;
    }
    let tests = collect_tests(&fe);
    let mode = GenMode::Test(&tests);
    let c = match codegen::generate(
        &fe.load.sources,
        &fe.load.modules,
        &fe.check.fn_sigs,
        &fe.check.fn_instances,
        &fe.check.type_defs,
        &fe.check.lambda_captures,
        &fe.check.captured_bindings,
        &mode,
    ) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {}", e);
            return 1;
        }
    };
    let dir = match temp_build_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: {}", e);
            return 1;
        }
    };
    let bin = dir.join("program");
    if let Err(e) = compile_c(&dir, &c, &bin, true) {
        eprintln!("error: {}", e);
        let _ = std::fs::remove_dir_all(&dir);
        return 1;
    }
    let mut cmd = Command::new(&bin);
    if json {
        cmd.arg("--json");
    }
    let status = cmd.status();
    let _ = std::fs::remove_dir_all(&dir);
    match status {
        Ok(s) => s.code().unwrap_or(1) as u8,
        Err(e) => {
            eprintln!("error: cannot run tests: {}", e);
            1
        }
    }
}

fn cmd_spec(_args: &[String]) -> u8 {
    let (reference, catalog, stdlib): (&str, &[crate::catalog::ErrorMeta], &[(&str, &str)]) = if crate::v1::enabled() {
        (REFERENCE_V1, crate::catalog_v1::CATALOG, crate::stdlib_v1::STDLIB)
    } else {
        (REFERENCE, crate::catalog::CATALOG, crate::stdlib::STDLIB)
    };
    let mut out = String::new();
    out.push_str(reference.trim_end());
    out.push_str("\n\n# Stdlib (generated from compiler tables)\n\n");
    for (sig, rule) in stdlib {
        out.push_str(&format!("- `{}` — {}\n", sig, rule));
    }
    out.push_str("\n# Error codes (generated from compiler tables)\n\n");
    for m in catalog {
        out.push_str(&format!("- `{}` {} — `{}`\n", m.code, m.state, m.template));
    }
    out.push_str("\n# No-fix compile codes (generated from compiler tables)\n\n");
    for m in catalog {
        if m.code.starts_with("KRV-E") && m.state == "no-fix" {
            out.push_str(&format!("- `{}` — {}\n", m.code, m.rule));
        }
    }
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = lock.write_all(out.as_bytes());
    0
}

/// Parse one file for the formatter without following imports.
pub fn parse_program_text(display: &str, text: String) -> (Program, Vec<crate::lexer::Comment>, crate::ast::Sources, Vec<Error>) {
    let mut sources = crate::ast::Sources::new();
    let path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(display);
    let id = sources.add(display.to_string(), path, text);
    let parsed = crate::parser::parse(&sources, id);
    (parsed.program, parsed.comments, sources, parsed.errors)
}
