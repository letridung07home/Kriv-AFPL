//! Test harness: expectations, pass/error results and reporting.

use std::cell::RefCell;
use std::ffi::CStr;
use std::os::raw::{c_char, c_void};

use crate::equality::eq_val;
use crate::escape::quote_str;
use crate::render::{diff_path, render};
use crate::runtime::{
    code_name, kriv_pop_handler, kriv_push_handler, pass_result, raise, Failure, TestResult, RT,
};
use crate::value::{as_bool, KVal, K_BOOL};

#[repr(C)]
pub struct KTestDesc {
    name: *const c_char,
    file: *const c_char,
    line: i32,
    func: Option<extern "C" fn()>,
}

#[no_mangle]
pub extern "C" fn kriv_test_prepare() {
    RT.with(|rt| {
        rt.borrow_mut().reset_for_test();
    });
    #[cfg(kriv_fake)]
    crate::world_fake::reset();
}

fn t_failure(code: i32, message: &str, line: i32, expected: Option<String>, actual: Option<String>, path: Option<String>) -> ! {
    let stack = RT.with(|rt| rt.borrow().stack());
    raise(Failure {
        code,
        message: message.to_string(),
        line,
        stack,
        expected,
        actual,
        path,
        detail: None,
    });
}

#[no_mangle]
pub extern "C" fn kriv_t_expect_bool(b: KVal, line: i32) {
    if b.tag == K_BOOL && as_bool(b) {
        return;
    }
    t_failure(
        1001,
        "assertion failed",
        line,
        Some("true".to_string()),
        Some(render(b)),
        Some(String::new()),
    );
}

#[no_mangle]
pub extern "C" fn kriv_t_expect_eq(actual: KVal, expected: KVal, line: i32) {
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    let ok = unsafe { eq_val(actual, expected, &mut visiting, line) };
    if ok {
        return;
    }
    let path = diff_path(actual, expected);
    t_failure(
        1001,
        "assertion failed",
        line,
        Some(render(expected)),
        Some(render(actual)),
        Some(path),
    );
}

#[no_mangle]
pub extern "C" fn kriv_t_expect_ne(actual: KVal, expected: KVal, line: i32) {
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    let ok = unsafe { eq_val(actual, expected, &mut visiting, line) };
    if !ok {
        return;
    }
    t_failure(
        1001,
        "assertion failed",
        line,
        Some(format!("not {}", render(expected))),
        Some(render(actual)),
        Some(String::new()),
    );
}

#[no_mangle]
pub extern "C" fn kriv_t_fail_none(actual: KVal, line: i32, expected_msg: *const c_char) {
    let m = unsafe { CStr::from_ptr(expected_msg) }.to_string_lossy().into_owned();
    t_failure(
        1002,
        "expected failure, none raised",
        line,
        Some(m),
        Some(render(actual)),
        Some(String::new()),
    );
}

#[no_mangle]
pub extern "C" fn kriv_t_check_fail(line: i32, expected_msg: *const c_char) {
    let expected = unsafe { CStr::from_ptr(expected_msg) }.to_string_lossy().into_owned();
    let err = RT.with(|rt| rt.borrow_mut().take_last_err());
    let Some(f) = err else {
        t_failure(
            1002,
            "expected failure, none raised",
            line,
            Some(expected),
            Some("no failure".to_string()),
            Some(String::new()),
        );
    };
    if f.message == expected {
        return;
    }
    t_failure(
        1003,
        "wrong failure message",
        f.line,
        Some(expected),
        Some(f.message.clone()),
        Some(String::new()),
    );
}

fn take_failure_for_result() -> Failure {
    RT.with(|rt| {
        rt.borrow_mut().take_last_err().unwrap_or(Failure {
            code: 1,
            message: "unknown failure".to_string(),
            line: 0,
            stack: Vec::new(),
            expected: None,
            actual: None,
            path: None,
            detail: None,
        })
    })
}

fn result_from_failure(f: Failure) -> TestResult {
    if f.code >= 1000 {
        TestResult {
            status: "fail",
            code: code_name(f.code),
            message: f.message,
            line: f.line,
            expected: f.expected,
            actual: f.actual,
            path: f.path,
            detail: f.detail,
        }
    } else {
        // Runtime failure inside a test becomes KRV-T004 unexpected runtime failure.
        let mut detail = format!("{} {}", code_name(f.code), f.message);
        if !f.stack.is_empty() {
            detail.push_str(&format!("; stack: {}", f.stack.join(" -> ")));
        }
        TestResult {
            status: "fail",
            code: "KRV-T004".to_string(),
            message: "unexpected runtime failure".to_string(),
            line: f.line,
            expected: None,
            actual: Some(format!("{}: {}", code_name(f.code), f.message)),
            path: None,
            detail: Some(detail),
        }
    }
}

#[no_mangle]
pub extern "C" fn kriv_test_pass(pass: i32, idx: i32) {
    RT.with(|rt| {
        rt.borrow_mut().record_pass(pass, idx);
    });
}

#[no_mangle]
pub extern "C" fn kriv_test_error(pass: i32, idx: i32) {
    let f = take_failure_for_result();
    let res = result_from_failure(f);
    RT.with(|rt| {
        rt.borrow_mut().record_result(pass, idx, res);
    });
}

#[no_mangle]
pub extern "C" fn kriv_test_report(json: i32) -> i32 {
    let (results, count) = RT.with(|rt| rt.borrow_mut().take_results());
    let n = count as usize;
    let mut failures_total = 0usize;
    let mut entries: Vec<(String, String, i32, Vec<TestResult>)> = Vec::new();
    for i in 0..n {
        let r0 = results.get(i).cloned().unwrap_or_else(|| TestResult {
            status: "fail",
            code: "KRV-T006".to_string(),
            message: "test result changed on rerun".to_string(),
            line: 0,
            expected: None,
            actual: None,
            path: None,
            detail: None,
        });
        let r1 = results.get(n + i).cloned().unwrap_or_else(|| r0.clone());
        let (name, tfile, tline) = test_meta(i);
        let mut fails: Vec<TestResult> = Vec::new();
        if r0 == r1 {
            if r0.status == "fail" {
                fails.push(r0);
            }
        } else {
            fails.push(TestResult {
                status: "fail",
                code: "KRV-T006".to_string(),
                message: "test result changed on rerun".to_string(),
                line: tline,
                expected: Some(describe_result(&r0)),
                actual: Some(describe_result(&r1)),
                path: None,
                detail: None,
            });
        }
        if !fails.is_empty() {
            failures_total += 1;
        }
        entries.push((name, tfile, tline, fails));
    }
    if json != 0 {
        let mut out = String::from("{\"ok\":");
        out.push_str(if failures_total == 0 { "true" } else { "false" });
        out.push_str(",\"tests\":[");
        for (i, (name, tfile, tline, fails)) in entries.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("{\"name\":");
            out.push_str(&quote_str(name));
            out.push_str(",\"file\":");
            out.push_str(&quote_str(tfile));
            out.push_str(&format!(",\"line\":{}", tline));
            if fails.is_empty() {
                out.push_str(",\"status\":\"pass\"}");
            } else {
                out.push_str(",\"status\":\"fail\",\"failures\":[");
                for (j, f) in fails.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    out.push_str("{\"code\":");
                    out.push_str(&quote_str(&f.code));
                    out.push_str(",\"message\":");
                    out.push_str(&quote_str(&f.message));
                    out.push_str(&format!(",\"line\":{}", f.line));
                    if let Some(e) = &f.expected {
                        out.push_str(",\"expected\":");
                        out.push_str(&quote_str(e));
                    }
                    if let Some(a) = &f.actual {
                        out.push_str(",\"actual\":");
                        out.push_str(&quote_str(a));
                    }
                    if let Some(p) = &f.path {
                        out.push_str(",\"path\":");
                        out.push_str(&quote_str(p));
                    }
                    if let Some(d) = &f.detail {
                        out.push_str(",\"detail\":");
                        out.push_str(&quote_str(d));
                    }
                    out.push('}');
                }
                out.push_str("]}");
            }
        }
        out.push_str("]}");
        println!("{}", out);
    } else {
        for (name, tfile, tline, fails) in entries.iter() {
            if fails.is_empty() {
                println!("PASS  {}  ({}:{})", name, tfile, tline);
            } else {
                println!("FAIL  {}  ({}:{})", name, tfile, tline);
                for f in fails {
                    println!("  {}", f.code);
                    println!("  {}", f.message);
                    println!("  line: {}", f.line);
                    if let Some(e) = &f.expected {
                        println!("  expected: {}", e);
                    }
                    if let Some(a) = &f.actual {
                        println!("  actual: {}", a);
                    }
                    if let Some(p) = &f.path {
                        if !p.is_empty() {
                            println!("  first difference: {}", p);
                        }
                    }
                    if let Some(d) = &f.detail {
                        println!("  {}", d);
                    }
                }
            }
        }
        let passed = entries.len() - failures_total;
        println!();
        println!("{} test(s): {} passed, {} failed", entries.len(), passed, failures_total);
    }
    if failures_total == 0 {
        0
    } else {
        1
    }
}

fn describe_result(r: &TestResult) -> String {
    if r.status == "pass" {
        "pass".to_string()
    } else {
        format!("fail: {} {}", r.code, r.message)
    }
}

thread_local! {
    static TEST_META: RefCell<Vec<(String, String, i32)>> = RefCell::new(Vec::new());
}

fn test_meta(idx: usize) -> (String, String, i32) {
    TEST_META.with(|m| {
        let v = m.borrow();
        v.get(idx).cloned().unwrap_or_else(|| (format!("test {}", idx), String::new(), 0))
    })
}

fn set_test_meta(idx: i32, name: *const c_char, file: *const c_char, line: i32) {
    let n = unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned();
    let f = unsafe { CStr::from_ptr(file) }.to_string_lossy().into_owned();
    TEST_META.with(|m| {
        let mut v = m.borrow_mut();
        let i = idx as usize;
        if v.len() <= i {
            v.resize(i + 1, (String::new(), String::new(), 0));
        }
        v[i] = (n, f, line);
    });
    RT.with(|rt| rt.borrow_mut().ensure_test_count(idx));
}

#[no_mangle]
pub extern "C" fn kriv_test_add_meta(idx: i32, name: *const c_char, file: *const c_char, line: i32) {
    set_test_meta(idx, name, file, line);
}

// ---------------------------------------------------------------------------
// Test runner: each test runs in a fresh child process (isolation and timeout)
// ---------------------------------------------------------------------------

const DEFAULT_TEST_TIMEOUT_MS: u64 = 5000;

fn put_str(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(&(s.len() as u32).to_le_bytes());
    buf.extend_from_slice(s.as_bytes());
}

fn put_opt(buf: &mut Vec<u8>, s: &Option<String>) {
    match s {
        Some(v) => {
            buf.push(1);
            put_str(buf, v);
        }
        None => buf.push(0),
    }
}

fn encode_result(r: &TestResult) -> Vec<u8> {
    let mut b = Vec::new();
    b.push(if r.status == "pass" { 1u8 } else { 0u8 });
    put_str(&mut b, &r.code);
    put_str(&mut b, &r.message);
    b.extend_from_slice(&r.line.to_le_bytes());
    put_opt(&mut b, &r.expected);
    put_opt(&mut b, &r.actual);
    put_opt(&mut b, &r.path);
    put_opt(&mut b, &r.detail);
    b
}

fn get_str(b: &[u8], pos: &mut usize) -> Option<String> {
    if *pos + 4 > b.len() {
        return None;
    }
    let len = u32::from_le_bytes([b[*pos], b[*pos + 1], b[*pos + 2], b[*pos + 3]]) as usize;
    *pos += 4;
    if *pos + len > b.len() {
        return None;
    }
    let s = String::from_utf8(b[*pos..*pos + len].to_vec()).ok()?;
    *pos += len;
    Some(s)
}

fn get_opt(b: &[u8], pos: &mut usize) -> Option<Option<String>> {
    let tag = *b.get(*pos)?;
    *pos += 1;
    match tag {
        0 => Some(None),
        1 => get_str(b, pos).map(Some),
        _ => None,
    }
}

fn decode_result(b: &[u8]) -> Option<TestResult> {
    let mut pos = 0usize;
    let st = *b.get(pos)?;
    pos += 1;
    let code = get_str(b, &mut pos)?;
    let message = get_str(b, &mut pos)?;
    if pos + 4 > b.len() {
        return None;
    }
    let line = i32::from_le_bytes([b[pos], b[pos + 1], b[pos + 2], b[pos + 3]]);
    pos += 4;
    let expected = get_opt(b, &mut pos)?;
    let actual = get_opt(b, &mut pos)?;
    let path = get_opt(b, &mut pos)?;
    let detail = get_opt(b, &mut pos)?;
    Some(TestResult {
        status: if st == 1 { "pass" } else { "fail" },
        code,
        message,
        line,
        expected,
        actual,
        path,
        detail,
    })
}

fn test_timeout_result(idx: usize, limit_ms: u64) -> TestResult {
    let (_name, _file, tline) = test_meta(idx);
    TestResult {
        status: "fail",
        code: "KRV-T005".to_string(),
        message: "test timed out".to_string(),
        line: tline,
        expected: None,
        actual: None,
        path: None,
        detail: Some(format!("limit: {} ms", limit_ms)),
    }
}

fn crashed_result(status: i32) -> TestResult {
    TestResult {
        status: "fail",
        code: "KRV-T004".to_string(),
        message: "unexpected runtime failure".to_string(),
        line: 0,
        expected: None,
        actual: Some(format!("test process exited without a result (status {})", status)),
        path: None,
        detail: Some("test process exited without a result".to_string()),
    }
}

#[cfg(unix)]
fn run_one_test(pass: i32, idx: i32, func: Option<extern "C" fn()>, limit_ms: u64) {
    use std::io::Read;
    use std::os::unix::io::FromRawFd;

    extern "C" {
        fn pipe(fds: *mut i32) -> i32;
        fn fork() -> i32;
        fn close(fd: i32) -> i32;
        fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
        fn kill(pid: i32, sig: i32) -> i32;
        fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
        fn _exit(code: i32) -> !;
        fn setjmp(env: *mut c_void) -> i32;
    }
    const WNOHANG: i32 = 1;
    const SIGKILL: i32 = 9;

    let mut fds = [0i32; 2];
    if unsafe { pipe(fds.as_mut_ptr()) } != 0 {
        run_in_process(pass, idx, func);
        return;
    }
    let pid = unsafe { fork() };
    if pid < 0 {
        unsafe {
            close(fds[0]);
            close(fds[1]);
        }
        run_in_process(pass, idx, func);
        return;
    }
    if pid == 0 {
        // Child: fresh address space gives complete per-test isolation.
        unsafe { close(fds[0]) };
        kriv_test_prepare();
        let mut jb = [0u64; 64];
        let jb_ptr = jb.as_mut_ptr() as *mut c_void;
        kriv_push_handler(jb_ptr);
        let res = if unsafe { setjmp(jb_ptr) } == 0 {
            if let Some(f) = func {
                f();
            }
            kriv_pop_handler();
            pass_result()
        } else {
            kriv_pop_handler();
            let f = take_failure_for_result();
            result_from_failure(f)
        };
        let bytes = encode_result(&res);
        let mut written = 0usize;
        while written < bytes.len() {
            let n = unsafe { write(fds[1], bytes[written..].as_ptr() as *const c_void, bytes.len() - written) };
            if n <= 0 {
                break;
            }
            written += n as usize;
        }
        unsafe {
            close(fds[1]);
            _exit(0);
        }
    }
    // Parent: drain the result pipe on a helper thread while waiting with a deadline.
    unsafe { close(fds[1]) };
    let fd = fds[0];
    let reader = std::thread::spawn(move || {
        let mut file = unsafe { std::fs::File::from_raw_fd(fd) };
        let mut buf = Vec::new();
        let _ = file.read_to_end(&mut buf);
        buf
    });
    let started = std::time::Instant::now();
    let limit = std::time::Duration::from_millis(limit_ms);
    let mut status: i32 = 0;
    let mut timed_out = false;
    loop {
        let r = unsafe { waitpid(pid, &mut status, WNOHANG) };
        if r == pid {
            break;
        }
        if started.elapsed() >= limit {
            timed_out = true;
            unsafe {
                kill(pid, SIGKILL);
                waitpid(pid, &mut status, 0);
            }
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let bytes = reader.join().unwrap_or_default();
    let res = if timed_out {
        test_timeout_result(idx as usize, limit_ms)
    } else {
        decode_result(&bytes).unwrap_or_else(|| crashed_result(status))
    };
    RT.with(|rt| rt.borrow_mut().record_result(pass, idx, res));
}

fn run_in_process(pass: i32, idx: i32, func: Option<extern "C" fn()>) {
    extern "C" {
        fn setjmp(env: *mut c_void) -> i32;
    }
    kriv_test_prepare();
    let mut jb = [0u64; 64];
    let jb_ptr = jb.as_mut_ptr() as *mut c_void;
    kriv_push_handler(jb_ptr);
    if unsafe { setjmp(jb_ptr) } == 0 {
        if let Some(f) = func {
            f();
        }
        kriv_pop_handler();
        RT.with(|rt| rt.borrow_mut().record_pass(pass, idx));
    } else {
        kriv_pop_handler();
        kriv_test_error(pass, idx);
    }
}

/// Run every test twice (pass 0 forward, pass 1 reversed) and print the report.
#[no_mangle]
pub unsafe extern "C" fn kriv_run_tests(tests: *const KTestDesc, count: i32, json: i32) -> i32 {
    let n = count.max(0) as usize;
    for i in 0..n {
        let d = &*tests.add(i);
        set_test_meta(i as i32, d.name, d.file, d.line);
    }
    let limit_ms = std::env::var("KRIV_TEST_TIMEOUT_MS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(DEFAULT_TEST_TIMEOUT_MS);
    for pass in 0..2i32 {
        for step in 0..n {
            let idx = if pass == 0 { step } else { n - 1 - step };
            let d = &*tests.add(idx);
            run_one_test(pass, idx as i32, d.func, limit_ms);
        }
    }
    kriv_test_report(json)
}

#[no_mangle]
pub extern "C" fn kriv_report_runtime_error() -> i32 {
    let text = RT.with(|rt| rt.borrow().last_error_text());
    if let Some(t) = text {
        eprintln!("{}", t);
    }
    1
}
