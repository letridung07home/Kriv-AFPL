//! Fake world providers for `kriv test`. Deterministic and isolated per test.

use std::cell::RefCell;

use crate::construct::str_from_rust;
use crate::runtime::fail_at;
use crate::rng::SplitMix64;
use crate::value::{as_int, k_bool, k_int, k_null, list_items, KVal};
use crate::world::{
    first_file_prefix, http_request_parts, http_request_value, http_response_value, int_list,
    k_string, str_list, validate_path,
};

struct RecordedRequest {
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

struct Route {
    method: String,
    url: String,
    responses: Vec<(i64, String)>,
}

struct FakeState {
    clock: i64,
    rng: SplitMix64,
    script: Option<Vec<i64>>,
    script_idx: usize,
    random_calls: Vec<i64>,
    routes: Vec<Route>,
    requests: Vec<RecordedRequest>,
    sleeps: Vec<i64>,
    output: Vec<String>,
    files: Vec<(String, Option<String>)>,
}

impl FakeState {
    fn new() -> FakeState {
        FakeState {
            clock: 0,
            rng: SplitMix64::new(0),
            script: None,
            script_idx: 0,
            random_calls: Vec::new(),
            routes: Vec::new(),
            requests: Vec::new(),
            sleeps: Vec::new(),
            output: Vec::new(),
            files: Vec::new(),
        }
    }
}

thread_local! {
    static FAKE: RefCell<FakeState> = RefCell::new(FakeState::new());
}

/// Fresh test world: clock 0, seed 0, no script, no routes, no logs, empty files.
pub(crate) fn reset() {
    FAKE.with(|cell| {
        *cell.borrow_mut() = FakeState::new();
    });
}

fn io_fail(detail: String, line: i32) -> ! {
    fail_at(5, format!("io error: {}", detail), line)
}

fn bad_arg(detail: String, line: i32) -> ! {
    fail_at(4, format!("invalid argument to {}", detail), line)
}

/// A folder exists while some entry path starts with `dir/`.
fn folder_exists(files: &[(String, Option<String>)], dir: &str) -> bool {
    files.iter().any(|(k, _)| {
        k.len() > dir.len() + 1 && k.starts_with(dir) && k.as_bytes().get(dir.len()) == Some(&b'/')
    })
}

fn file_prefix(files: &[(String, Option<String>)], p: &str) -> Option<String> {
    first_file_prefix(p, |prefix| files.iter().any(|(k, _)| k == prefix))
}

pub(crate) unsafe fn console_print(text: KVal) {
    let s = k_string(text);
    FAKE.with(|cell| cell.borrow_mut().output.push(s));
}

pub(crate) unsafe fn fs_read_text(path: KVal, line: i32) -> KVal {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    let res: Result<Option<String>, String> = FAKE.with(|cell| {
        let st = cell.borrow();
        if let Some((_, v)) = st.files.iter().find(|(k, _)| *k == p) {
            return Ok(v.clone());
        }
        if let Some(file) = file_prefix(&st.files, &p) {
            return Err(format!("is a file {}", file));
        }
        if folder_exists(&st.files, &p) {
            return Err(format!("is a folder {}", p));
        }
        Ok(None)
    });
    match res {
        Ok(Some(t)) => str_from_rust(&t),
        Ok(None) => k_null(),
        Err(detail) => io_fail(detail, line),
    }
}

pub(crate) unsafe fn fs_write_text(path: KVal, text: KVal, line: i32) {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    let t = k_string(text);
    let res: Result<(), String> = FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        if let Some(file) = file_prefix(&st.files, &p) {
            return Err(format!("is a file {}", file));
        }
        if folder_exists(&st.files, &p) {
            return Err(format!("is a folder {}", p));
        }
        if let Some((parent, _)) = p.rsplit_once('/') {
            if !folder_exists(&st.files, parent) {
                return Err(format!("no such folder {}", parent));
            }
        }
        if let Some(entry) = st.files.iter_mut().find(|(k, _)| *k == p) {
            entry.1 = Some(t);
        } else {
            st.files.push((p.clone(), Some(t)));
        }
        Ok(())
    });
    if let Err(detail) = res {
        io_fail(detail, line);
    }
}

pub(crate) unsafe fn fs_exists(path: KVal, line: i32) -> KVal {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    let exists = FAKE.with(|cell| cell.borrow().files.iter().any(|(k, v)| *k == p && v.is_some()));
    k_bool(exists)
}

pub(crate) unsafe fn fs_list(dir: KVal, line: i32) -> KVal {
    let d = k_string(dir);
    if let Err(detail) = validate_path(&d, true) {
        io_fail(detail, line);
    }
    let res: Result<Vec<String>, String> = FAKE.with(|cell| {
        let st = cell.borrow();
        if !d.is_empty() {
            if let Some(file) = file_prefix(&st.files, &d) {
                return Err(format!("is a file {}", file));
            }
            if st.files.iter().any(|(k, _)| *k == d) {
                return Err(format!("is a file {}", d));
            }
            if !folder_exists(&st.files, &d) {
                return Err(format!("no such folder {}", d));
            }
        }
        let mut names: Vec<String> = Vec::new();
        for (k, _) in st.files.iter() {
            if d.is_empty() {
                if !k.contains('/') {
                    names.push(k.clone());
                }
            } else if let Some(rest) = k.strip_prefix(&format!("{}/", d)) {
                if !rest.is_empty() && !rest.contains('/') {
                    names.push(rest.to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    });
    match res {
        Ok(names) => str_list(&names),
        Err(detail) => io_fail(detail, line),
    }
}

pub(crate) unsafe fn http_request(req: KVal, line: i32) -> KVal {
    let parts = http_request_parts(req);
    let res: Result<(i64, String), String> = FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.requests.push(RecordedRequest {
            method: parts.method.clone(),
            url: parts.url.clone(),
            headers: parts.headers.clone(),
            body: parts.body.clone(),
        });
        let idx = st
            .routes
            .iter()
            .position(|r| r.method == parts.method && r.url == parts.url);
        let Some(idx) = idx else {
            return Err(format!("no fake route: {} {}", parts.method, parts.url));
        };
        let route = &mut st.routes[idx];
        if route.responses.len() > 1 {
            Ok(route.responses.remove(0))
        } else {
            Ok(route.responses[0].clone())
        }
    });
    match res {
        Ok((status, body)) => http_response_value(status, &body),
        Err(msg) => fail_at(7, msg, line),
    }
}

pub(crate) unsafe fn time_now_ms() -> KVal {
    let now = FAKE.with(|cell| cell.borrow().clock);
    k_int(now)
}

pub(crate) unsafe fn time_sleep(ms: KVal, line: i32) {
    let n = as_int(ms);
    if n < 0 {
        bad_arg("time.sleep: negative duration".to_string(), line);
    }
    FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.clock = st.clock.wrapping_add(n);
        st.sleeps.push(n);
    });
}

pub(crate) unsafe fn random_int(n: KVal, line: i32) -> KVal {
    let k = as_int(n);
    let res: Result<i64, String> = FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.random_calls.push(k);
        if k <= 0 {
            return Err("random.int: n must be positive".to_string());
        }
        if let Some(script) = &st.script {
            if st.script_idx >= script.len() {
                return Err("random.int: script ran out".to_string());
            }
            let v = script[st.script_idx];
            st.script_idx += 1;
            if v < 0 || v >= k {
                return Err(format!("random.int: value {} out of range for n {}", v, k));
            }
            Ok(v)
        } else {
            Ok(st.rng.below(k as u64) as i64)
        }
    });
    match res {
        Ok(v) => k_int(v),
        Err(detail) => bad_arg(detail, line),
    }
}

// `net` has no fake provider: the checker rejects tests that need it (KRV-E401),
// so these are only a safety net if generated code ever calls them.
fn net_unavailable(line: i32) -> ! {
    fail_at(8, "network error: not available in fake mode".to_string(), line)
}

pub(crate) unsafe fn net_connect(_host: KVal, _port: KVal, line: i32) -> KVal {
    net_unavailable(line)
}

pub(crate) unsafe fn tcp_send(_tcp: KVal, _text: KVal, line: i32) {
    net_unavailable(line);
}

pub(crate) unsafe fn tcp_recv_line(_tcp: KVal, line: i32) -> KVal {
    net_unavailable(line)
}

pub(crate) unsafe fn tcp_close(_tcp: KVal, line: i32) {
    net_unavailable(line);
}

// ---------------------------------------------------------------------------
// C ABI: test setup `fake.*` (fake runtime only)
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn kriv_fake_clock(ms: KVal, _line: i32) {
    let n = as_int(ms);
    FAKE.with(|cell| cell.borrow_mut().clock = n);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fake_seed(seed: KVal, _line: i32) {
    let s = as_int(seed) as u64;
    FAKE.with(|cell| cell.borrow_mut().rng.state = s);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fake_file(path: KVal, text: KVal, line: i32) {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    let t = k_string(text);
    FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        if let Some(entry) = st.files.iter_mut().find(|(k, _)| *k == p) {
            entry.1 = Some(t);
        } else {
            st.files.push((p.clone(), Some(t)));
        }
    });
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fake_missing_file(path: KVal, line: i32) {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        if let Some(entry) = st.files.iter_mut().find(|(k, _)| *k == p) {
            entry.1 = None;
        } else {
            st.files.push((p.clone(), None));
        }
    });
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fake_http(method: KVal, url: KVal, status: KVal, body: KVal, _line: i32) {
    let m = k_string(method);
    let u = k_string(url);
    let s = as_int(status);
    let b = k_string(body);
    FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        if let Some(route) = st.routes.iter_mut().find(|r| r.method == m && r.url == u) {
            route.responses.push((s, b));
        } else {
            st.routes.push(Route { method: m, url: u, responses: vec![(s, b)] });
        }
    });
}

#[no_mangle]
pub extern "C" fn kriv_fake_output() -> KVal {
    let lines: Vec<String> = FAKE.with(|cell| cell.borrow().output.clone());
    str_list(&lines)
}

#[no_mangle]
pub extern "C" fn kriv_fake_requests() -> KVal {
    let reqs: Vec<KVal> = FAKE.with(|cell| {
        cell.borrow()
            .requests
            .iter()
            .map(|r| {
                http_request_value(&crate::world::RequestParts {
                    method: r.method.clone(),
                    url: r.url.clone(),
                    headers: r.headers.clone(),
                    body: r.body.clone(),
                })
            })
            .collect()
    });
    crate::value::alloc_list(reqs)
}

#[no_mangle]
pub extern "C" fn kriv_fake_sleeps() -> KVal {
    let sleeps: Vec<i64> = FAKE.with(|cell| cell.borrow().sleeps.clone());
    int_list(&sleeps)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fake_random(values: KVal, _line: i32) {
    let vals: Vec<i64> = list_items(values).iter().map(|v| as_int(*v)).collect();
    FAKE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.script = Some(vals);
        st.script_idx = 0;
    });
}

#[no_mangle]
pub extern "C" fn kriv_fake_random_calls() -> KVal {
    let calls: Vec<i64> = FAKE.with(|cell| cell.borrow().random_calls.clone());
    int_list(&calls)
}
