//! World capability ABI. Real providers serve `build` and `run`; fake providers serve `test`.
//!
//! The build script compiles this crate twice: without `kriv_fake` (real providers)
//! and with `--cfg kriv_fake` (fake providers only, no real world code).

use crate::construct::{scalars_to_string, str_from_rust};
use crate::value::{
    alloc_list, alloc_map, alloc_struct, k_int, k_null, map_entries, str_ref, struct_fields, KVal,
    K_NULL,
};

#[cfg(kriv_fake)]
use crate::world_fake as imp;
#[cfg(not(kriv_fake))]
use crate::world_real as imp;

#[allow(dead_code)]
pub(crate) const HTTP_REQUEST_TYPE: i32 = 2;
pub(crate) const HTTP_RESPONSE_TYPE: i32 = 3;

/// Kriv string value to a Rust String.
pub(crate) fn k_string(v: KVal) -> String {
    unsafe { scalars_to_string(str_ref(v)) }
}

/// New Kriv list of strings (takes ownership of the fresh strings).
pub(crate) fn str_list(items: &[String]) -> KVal {
    alloc_list(items.iter().map(|s| str_from_rust(s)).collect())
}

/// New Kriv list of ints.
#[allow(dead_code)]
pub(crate) fn int_list(items: &[i64]) -> KVal {
    alloc_list(items.iter().map(|&n| k_int(n)).collect())
}

/// A relative path with `/`: no leading `/`, no `..` segment, no empty segment.
/// `allow_root` permits the empty path (the working folder) for `fs.list`.
pub(crate) fn validate_path(path: &str, allow_root: bool) -> Result<(), String> {
    if path.is_empty() {
        return if allow_root { Ok(()) } else { Err(format!("invalid path {}", path)) };
    }
    if path.starts_with('/') || path.contains('\0') {
        return Err(format!("invalid path {}", path));
    }
    for seg in path.split('/') {
        if seg.is_empty() || seg == ".." {
            return Err(format!("invalid path {}", path));
        }
    }
    Ok(())
}

/// The first ancestor of validated relative path `p` that is a file (for example
/// `a` in `a/b`), if any. Prefixes at `/` are non-empty because `p` is validated.
pub(crate) fn first_file_prefix(p: &str, is_file: impl Fn(&str) -> bool) -> Option<String> {
    for (i, b) in p.bytes().enumerate() {
        if b == b'/' {
            let prefix = &p[..i];
            if is_file(prefix) {
                return Some(prefix.to_string());
            }
        }
    }
    None
}

pub(crate) struct RequestParts {
    pub(crate) method: String,
    pub(crate) url: String,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: Option<String>,
}

/// Read the four fields of an `HttpRequest` struct value.
pub(crate) fn http_request_parts(req: KVal) -> RequestParts {
    unsafe {
        let fields = struct_fields(req);
        let method = k_string(fields[0]);
        let url = k_string(fields[1]);
        let mut headers = Vec::new();
        for (k, v) in map_entries(fields[2]) {
            headers.push((k_string(*k), k_string(*v)));
        }
        let body = if fields[3].tag == K_NULL { None } else { Some(k_string(fields[3])) };
        RequestParts { method, url, headers, body }
    }
}

/// New `HttpRequest` struct value with owned fields.
#[allow(dead_code)]
pub(crate) fn http_request_value(p: &RequestParts) -> KVal {
    let entries: Vec<(KVal, KVal)> = p
        .headers
        .iter()
        .map(|(k, v)| (str_from_rust(k), str_from_rust(v)))
        .collect();
    let body = match &p.body {
        Some(b) => str_from_rust(b),
        None => k_null(),
    };
    alloc_struct(
        HTTP_REQUEST_TYPE,
        vec![str_from_rust(&p.method), str_from_rust(&p.url), alloc_map(entries), body],
    )
}

/// New `HttpResponse` struct value.
pub(crate) fn http_response_value(status: i64, body: &str) -> KVal {
    alloc_struct(HTTP_RESPONSE_TYPE, vec![k_int(status), str_from_rust(body)])
}

// ---------------------------------------------------------------------------
// C ABI: capability namespaces
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn kriv_console_print(text: KVal) {
    imp::console_print(text);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fs_read_text(path: KVal, line: i32) -> KVal {
    imp::fs_read_text(path, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fs_write_text(path: KVal, text: KVal, line: i32) {
    imp::fs_write_text(path, text, line);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fs_exists(path: KVal, line: i32) -> KVal {
    imp::fs_exists(path, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_fs_list(dir: KVal, line: i32) -> KVal {
    imp::fs_list(dir, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_http_request(req: KVal, line: i32) -> KVal {
    imp::http_request(req, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_time_now_ms() -> KVal {
    imp::time_now_ms()
}

#[no_mangle]
pub unsafe extern "C" fn kriv_time_sleep(ms: KVal, line: i32) {
    imp::time_sleep(ms, line);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_random_int(n: KVal, line: i32) -> KVal {
    imp::random_int(n, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_net_connect(host: KVal, port: KVal, line: i32) -> KVal {
    imp::net_connect(host, port, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_tcp_send(tcp: KVal, text: KVal, line: i32) {
    imp::tcp_send(tcp, text, line);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_tcp_recv_line(tcp: KVal, line: i32) -> KVal {
    imp::tcp_recv_line(tcp, line)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_tcp_close(tcp: KVal, line: i32) {
    imp::tcp_close(tcp, line);
}
