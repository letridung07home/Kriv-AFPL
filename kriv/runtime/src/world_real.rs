//! Real world providers for `kriv run` and `kriv build`.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::construct::str_from_rust;
use crate::rng::{os_seed, SplitMix64};
use crate::runtime::fail_at;
use crate::value::{
    alloc_tcp, as_int, k_bool, k_int, k_null, tcp_state, KVal,
};
use crate::world::{
    first_file_prefix, http_request_parts, http_response_value, k_string, str_list, validate_path,
    RequestParts,
};

fn io_fail(detail: String, line: i32) -> ! {
    fail_at(5, format!("io error: {}", detail), line)
}

fn net_fail(detail: String, line: i32) -> ! {
    fail_at(8, format!("network error: {}", detail), line)
}

pub(crate) unsafe fn console_print(text: KVal) {
    let s = k_string(text);
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = writeln!(lock, "{}", s);
    let _ = lock.flush();
}

fn file_prefix(p: &str) -> Option<String> {
    first_file_prefix(p, |prefix| std::path::Path::new(prefix).is_file())
}

pub(crate) unsafe fn fs_read_text(path: KVal, line: i32) -> KVal {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    let path_obj = std::path::Path::new(&p);
    if path_obj.is_dir() {
        io_fail(format!("is a folder {}", p), line);
    }
    if let Some(file) = file_prefix(&p) {
        io_fail(format!("is a file {}", file), line);
    }
    match std::fs::read_to_string(path_obj) {
        Ok(t) => str_from_rust(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => k_null(),
        Err(e) => io_fail(e.to_string(), line),
    }
}

pub(crate) unsafe fn fs_write_text(path: KVal, text: KVal, line: i32) {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    let t = k_string(text);
    let path_obj = std::path::Path::new(&p);
    if let Some(file) = file_prefix(&p) {
        io_fail(format!("is a file {}", file), line);
    }
    if let Some(parent) = path_obj.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            io_fail(format!("no such folder {}", parent.display()), line);
        }
    }
    if path_obj.is_dir() {
        io_fail(format!("is a folder {}", p), line);
    }
    if let Err(e) = std::fs::write(path_obj, t) {
        io_fail(e.to_string(), line);
    }
}

pub(crate) unsafe fn fs_exists(path: KVal, line: i32) -> KVal {
    let p = k_string(path);
    if let Err(detail) = validate_path(&p, false) {
        io_fail(detail, line);
    }
    k_bool(std::path::Path::new(&p).is_file())
}

pub(crate) unsafe fn fs_list(dir: KVal, line: i32) -> KVal {
    let d = k_string(dir);
    if let Err(detail) = validate_path(&d, true) {
        io_fail(detail, line);
    }
    let base = if d.is_empty() { ".".to_string() } else { d.clone() };
    if !d.is_empty() {
        if let Some(file) = file_prefix(&d) {
            io_fail(format!("is a file {}", file), line);
        }
        if std::path::Path::new(&d).is_file() {
            io_fail(format!("is a file {}", d), line);
        }
    }
    let entries = match std::fs::read_dir(&base) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => io_fail(format!("no such folder {}", d), line),
        Err(e) => io_fail(e.to_string(), line),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    str_list(&names)
}

pub(crate) unsafe fn time_now_ms() -> KVal {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    k_int(ms)
}

pub(crate) unsafe fn time_sleep(ms: KVal, line: i32) {
    let n = as_int(ms);
    if n < 0 {
        fail_at(4, "invalid argument to time.sleep: negative duration", line);
    }
    std::thread::sleep(Duration::from_millis(n as u64));
}

thread_local! {
    static REAL_RNG: RefCell<SplitMix64> = RefCell::new(SplitMix64::new(os_seed()));
}

pub(crate) unsafe fn random_int(n: KVal, line: i32) -> KVal {
    let k = as_int(n);
    if k <= 0 {
        fail_at(4, "invalid argument to random.int: n must be positive", line);
    }
    let v = REAL_RNG.with(|r| r.borrow_mut().below(k as u64));
    k_int(v as i64)
}

fn http_fail(detail: String, line: i32) -> ! {
    fail_at(6, format!("http error: {}", detail), line)
}

struct ParsedUrl {
    host: String,
    port: u16,
    host_header: String,
    path: String,
}

fn parse_http_url(url: &str) -> Result<ParsedUrl, String> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("unsupported URL {}", url))?;
    if rest.is_empty() {
        return Err(format!("invalid URL {}", url));
    }
    let (hostport, path) = match rest.find(|c| c == '/' || c == '?' || c == '#') {
        Some(i) => {
            let (hp, tail) = rest.split_at(i);
            let p = if tail.starts_with('/') { tail.to_string() } else { format!("/{}", tail) };
            (hp, p)
        }
        None => (rest, "/".to_string()),
    };
    if hostport.is_empty() {
        return Err(format!("invalid URL {}", url));
    }
    let (host, port) = if let Some(after_bracket) = hostport.strip_prefix('[') {
        let end = after_bracket
            .find(']')
            .ok_or_else(|| format!("invalid URL {}", url))?;
        let h = &after_bracket[..end];
        let tail = &after_bracket[end + 1..];
        let p = if let Some(port_s) = tail.strip_prefix(':') {
            port_s.parse::<u16>().map_err(|_| format!("invalid URL {}", url))?
        } else if tail.is_empty() {
            80
        } else {
            return Err(format!("invalid URL {}", url));
        };
        (h.to_string(), p)
    } else if let Some((h, port_s)) = hostport.rsplit_once(':') {
        let p = port_s.parse::<u16>().map_err(|_| format!("invalid URL {}", url))?;
        (h.to_string(), p)
    } else {
        (hostport.to_string(), 80)
    };
    if host.is_empty() {
        return Err(format!("invalid URL {}", url));
    }
    Ok(ParsedUrl { host, port, host_header: hostport.to_string(), path })
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let line_end = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(|| "bad chunked body".to_string())?;
        let size_line = String::from_utf8_lossy(&data[..line_end]);
        let hex = size_line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(hex, 16).map_err(|_| "bad chunk size".to_string())?;
        data = &data[line_end + 2..];
        if size == 0 {
            return Ok(out);
        }
        if data.len() < size + 2 {
            return Err("truncated chunked body".to_string());
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

fn do_http(method: &str, url: &str, headers: &[(String, String)], body: &Option<String>) -> Result<(i64, String), String> {
    let parsed = parse_http_url(url)?;
    let mut stream = TcpStream::connect((parsed.host.as_str(), parsed.port))
        .map_err(|e| format!("transport error: {}", e))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    let mut head = format!("{} {} HTTP/1.1\r\nHost: {}\r\n", method, parsed.path, parsed.host_header);
    for (k, v) in headers {
        head.push_str(&format!("{}: {}\r\n", k, v));
    }
    if let Some(b) = body {
        head.push_str(&format!("Content-Length: {}\r\n", b.as_bytes().len()));
    }
    head.push_str("Connection: close\r\n\r\n");
    stream
        .write_all(head.as_bytes())
        .and_then(|_| match body {
            Some(b) => stream.write_all(b.as_bytes()),
            None => Ok(()),
        })
        .and_then(|_| stream.flush())
        .map_err(|e| format!("transport error: {}", e))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("transport error: {}", e))?;
    let header_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "invalid response".to_string())?;
    let head_text = String::from_utf8_lossy(&raw[..header_end]).into_owned();
    let mut lines = head_text.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let mut status_parts = status_line.split_whitespace();
    let version = status_parts.next().unwrap_or("");
    if !version.starts_with("HTTP/") {
        return Err("invalid response".to_string());
    }
    let status: i64 = status_parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "invalid response status".to_string())?;
    let mut content_length: Option<usize> = None;
    let mut chunked = false;
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            let lname = name.trim().to_ascii_lowercase();
            let val = value.trim();
            if lname == "content-length" {
                content_length = val.parse().ok();
            } else if lname == "transfer-encoding" && val.to_ascii_lowercase().contains("chunked") {
                chunked = true;
            }
        }
    }
    let rest = &raw[header_end + 4..];
    let body_bytes = if chunked {
        decode_chunked(rest)?
    } else if let Some(n) = content_length {
        rest[..n.min(rest.len())].to_vec()
    } else {
        rest.to_vec()
    };
    Ok((status, String::from_utf8_lossy(&body_bytes).into_owned()))
}

pub(crate) unsafe fn http_request(req: KVal, line: i32) -> KVal {
    let RequestParts { method, url, headers, body } = http_request_parts(req);
    match do_http(&method, &url, &headers, &body) {
        Ok((status, text)) => http_response_value(status, &text),
        Err(detail) => http_fail(detail, line),
    }
}

pub(crate) unsafe fn net_connect(host: KVal, port: KVal, line: i32) -> KVal {
    let h = k_string(host);
    let p = as_int(port);
    if !(0..=65535).contains(&p) {
        fail_at(4, format!("invalid argument to net.connect: port {} out of range", p), line);
    }
    let stream = match TcpStream::connect((h.as_str(), p as u16)) {
        Ok(s) => s,
        Err(e) => net_fail(e.to_string(), line),
    };
    alloc_tcp(BufReader::new(stream))
}

pub(crate) unsafe fn tcp_send(tcp: KVal, text: KVal, line: i32) {
    let t = k_string(text);
    let state = tcp_state(tcp);
    if state.closed {
        net_fail("connection is closed".to_string(), line);
    }
    if let Err(e) = state.reader.get_mut().write_all(t.as_bytes()).and_then(|_| state.reader.get_mut().flush()) {
        net_fail(e.to_string(), line);
    }
}

pub(crate) unsafe fn tcp_recv_line(tcp: KVal, line: i32) -> KVal {
    let state = tcp_state(tcp);
    if state.closed {
        net_fail("connection is closed".to_string(), line);
    }
    let mut buf: Vec<u8> = Vec::new();
    match state.reader.read_until(b'\n', &mut buf) {
        Ok(0) => k_null(),
        Ok(_) => {
            if buf.last() == Some(&b'\n') {
                buf.pop();
            }
            let s = String::from_utf8_lossy(&buf);
            str_from_rust(&s)
        }
        Err(e) => net_fail(e.to_string(), line),
    }
}

pub(crate) unsafe fn tcp_close(tcp: KVal, line: i32) {
    let state = tcp_state(tcp);
    if state.closed {
        return;
    }
    state.closed = true;
    if let Err(e) = state.reader.get_ref().shutdown(std::net::Shutdown::Both) {
        if e.kind() != std::io::ErrorKind::NotConnected {
            net_fail(e.to_string(), line);
        }
    }
}
