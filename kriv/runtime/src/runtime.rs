//! Runtime state, failures, handlers and stack frames.

use std::cell::RefCell;
use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};

use crate::construct::scalars_to_string;
use crate::value::{str_ref, KVal};

extern "C" {
    fn longjmp(env: *mut c_void, val: c_int) -> !;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Failure {
    pub(crate) code: i32,
    pub(crate) message: String,
    pub(crate) line: i32,
    pub(crate) stack: Vec<String>,
    pub(crate) expected: Option<String>,
    pub(crate) actual: Option<String>,
    pub(crate) path: Option<String>,
    pub(crate) detail: Option<String>,
}

struct Handler {
    jb: usize,
    frames: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TestResult {
    pub(crate) status: &'static str, // "pass" or "fail"
    pub(crate) code: String,
    pub(crate) message: String,
    pub(crate) line: i32,
    pub(crate) expected: Option<String>,
    pub(crate) actual: Option<String>,
    pub(crate) path: Option<String>,
    pub(crate) detail: Option<String>,
}

pub(crate) struct Runtime {
    frames: Vec<String>,
    handlers: Vec<Handler>,
    last_err: Option<Failure>,
    results: Vec<TestResult>, // pass0 then pass1
    test_count: i32,
}

thread_local! {
    pub(crate) static RT: RefCell<Runtime> = RefCell::new(Runtime {
        frames: Vec::new(),
        handlers: Vec::new(),
        last_err: None,
        results: Vec::new(),
        test_count: 0,
    });
}

impl Runtime {
    pub(crate) fn reset_for_test(&mut self) {
        self.last_err = None;
        self.frames.clear();
        self.handlers.clear();
    }

    pub(crate) fn stack(&self) -> Vec<String> {
        self.frames.clone()
    }

    pub(crate) fn take_last_err(&mut self) -> Option<Failure> {
        self.last_err.take()
    }

    pub(crate) fn last_error_text(&self) -> Option<String> {
        self.last_err.as_ref().map(format_failure)
    }

    pub(crate) fn record_pass(&mut self, pass: i32, idx: i32) {
        self.record_result(pass, idx, pass_result());
    }

    pub(crate) fn record_result(&mut self, pass: i32, idx: i32, res: TestResult) {
        let slot = (pass * self.test_count + idx) as usize;
        if self.results.len() <= slot {
            self.results.resize(slot + 1, pass_result());
        }
        self.results[slot] = res;
    }

    pub(crate) fn take_results(&mut self) -> (Vec<TestResult>, i32) {
        (std::mem::take(&mut self.results), self.test_count)
    }

    pub(crate) fn ensure_test_count(&mut self, idx: i32) {
        if self.test_count <= idx {
            self.test_count = idx + 1;
        }
    }
}

pub(crate) fn pass_result() -> TestResult {
    TestResult {
        status: "pass",
        code: String::new(),
        message: String::new(),
        line: 0,
        expected: None,
        actual: None,
        path: None,
        detail: None,
    }
}

pub(crate) fn raise(f: Failure) -> ! {
    let jb: Option<usize> = RT.with(|rt| {
        let mut r = rt.borrow_mut();
        r.last_err = Some(f);
        r.handlers.last().map(|h| h.jb)
    });
    match jb {
        Some(p) => unsafe { longjmp(p as *mut c_void, 1) },
        None => {
            let text = RT.with(|rt| rt.borrow().last_error_text());
            if let Some(t) = text {
                eprintln!("{}", t);
            }
            std::process::exit(1);
        }
    }
}

pub(crate) fn code_name(code: i32) -> String {
    if code >= 1000 {
        format!("KRV-T{:03}", code - 1000)
    } else {
        format!("KRV-R{:03}", code)
    }
}

pub(crate) fn format_failure(f: &Failure) -> String {
    let mut out = String::new();
    out.push_str(&format!("{}  {}", code_name(f.code), f.message));
    out.push('\n');
    out.push_str(&format!("  line: {}\n", f.line));
    if let Some(e) = &f.expected {
        out.push_str(&format!("  expected: {}\n", e));
    }
    if let Some(a) = &f.actual {
        out.push_str(&format!("  actual: {}\n", a));
    }
    if let Some(p) = &f.path {
        if !p.is_empty() {
            out.push_str(&format!("  first difference: {}\n", p));
        }
    }
    if let Some(d) = &f.detail {
        out.push_str(&format!("  {}\n", d));
    }
    if !f.stack.is_empty() {
        out.push_str(&format!("  stack: {}\n", f.stack.join(" -> ")));
    }
    out.trim_end().to_string()
}

pub(crate) fn fail_at(code: i32, msg: impl Into<String>, line: i32) -> ! {
    let stack = RT.with(|rt| rt.borrow().stack());
    raise(Failure {
        code,
        message: msg.into(),
        line,
        stack,
        expected: None,
        actual: None,
        path: None,
        detail: None,
    })
}

#[no_mangle]
pub extern "C" fn kriv_enter(f: *const c_char) {
    let name = unsafe { CStr::from_ptr(f) }.to_string_lossy().into_owned();
    RT.with(|rt| rt.borrow_mut().frames.push(name));
}

#[no_mangle]
pub extern "C" fn kriv_leave() {
    RT.with(|rt| {
        rt.borrow_mut().frames.pop();
    });
}

#[no_mangle]
pub extern "C" fn kriv_fail_msg(msg: KVal, line: i32) -> ! {
    let m = unsafe { scalars_to_string(str_ref(msg)) };
    fail_at(1, m, line);
}

#[no_mangle]
pub extern "C" fn kriv_push_handler(jb: *mut c_void) {
    RT.with(|rt| {
        let mut r = rt.borrow_mut();
        let frames = r.frames.len();
        let jb = jb as usize;
        r.handlers.push(Handler { jb, frames });
    });
}

#[no_mangle]
pub extern "C" fn kriv_pop_handler() {
    RT.with(|rt| {
        let mut r = rt.borrow_mut();
        if let Some(h) = r.handlers.pop() {
            r.frames.truncate(h.frames);
        }
    });
}
