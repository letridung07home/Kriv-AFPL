//! Test harness: expectations, pass/error results and reporting.

use std::cell::RefCell;
use std::ffi::CStr;
use std::os::raw::c_char;

use crate::equality::eq_val;
use crate::escape::quote_str;
use crate::render::{diff_path, render};
use crate::runtime::{code_name, raise, Failure, TestResult, RT};
use crate::value::{as_bool, KVal, K_BOOL};

#[no_mangle]
pub extern "C" fn kriv_test_prepare() {
    RT.with(|rt| {
        rt.borrow_mut().reset_for_test();
    });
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

#[no_mangle]
pub extern "C" fn kriv_test_add_meta(idx: i32, name: *const c_char, file: *const c_char, line: i32) {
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
pub extern "C" fn kriv_report_runtime_error() -> i32 {
    let text = RT.with(|rt| rt.borrow().last_error_text());
    if let Some(t) = text {
        eprintln!("{}", t);
    }
    1
}
