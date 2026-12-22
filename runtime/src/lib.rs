//! Kriv runtime library: pure values (strings, lists, maps, structs, unions, JSON),
//! reference counting, equality, and the test/report harness. C ABI.
#![allow(clippy::missing_safety_doc)]

use std::cell::RefCell;
use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};
use std::ptr;

extern "C" {
    fn longjmp(env: *mut c_void, val: c_int) -> !;
    static kriv_program_info: KProgramInfo;
}

pub const K_NULL: i64 = 0;
pub const K_BOOL: i64 = 1;
pub const K_INT: i64 = 2;
pub const K_STR: i64 = 3;
pub const K_LIST: i64 = 4;
pub const K_MAP: i64 = 5;
pub const K_STRUCT: i64 = 6;
pub const K_VARIANT: i64 = 7;

#[repr(C)]
pub struct KTemps {
    pub data: *mut KVal,
    pub len: usize,
    pub cap: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct KVal {
    pub tag: i64,
    pub payload: i64,
}

fn k_null() -> KVal {
    KVal { tag: K_NULL, payload: 0 }
}
fn k_bool(b: bool) -> KVal {
    KVal { tag: K_BOOL, payload: if b { 1 } else { 0 } }
}
fn k_int(i: i64) -> KVal {
    KVal { tag: K_INT, payload: i }
}
fn as_bool(v: KVal) -> bool {
    v.payload != 0
}
fn as_int(v: KVal) -> i64 {
    v.payload
}

#[repr(C)]
pub struct KTypeInfo {
    pub type_id: i32,
    pub kind: i32,
    pub name: *const c_char,
    pub nfields: i32,
    pub fields: *const *const c_char,
    pub nvariants: i32,
    pub variants: *const *const c_char,
    pub variant_payload_kinds: *const i32,
    pub variant_nfields: *const i32,
    pub variant_fields: *const *const *const c_char,
}

#[repr(C)]
pub struct KProgramInfo {
    pub ntypes: i32,
    pub types: *const KTypeInfo,
}

#[repr(C)]
struct KHeader {
    refs: i64,
    kind: i64,
}

#[repr(C)]
struct KStr {
    h: KHeader,
    s: Vec<u32>,
}

#[repr(C)]
struct KList {
    h: KHeader,
    items: Vec<KVal>,
}

#[repr(C)]
struct KMap {
    h: KHeader,
    entries: Vec<(KVal, KVal)>,
}

#[repr(C)]
struct KStruct {
    h: KHeader,
    type_id: i32,
    fields: Vec<KVal>,
}

#[repr(C)]
struct KVariant {
    h: KHeader,
    type_id: i32,
    variant: i32,
    fields: Vec<KVal>,
}

fn header(tag: i64, v: KVal) -> *mut KHeader {
    let _ = tag;
    v.payload as *mut KHeader
}

fn alloc_str(scalars: Vec<u32>) -> KVal {
    let b = Box::new(KStr { h: KHeader { refs: 1, kind: K_STR }, s: scalars });
    KVal { tag: K_STR, payload: Box::into_raw(b) as i64 }
}

fn alloc_list(items: Vec<KVal>) -> KVal {
    let b = Box::new(KList { h: KHeader { refs: 1, kind: K_LIST }, items });
    KVal { tag: K_LIST, payload: Box::into_raw(b) as i64 }
}

fn alloc_map(entries: Vec<(KVal, KVal)>) -> KVal {
    let b = Box::new(KMap { h: KHeader { refs: 1, kind: K_MAP }, entries });
    KVal { tag: K_MAP, payload: Box::into_raw(b) as i64 }
}

fn alloc_struct(type_id: i32, fields: Vec<KVal>) -> KVal {
    let b = Box::new(KStruct { h: KHeader { refs: 1, kind: K_STRUCT }, type_id, fields });
    KVal { tag: K_STRUCT, payload: Box::into_raw(b) as i64 }
}

fn alloc_variant(type_id: i32, variant: i32, fields: Vec<KVal>) -> KVal {
    let b = Box::new(KVariant {
        h: KHeader { refs: 1, kind: K_VARIANT },
        type_id,
        variant,
        fields,
    });
    KVal { tag: K_VARIANT, payload: Box::into_raw(b) as i64 }
}

unsafe fn str_ref<'a>(v: KVal) -> &'a [u32] {
    &(*(v.payload as *const KStr)).s
}
unsafe fn list_ref<'a>(v: KVal) -> &'a mut KList {
    &mut *(v.payload as *mut KList)
}
unsafe fn map_ref<'a>(v: KVal) -> &'a mut KMap {
    &mut *(v.payload as *mut KMap)
}
unsafe fn struct_ref<'a>(v: KVal) -> &'a mut KStruct {
    &mut *(v.payload as *mut KStruct)
}
unsafe fn variant_ref<'a>(v: KVal) -> &'a mut KVariant {
    &mut *(v.payload as *mut KVariant)
}

fn kind_of(v: KVal) -> i64 {
    v.tag
}

unsafe fn release(v: KVal) {
    let k = kind_of(v);
    if k == K_NULL || k == K_BOOL || k == K_INT {
        return;
    }
    let h = header(k, v);
    (*h).refs -= 1;
    if (*h).refs > 0 {
        return;
    }
    match k {
        K_STR => {
            drop(Box::from_raw(v.payload as *mut KStr));
        }
        K_LIST => {
            let mut b = Box::from_raw(v.payload as *mut KList);
            let items = std::mem::take(&mut (*b).items);
            for it in items {
                release(it);
            }
            drop(b);
        }
        K_MAP => {
            let mut b = Box::from_raw(v.payload as *mut KMap);
            let entries = std::mem::take(&mut (*b).entries);
            for (kk, vv) in entries {
                release(kk);
                release(vv);
            }
            drop(b);
        }
        K_STRUCT => {
            let mut b = Box::from_raw(v.payload as *mut KStruct);
            let fields = std::mem::take(&mut (*b).fields);
            for f in fields {
                release(f);
            }
            drop(b);
        }
        K_VARIANT => {
            let mut b = Box::from_raw(v.payload as *mut KVariant);
            let fields = std::mem::take(&mut (*b).fields);
            for f in fields {
                release(f);
            }
            drop(b);
        }
        _ => {}
    }
}

fn retain(v: KVal) -> KVal {
    let k = kind_of(v);
    if k == K_NULL || k == K_BOOL || k == K_INT {
        return v;
    }
    unsafe {
        let h = header(k, v);
        (*h).refs += 1;
    }
    v
}

#[no_mangle]
pub extern "C" fn kriv_retain(v: KVal) -> KVal {
    retain(v)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_release(v: KVal) {
    release(v)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_keep(t: *mut KTemps, v: KVal) -> KVal {
    let k = kind_of(v);
    if k == K_NULL || k == K_BOOL || k == K_INT {
        return v;
    }
    let t = &mut *t;
    if t.len == t.cap {
        let new_cap = if t.cap == 0 { 16 } else { t.cap * 2 };
        let old_len = t.len;
        let mut new_buf: Vec<KVal> = Vec::with_capacity(new_cap);
        if old_len > 0 {
            new_buf.extend_from_slice(std::slice::from_raw_parts(t.data, old_len));
            drop(Vec::from_raw_parts(t.data, 0, t.cap));
        }
        t.data = new_buf.as_mut_ptr();
        t.len = old_len;
        t.cap = new_cap;
        std::mem::forget(new_buf);
    }
    ptr::write(t.data.add(t.len), v);
    t.len += 1;
    v
}

#[no_mangle]
pub unsafe extern "C" fn kriv_temps_release(t: *mut KTemps) {
    let t = &mut *t;
    if t.len > 0 {
        let vals = std::slice::from_raw_parts(t.data, t.len);
        for v in vals {
            release(*v);
        }
    }
    if !t.data.is_null() {
        drop(Vec::from_raw_parts(t.data, t.len, t.cap));
    }
    t.data = ptr::null_mut();
    t.len = 0;
    t.cap = 0;
}

// ---------------------------------------------------------------------------
// Failure state
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
struct Failure {
    code: i32,
    message: String,
    line: i32,
    stack: Vec<String>,
    expected: Option<String>,
    actual: Option<String>,
    path: Option<String>,
    detail: Option<String>,
}

struct Handler {
    jb: usize,
    frames: usize,
}

#[derive(Clone, Debug, PartialEq)]
struct TestResult {
    status: &'static str, // "pass" or "fail"
    code: String,
    message: String,
    line: i32,
    expected: Option<String>,
    actual: Option<String>,
    path: Option<String>,
    detail: Option<String>,
}

#[derive(Clone)]
struct TestMeta {
    name: String,
    file: String,
    line: i32,
}

struct Runtime {
    frames: Vec<String>,
    handlers: Vec<Handler>,
    last_err: Option<Failure>,
    current_line: i32,
    meta: Option<TestMeta>,
    results: Vec<TestResult>, // pass0 then pass1
    test_count: i32,
    prepared: Option<(i32, i32)>,
}

thread_local! {
    static RT: RefCell<Runtime> = RefCell::new(Runtime {
        frames: Vec::new(),
        handlers: Vec::new(),
        last_err: None,
        current_line: 0,
        meta: None,
        results: Vec::new(),
        test_count: 0,
        prepared: None,
    });
}

fn raise(f: Failure) -> ! {
    let jb: Option<usize> = RT.with(|rt| {
        let mut r = rt.borrow_mut();
        r.last_err = Some(f);
        r.handlers.last().map(|h| h.jb)
    });
    match jb {
        Some(p) => unsafe { longjmp(p as *mut c_void, 1) },
        None => {
            let text = RT.with(|rt| {
                let r = rt.borrow();
                r.last_err.as_ref().map(format_failure)
            });
            if let Some(t) = text {
                eprintln!("{}", t);
            }
            std::process::exit(1);
        }
    }
}

fn code_name(code: i32) -> String {
    if code >= 1000 {
        format!("KRV-T{:03}", code - 1000)
    } else {
        format!("KRV-R{:03}", code)
    }
}

fn format_failure(f: &Failure) -> String {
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

fn fail_at(code: i32, msg: impl Into<String>, line: i32) -> ! {
    let stack = RT.with(|rt| rt.borrow().frames.clone());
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
pub extern "C" fn kriv_set_line(line: i32) {
    RT.with(|rt| rt.borrow_mut().current_line = line);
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
pub extern "C" fn kriv_fail_at(code: i32, msg: *const c_char, line: i32) -> ! {
    let m = unsafe { CStr::from_ptr(msg) }.to_string_lossy().into_owned();
    fail_at(code, m, line);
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

// ---------------------------------------------------------------------------
// Constructors
// ---------------------------------------------------------------------------

fn str_from_rust(s: &str) -> KVal {
    alloc_str(s.chars().map(|c| c as u32).collect())
}

fn scalars_to_string(s: &[u32]) -> String {
    s.iter().filter_map(|&c| char::from_u32(c)).collect()
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_lit(utf8: *const c_char) -> KVal {
    let s = CStr::from_ptr(utf8).to_string_lossy().into_owned();
    str_from_rust(&s)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_new(n: i64, items: *const KVal) -> KVal {
    let mut out = Vec::with_capacity(n.max(0) as usize);
    if n > 0 {
        for i in 0..n as usize {
            let v = *items.add(i);
            out.push(retain(v));
        }
    }
    alloc_list(out)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_new(n: i64, keys: *const KVal, vals: *const KVal) -> KVal {
    let mut entries: Vec<(KVal, KVal)> = Vec::with_capacity(n.max(0) as usize);
    for i in 0..n.max(0) as usize {
        let k = *keys.add(i);
        let v = *vals.add(i);
        let mut found = None;
        for (idx, (ek, _)) in entries.iter().enumerate() {
            if str_ref(*ek) == str_ref(k) {
                found = Some(idx);
                break;
            }
        }
        if let Some(idx) = found {
            release(entries[idx].1);
            entries[idx].1 = retain(v);
        } else {
            entries.push((retain(k), retain(v)));
        }
    }
    alloc_map(entries)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_struct_new(type_id: i32, n: i64, fields: *const KVal) -> KVal {
    let mut out = Vec::with_capacity(n.max(0) as usize);
    for i in 0..n.max(0) as usize {
        out.push(retain(*fields.add(i)));
    }
    alloc_struct(type_id, out)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_variant_new(
    type_id: i32,
    variant: i32,
    n: i64,
    fields: *const KVal,
) -> KVal {
    let mut out = Vec::with_capacity(n.max(0) as usize);
    for i in 0..n.max(0) as usize {
        out.push(retain(*fields.add(i)));
    }
    alloc_variant(type_id, variant, out)
}

// ---------------------------------------------------------------------------
// Int helpers
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn kriv_int_add(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).wrapping_add(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_int_sub(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).wrapping_sub(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_int_mul(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).wrapping_mul(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_int_neg(a: KVal) -> KVal {
    k_int(as_int(a).wrapping_neg())
}
#[no_mangle]
pub extern "C" fn kriv_int_div(a: KVal, b: KVal, line: i32) -> KVal {
    let x = as_int(a);
    let y = as_int(b);
    if y == 0 {
        fail_at(2, "division by zero", line);
    }
    if x == i64::MIN && y == -1 {
        return k_int(i64::MIN);
    }
    k_int(x / y)
}
#[no_mangle]
pub extern "C" fn kriv_int_mod(a: KVal, b: KVal, line: i32) -> KVal {
    let x = as_int(a);
    let y = as_int(b);
    if y == 0 {
        fail_at(2, "division by zero", line);
    }
    if x == i64::MIN && y == -1 {
        return k_int(0);
    }
    k_int(x % y)
}
#[no_mangle]
pub extern "C" fn kriv_min(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).min(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_max(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).max(as_int(b)))
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_cmp(a: KVal, b: KVal) -> KVal {
    k_int(match str_ref(a).cmp(str_ref(b)) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    })
}

// ---------------------------------------------------------------------------
// Strings
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn kriv_str_concat(a: KVal, b: KVal) -> KVal {
    let mut v = Vec::with_capacity(str_ref(a).len() + str_ref(b).len());
    v.extend_from_slice(str_ref(a));
    v.extend_from_slice(str_ref(b));
    alloc_str(v)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_index(s: KVal, i: KVal, line: i32) -> KVal {
    let sc = str_ref(s);
    let idx = as_int(i);
    if idx < 0 || idx as usize >= sc.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, sc.len()), line);
    }
    alloc_str(vec![sc[idx as usize]])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_slice(s: KVal, a: KVal, b: KVal, line: i32) -> KVal {
    let sc = str_ref(s);
    let start = as_int(a);
    let end = as_int(b);
    if start < 0 || end < start || end as usize > sc.len() {
        fail_at(3, format!("index out of range: slice {}..{}", start, end), line);
    }
    alloc_str(sc[start as usize..end as usize].to_vec())
}

fn find_sub(hay: &[u32], needle: &[u32]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    if needle.len() > hay.len() {
        return None;
    }
    for i in 0..=(hay.len() - needle.len()) {
        if &hay[i..i + needle.len()] == needle {
            return Some(i);
        }
    }
    None
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_contains(s: KVal, sub: KVal) -> KVal {
    k_bool(find_sub(str_ref(s), str_ref(sub)).is_some())
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_starts_with(s: KVal, pre: KVal) -> KVal {
    let a = str_ref(s);
    let b = str_ref(pre);
    k_bool(a.len() >= b.len() && &a[..b.len()] == b)
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_ends_with(s: KVal, suf: KVal) -> KVal {
    let a = str_ref(s);
    let b = str_ref(suf);
    k_bool(a.len() >= b.len() && &a[a.len() - b.len()..] == b)
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_index_of(s: KVal, sub: KVal) -> KVal {
    match find_sub(str_ref(s), str_ref(sub)) {
        Some(i) => k_int(i as i64),
        None => k_int(-1),
    }
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_split(s: KVal, sep: KVal, line: i32) -> KVal {
    let sc = str_ref(s);
    let sp = str_ref(sep);
    if sp.is_empty() {
        fail_at(4, "invalid argument to split: empty separator", line);
    }
    let mut parts: Vec<KVal> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i + sp.len() <= sc.len() {
        if &sc[i..i + sp.len()] == sp {
            parts.push(alloc_str(sc[start..i].to_vec()));
            i += sp.len();
            start = i;
        } else {
            i += 1;
        }
    }
    parts.push(alloc_str(sc[start..].to_vec()));
    alloc_list(parts)
}
fn is_space(c: u32) -> bool {
    char::from_u32(c).map(|ch| ch.is_whitespace()).unwrap_or(false)
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_trim(s: KVal) -> KVal {
    let sc = str_ref(s);
    let mut a = 0usize;
    let mut b = sc.len();
    while a < b && is_space(sc[a]) {
        a += 1;
    }
    while b > a && is_space(sc[b - 1]) {
        b -= 1;
    }
    alloc_str(sc[a..b].to_vec())
}
fn simple_case(ch: char, lower: bool) -> char {
    if lower {
        // U+0130 has the simple lowercase mapping 'i'; the full mapping adds a combining dot.
        if ch == '\u{0130}' {
            return 'i';
        }
        ch.to_lowercase().next().unwrap_or(ch)
    } else {
        // U+00DF sharp s has the simple uppercase mapping U+1E9E; the full mapping is "SS".
        if ch == '\u{00DF}' {
            return '\u{1E9E}';
        }
        let mut full = ch.to_uppercase();
        let first = full.next().unwrap_or(ch);
        if full.next().is_some() {
            ch
        } else {
            first
        }
    }
}
fn map_case(sc: &[u32], lower: bool) -> KVal {
    let mut out = Vec::with_capacity(sc.len());
    for &c in sc {
        let mapped = char::from_u32(c).map(|ch| simple_case(ch, lower));
        out.push(mapped.map(|m| m as u32).unwrap_or(c));
    }
    alloc_str(out)
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_to_lower(s: KVal) -> KVal {
    map_case(str_ref(s), true)
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_to_upper(s: KVal) -> KVal {
    map_case(str_ref(s), false)
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_len(s: KVal) -> KVal {
    k_int(str_ref(s).len() as i64)
}
#[no_mangle]
pub extern "C" fn kriv_str_from_int(n: KVal) -> KVal {
    str_from_rust(&as_int(n).to_string())
}
#[no_mangle]
pub unsafe extern "C" fn kriv_str_parse_int(s: KVal) -> KVal {
    let sc = str_ref(s);
    let mut st = String::new();
    for &c in sc {
        if c > 127 {
            return k_null();
        }
        st.push(c as u8 as char);
    }
    let bytes = st.as_bytes();
    if bytes.is_empty() {
        return k_null();
    }
    let mut i = 0;
    if bytes[0] == b'-' {
        i = 1;
    }
    if i >= bytes.len() {
        return k_null();
    }
    for &b in &bytes[i..] {
        if !b.is_ascii_digit() {
            return k_null();
        }
    }
    match st.parse::<i64>() {
        Ok(n) => k_int(n),
        Err(_) => k_null(),
    }
}

// ---------------------------------------------------------------------------
// Lists
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn kriv_list_len(l: KVal) -> KVal {
    k_int(list_ref(l).items.len() as i64)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_get(l: KVal, i: KVal, line: i32) -> KVal {
    let list = list_ref(l);
    let idx = as_int(i);
    if idx < 0 || idx as usize >= list.items.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, list.items.len()), line);
    }
    retain(list.items[idx as usize])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_set(l: KVal, i: KVal, v: KVal, line: i32) {
    let list = list_ref(l);
    let idx = as_int(i);
    if idx < 0 || idx as usize >= list.items.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, list.items.len()), line);
    }
    let old = list.items[idx as usize];
    list.items[idx as usize] = retain(v);
    release(old);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_push(l: KVal, v: KVal) {
    list_ref(l).items.push(retain(v));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_pop(l: KVal, line: i32) -> KVal {
    let list = list_ref(l);
    match list.items.pop() {
        Some(v) => v,
        None => fail_at(3, "index out of range: pop on empty list", line),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_insert(l: KVal, i: KVal, v: KVal, line: i32) {
    let list = list_ref(l);
    let idx = as_int(i);
    if idx < 0 || idx as usize > list.items.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, list.items.len()), line);
    }
    list.items.insert(idx as usize, retain(v));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_remove(l: KVal, i: KVal, line: i32) -> KVal {
    let list = list_ref(l);
    let idx = as_int(i);
    if idx < 0 || idx as usize >= list.items.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, list.items.len()), line);
    }
    list.items.remove(idx as usize)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_sort_int(l: KVal) {
    list_ref(l).items.sort_by(|a, b| as_int(*a).cmp(&as_int(*b)));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_sort_str(l: KVal) {
    list_ref(l).items.sort_by(|a, b| str_ref(*a).cmp(str_ref(*b)));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_join(l: KVal, sep: KVal) -> KVal {
    let list = list_ref(l);
    let sp = str_ref(sep);
    let mut out: Vec<u32> = Vec::new();
    for (i, item) in list.items.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(sp);
        }
        out.extend_from_slice(str_ref(*item));
    }
    alloc_str(out)
}

// ---------------------------------------------------------------------------
// Maps
// ---------------------------------------------------------------------------

fn map_find(m: &KMap, key: &[u32]) -> Option<usize> {
    unsafe {
        for (i, (k, _)) in m.entries.iter().enumerate() {
            if str_ref(*k) == key {
                return Some(i);
            }
        }
    }
    None
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_len(m: KVal) -> KVal {
    k_int(map_ref(m).entries.len() as i64)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_get(m: KVal, k: KVal) -> KVal {
    let map = map_ref(m);
    match map_find(map, str_ref(k)) {
        Some(i) => retain(map.entries[i].1),
        None => k_null(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_set(m: KVal, k: KVal, v: KVal) {
    let map = map_ref(m);
    match map_find(map, str_ref(k)) {
        Some(i) => {
            let old = map.entries[i].1;
            map.entries[i].1 = retain(v);
            release(old);
        }
        None => {
            map.entries.push((retain(k), retain(v)));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_has(m: KVal, k: KVal) -> KVal {
    k_bool(map_find(map_ref(m), str_ref(k)).is_some())
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_remove(m: KVal, k: KVal) -> KVal {
    let map = map_ref(m);
    match map_find(map, str_ref(k)) {
        Some(i) => {
            let (kk, vv) = map.entries.remove(i);
            release(kk);
            release(vv);
            k_bool(true)
        }
        None => k_bool(false),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_keys(m: KVal) -> KVal {
    let map = map_ref(m);
    let items: Vec<KVal> = map.entries.iter().map(|(k, _)| retain(*k)).collect();
    alloc_list(items)
}

// ---------------------------------------------------------------------------
// Structs and unions
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn kriv_struct_get(s: KVal, idx: i32) -> KVal {
    retain(struct_ref(s).fields[idx as usize])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_struct_set(s: KVal, idx: i32, v: KVal) {
    let st = struct_ref(s);
    let old = st.fields[idx as usize];
    st.fields[idx as usize] = retain(v);
    release(old);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_variant_get(v: KVal, idx: i32) -> KVal {
    retain(variant_ref(v).fields[idx as usize])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_variant_tag(v: KVal) -> i32 {
    variant_ref(v).variant
}

// ---------------------------------------------------------------------------
// Equality
// ---------------------------------------------------------------------------

unsafe fn str_eq(a: KVal, b: KVal) -> bool {
    if a.tag != K_STR || b.tag != K_STR {
        return false;
    }
    str_ref(a) == str_ref(b)
}

unsafe fn eq_val(a: KVal, b: KVal, visiting: &mut Vec<(i64, i64)>, line: i32) -> bool {
    if a.tag != b.tag {
        return false;
    }
    match a.tag {
        K_NULL => true,
        K_BOOL | K_INT => a.payload == b.payload,
        K_STR => str_ref(a) == str_ref(b),
        K_LIST => {
            let pair = (a.payload, b.payload);
            if visiting.contains(&pair) {
                fail_at(9, "cyclic value in equality", line);
            }
            visiting.push(pair);
            let la = list_ref(a);
            let lb = list_ref(b);
            let mut ok = la.items.len() == lb.items.len();
            if ok {
                for i in 0..la.items.len() {
                    if !eq_val(la.items[i], lb.items[i], visiting, line) {
                        ok = false;
                        break;
                    }
                }
            }
            visiting.pop();
            ok
        }
        K_MAP => {
            let pair = (a.payload, b.payload);
            if visiting.contains(&pair) {
                fail_at(9, "cyclic value in equality", line);
            }
            visiting.push(pair);
            let ma = map_ref(a);
            let mb = map_ref(b);
            let mut ok = ma.entries.len() == mb.entries.len();
            if ok {
                for (ka, va) in ma.entries.iter() {
                    match map_find(mb, str_ref(*ka)) {
                        Some(i) => {
                            if !eq_val(*va, mb.entries[i].1, visiting, line) {
                                ok = false;
                                break;
                            }
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
            }
            visiting.pop();
            ok
        }
        K_STRUCT => {
            let pair = (a.payload, b.payload);
            if visiting.contains(&pair) {
                fail_at(9, "cyclic value in equality", line);
            }
            visiting.push(pair);
            let sa = struct_ref(a);
            let sb = struct_ref(b);
            let mut ok = sa.type_id == sb.type_id && sa.fields.len() == sb.fields.len();
            if ok {
                for i in 0..sa.fields.len() {
                    if !eq_val(sa.fields[i], sb.fields[i], visiting, line) {
                        ok = false;
                        break;
                    }
                }
            }
            visiting.pop();
            ok
        }
        K_VARIANT => {
            let pair = (a.payload, b.payload);
            if visiting.contains(&pair) {
                fail_at(9, "cyclic value in equality", line);
            }
            visiting.push(pair);
            let va = variant_ref(a);
            let vb = variant_ref(b);
            let mut ok = va.type_id == vb.type_id
                && va.variant == vb.variant
                && va.fields.len() == vb.fields.len();
            if ok {
                for i in 0..va.fields.len() {
                    if !eq_val(va.fields[i], vb.fields[i], visiting, line) {
                        ok = false;
                        break;
                    }
                }
            }
            visiting.pop();
            ok
        }
        _ => false,
    }
}

#[no_mangle]
pub extern "C" fn kriv_equal(a: KVal, b: KVal, line: i32) -> KVal {
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    unsafe { k_bool(eq_val(a, b, &mut visiting, line)) }
}

unsafe fn eq_quiet(a: KVal, b: KVal) -> bool {
    // Used for path computation after equality already failed; no cycles expected here.
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    eq_val(a, b, &mut visiting, 0)
}

// ---------------------------------------------------------------------------
// Rendering and diff paths
// ---------------------------------------------------------------------------

fn desc(type_id: i32) -> Option<&'static KTypeInfo> {
    unsafe {
        let n = kriv_program_info.ntypes;
        let types = kriv_program_info.types;
        if types.is_null() {
            return None;
        }
        for i in 0..n as usize {
            let t = &*types.add(i);
            if t.type_id == type_id {
                return Some(t);
            }
        }
        None
    }
}

unsafe fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    CStr::from_ptr(p).to_string_lossy().into_owned()
}

fn render_string_escaped(sc: &[u32]) -> String {
    let mut out = String::from("\"");
    for &c in sc {
        match char::from_u32(c) {
            Some('"') => out.push_str("\\\""),
            Some('\\') => out.push_str("\\\\"),
            Some('\n') => out.push_str("\\n"),
            Some('\t') => out.push_str("\\t"),
            Some('\r') => out.push_str("\\r"),
            Some(ch) if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            Some(ch) => out.push(ch),
            None => out.push_str(&format!("\\u{{{:x}}}", c)),
        }
    }
    out.push('"');
    out
}

fn render(v: KVal) -> String {
    unsafe {
        match v.tag {
            K_NULL => "null".to_string(),
            K_BOOL => if as_bool(v) { "true" } else { "false" }.to_string(),
            K_INT => as_int(v).to_string(),
            K_STR => render_string_escaped(str_ref(v)),
            K_LIST => {
                let list = list_ref(v);
                let parts: Vec<String> = list.items.iter().map(|it| render(*it)).collect();
                format!("[{}]", parts.join(", "))
            }
            K_MAP => {
                let map = map_ref(v);
                let parts: Vec<String> = map
                    .entries
                    .iter()
                    .map(|(k, val)| format!("{}: {}", render(*k), render(*val)))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
            K_STRUCT => {
                let st = struct_ref(v);
                let d = desc(st.type_id);
                let mut parts = Vec::new();
                for (i, f) in st.fields.iter().enumerate() {
                    let name = d
                        .map(|d| {
                            if i < d.nfields as usize {
                                cstr(*d.fields.add(i))
                            } else {
                                i.to_string()
                            }
                        })
                        .unwrap_or_else(|| i.to_string());
                    parts.push(format!("{}: {}", name, render(*f)));
                }
                let tname = d.map(|d| cstr(d.name)).unwrap_or_else(|| "?".to_string());
                format!("{} {{ {} }}", tname, parts.join(", "))
            }
            K_VARIANT => {
                let vr = variant_ref(v);
                let d = desc(vr.type_id);
                let tname = d.map(|d| cstr(d.name)).unwrap_or_else(|| "?".to_string());
                let vname = d
                    .map(|d| {
                        if vr.variant < d.nvariants {
                            cstr(*d.variants.add(vr.variant as usize))
                        } else {
                            vr.variant.to_string()
                        }
                    })
                    .unwrap_or_else(|| vr.variant.to_string());
                if vr.fields.is_empty() {
                    format!("{}.{}", tname, vname)
                } else {
                    let kind = d
                        .map(|d| *d.variant_payload_kinds.add(vr.variant as usize))
                        .unwrap_or(1);
                    if kind == 2 {
                        let names = d.map(|d| *d.variant_fields.add(vr.variant as usize));
                        let mut parts = Vec::new();
                        for (i, f) in vr.fields.iter().enumerate() {
                            let fname = names
                                .map(|arr| {
                                    if !arr.is_null() && i < *d.unwrap().variant_nfields.add(vr.variant as usize) as usize {
                                        cstr(*arr.add(i))
                                    } else {
                                        i.to_string()
                                    }
                                })
                                .unwrap_or_else(|| i.to_string());
                            parts.push(format!("{}: {}", fname, render(*f)));
                        }
                        format!("{}.{} {{ {} }}", tname, vname, parts.join(", "))
                    } else {
                        let parts: Vec<String> = vr.fields.iter().map(|f| render(*f)).collect();
                        format!("{}.{}({})", tname, vname, parts.join(", "))
                    }
                }
            }
            _ => "?".to_string(),
        }
    }
}

fn diff_path(a: KVal, b: KVal) -> String {
    unsafe {
        if a.tag != b.tag {
            return String::new();
        }
        match a.tag {
            K_NULL | K_BOOL | K_INT => String::new(),
            K_STR => {
                let sa = str_ref(a);
                let sb = str_ref(b);
                let n = sa.len().min(sb.len());
                for i in 0..n {
                    if sa[i] != sb[i] {
                        return format!("index {}", i);
                    }
                }
                if sa.len() != sb.len() {
                    return format!("index {}", n);
                }
                String::new()
            }
            K_LIST => {
                let la = list_ref(a);
                let lb = list_ref(b);
                let n = la.items.len().min(lb.items.len());
                for i in 0..n {
                    if !eq_quiet(la.items[i], lb.items[i]) {
                        let sub = diff_path(la.items[i], lb.items[i]);
                        return format!("[{}]{}", i, sub);
                    }
                }
                format!("[{}]", n)
            }
            K_MAP => {
                let ma = map_ref(a);
                let mb = map_ref(b);
                for (ka, va) in ma.entries.iter() {
                    match map_find(mb, str_ref(*ka)) {
                        Some(i) => {
                            if !eq_quiet(*va, mb.entries[i].1) {
                                let sub = diff_path(*va, mb.entries[i].1);
                                return format!("{{{}}}{}", render(*ka), sub);
                            }
                        }
                        None => return format!("{{{}}}", render(*ka)),
                    }
                }
                for (kb, _) in mb.entries.iter() {
                    if map_find(ma, str_ref(*kb)).is_none() {
                        return format!("{{{}}}", render(*kb));
                    }
                }
                String::new()
            }
            K_STRUCT => {
                let sa = struct_ref(a);
                let sb = struct_ref(b);
                let d = desc(sa.type_id);
                let n = sa.fields.len().min(sb.fields.len());
                for i in 0..n {
                    if !eq_quiet(sa.fields[i], sb.fields[i]) {
                        let name = d
                            .map(|d| {
                                if i < d.nfields as usize {
                                    cstr(*d.fields.add(i))
                                } else {
                                    i.to_string()
                                }
                            })
                            .unwrap_or_else(|| i.to_string());
                        let sub = diff_path(sa.fields[i], sb.fields[i]);
                        return format!(".{}{}", name, sub);
                    }
                }
                String::new()
            }
            K_VARIANT => {
                let va = variant_ref(a);
                let vb = variant_ref(b);
                if va.variant != vb.variant {
                    return String::new();
                }
                let d = desc(va.type_id);
                let kind = d
                    .map(|d| *d.variant_payload_kinds.add(va.variant as usize))
                    .unwrap_or(1);
                let n = va.fields.len().min(vb.fields.len());
                for i in 0..n {
                    if !eq_quiet(va.fields[i], vb.fields[i]) {
                        let sub = diff_path(va.fields[i], vb.fields[i]);
                        if va.type_id == 1 {
                            // Json is a built-in union: its single payload is an implementation detail.
                            return sub;
                        }
                        if kind == 2 {
                            let name = d
                                .map(|d| {
                                    let ptrs = *d.variant_fields.add(va.variant as usize);
                                    if !ptrs.is_null() {
                                        cstr(*ptrs.add(i))
                                    } else {
                                        i.to_string()
                                    }
                                })
                                .unwrap_or_else(|| i.to_string());
                            return format!(".{}{}", name, sub);
                        } else {
                            return format!("[{}]{}", i, sub);
                        }
                    }
                }
                String::new()
            }
            _ => String::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// JSON
// ---------------------------------------------------------------------------

const JSON_TYPE: i32 = 1;

fn json_null() -> KVal {
    alloc_variant(JSON_TYPE, 0, Vec::new())
}
fn json_bool(b: bool) -> KVal {
    alloc_variant(JSON_TYPE, 1, vec![k_bool(b)])
}
fn json_int(i: i64) -> KVal {
    alloc_variant(JSON_TYPE, 2, vec![k_int(i)])
}
fn json_str(s: Vec<u32>) -> KVal {
    let sv = alloc_str(s);
    alloc_variant(JSON_TYPE, 3, vec![sv])
}
fn json_arr(items: Vec<KVal>) -> KVal {
    let lv = alloc_list(items);
    alloc_variant(JSON_TYPE, 4, vec![lv])
}
fn json_obj(entries: Vec<(KVal, KVal)>) -> KVal {
    let mv = alloc_map(entries);
    alloc_variant(JSON_TYPE, 5, vec![mv])
}

struct JsonParser<'a> {
    s: &'a [u32],
    i: usize,
}

impl<'a> JsonParser<'a> {
    fn peek(&self) -> Option<u32> {
        self.s.get(self.i).copied()
    }
    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c == 0x20 || c == 0x09 || c == 0x0a || c == 0x0d {
                self.i += 1;
            } else {
                break;
            }
        }
    }
    fn advance(&mut self) -> Option<u32> {
        let c = self.peek()?;
        self.i += 1;
        Some(c)
    }
    fn eat(&mut self, c: u32) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn parse_value(&mut self, depth: usize) -> Option<KVal> {
        if depth > 512 {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            0x6e => self.parse_null_lit(),
            0x74 | 0x66 => self.parse_bool_lit(),
            0x22 => {
                let st = self.parse_string()?;
                Some(json_str(st))
            }
            0x5b => self.parse_array(depth),
            0x7b => self.parse_object(depth),
            0x2d | 0x30..=0x39 => self.parse_number(),
            _ => None,
        }
    }
    fn parse_null_lit(&mut self) -> Option<KVal> {
        for c in "null".chars() {
            if !self.eat(c as u32) {
                return None;
            }
        }
        Some(json_null())
    }
    fn parse_bool_lit(&mut self) -> Option<KVal> {
        let first = self.peek()?;
        if first == 't' as u32 {
            for c in "true".chars() {
                if !self.eat(c as u32) {
                    return None;
                }
            }
            Some(json_bool(true))
        } else {
            for c in "false".chars() {
                if !self.eat(c as u32) {
                    return None;
                }
            }
            Some(json_bool(false))
        }
    }
    fn parse_hex4(&mut self) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..4 {
            let c = self.advance()?;
            let d = match c {
                0x30..=0x39 => c - 0x30,
                0x41..=0x46 => c - 0x41 + 10,
                0x61..=0x66 => c - 0x61 + 10,
                _ => return None,
            };
            v = v * 16 + d;
        }
        Some(v)
    }
    fn parse_string(&mut self) -> Option<Vec<u32>> {
        if !self.eat('"' as u32) {
            return None;
        }
        let mut out: Vec<u32> = Vec::new();
        loop {
            let c = self.advance()?;
            match c {
                0x22 => return Some(out),
                0x5c => {
                    let e = self.advance()?;
                    match e {
                        0x22 => out.push(0x22),
                        0x5c => out.push(0x5c),
                        0x2f => out.push(0x2f),
                        0x62 => out.push(0x08),
                        0x66 => out.push(0x0c),
                        0x6e => out.push(0x0a),
                        0x72 => out.push(0x0d),
                        0x74 => out.push(0x09),
                        0x75 => {
                            let cp = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&cp) {
                                if !self.eat(0x5c) || !self.eat(0x75) {
                                    return None;
                                }
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return None;
                                }
                                let full = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                out.push(full);
                            } else if (0xDC00..=0xDFFF).contains(&cp) {
                                return None;
                            } else {
                                out.push(cp);
                            }
                        }
                        _ => return None,
                    }
                }
                c if c < 0x20 => return None,
                c => out.push(c),
            }
        }
    }
    fn parse_number(&mut self) -> Option<KVal> {
        let start = self.i;
        self.eat('-' as u32);
        match self.peek()? {
            0x30 => {
                self.i += 1;
                if let Some(c) = self.peek() {
                    if (0x30..=0x39).contains(&c) {
                        return None;
                    }
                }
            }
            0x31..=0x39 => {
                while let Some(c) = self.peek() {
                    if (0x30..=0x39).contains(&c) {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
            }
            _ => return None,
        }
        let mut is_int = true;
        if self.peek() == Some('.' as u32) {
            is_int = false;
            self.i += 1;
            let mut digits = 0;
            while let Some(c) = self.peek() {
                if (0x30..=0x39).contains(&c) {
                    self.i += 1;
                    digits += 1;
                } else {
                    break;
                }
            }
            if digits == 0 {
                return None;
            }
        }
        if matches!(self.peek(), Some(c) if c == 'e' as u32 || c == 'E' as u32) {
            is_int = false;
            self.i += 1;
            if matches!(self.peek(), Some(c) if c == '+' as u32 || c == '-' as u32) {
                self.i += 1;
            }
            let mut digits = 0;
            while let Some(c) = self.peek() {
                if (0x30..=0x39).contains(&c) {
                    self.i += 1;
                    digits += 1;
                } else {
                    break;
                }
            }
            if digits == 0 {
                return None;
            }
        }
        if !is_int {
            return None;
        }
        let text: String = self.s[start..self.i]
            .iter()
            .filter_map(|&c| char::from_u32(c))
            .collect();
        match text.parse::<i64>() {
            Ok(n) => Some(json_int(n)),
            Err(_) => None,
        }
    }
    fn parse_array(&mut self, depth: usize) -> Option<KVal> {
        if !self.eat('[' as u32) {
            return None;
        }
        let mut items: Vec<KVal> = Vec::new();
        self.skip_ws();
        if self.eat(']' as u32) {
            return Some(json_arr(items));
        }
        loop {
            let v = match self.parse_value(depth + 1) {
                Some(v) => v,
                None => {
                    for it in items {
                        unsafe { release(it) };
                    }
                    return None;
                }
            };
            items.push(v);
            self.skip_ws();
            if self.eat(',' as u32) {
                continue;
            }
            if self.eat(']' as u32) {
                return Some(json_arr(items));
            }
            for it in items {
                unsafe { release(it) };
            }
            return None;
        }
    }
    fn parse_object(&mut self, depth: usize) -> Option<KVal> {
        if !self.eat('{' as u32) {
            return None;
        }
        let mut entries: Vec<(KVal, KVal)> = Vec::new();
        self.skip_ws();
        if self.eat('}' as u32) {
            return Some(json_obj(entries));
        }
        loop {
            self.skip_ws();
            let key = match self.parse_string() {
                Some(s) => s,
                None => {
                    for (k, v) in entries {
                        unsafe {
                            release(k);
                            release(v);
                        }
                    }
                    return None;
                }
            };
            self.skip_ws();
            if !self.eat(':' as u32) {
                unsafe { release(alloc_str(key)) };
                for (k, v) in entries {
                    unsafe {
                        release(k);
                        release(v);
                    }
                }
                return None;
            }
            let val = match self.parse_value(depth + 1) {
                Some(v) => v,
                None => {
                    unsafe { release(alloc_str(key)) };
                    for (k, v) in entries {
                        unsafe {
                            release(k);
                            release(v);
                        }
                    }
                    return None;
                }
            };
            let kv = alloc_str(key);
            let mut found = None;
            for (idx, (ek, _)) in entries.iter().enumerate() {
                if unsafe { str_ref(*ek) } == unsafe { str_ref(kv) } {
                    found = Some(idx);
                    break;
                }
            }
            if let Some(idx) = found {
                let old = entries[idx].1;
                entries[idx].1 = val;
                unsafe {
                    release(old);
                    release(kv);
                }
            } else {
                entries.push((kv, val));
            }
            self.skip_ws();
            if self.eat(',' as u32) {
                continue;
            }
            if self.eat('}' as u32) {
                return Some(json_obj(entries));
            }
            for (k, v) in entries {
                unsafe {
                    release(k);
                    release(v);
                }
            }
            return None;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_json_parse(text: KVal, _line: i32) -> KVal {
    let sc = str_ref(text);
    let mut p = JsonParser { s: sc, i: 0 };
    let parsed = p.parse_value(0);
    match parsed {
        Some(v) => {
            p.skip_ws();
            if p.i == p.s.len() {
                v
            } else {
                release(v);
                k_null()
            }
        }
        None => k_null(),
    }
}

fn json_escape(sc: &[u32], out: &mut String) {
    out.push('"');
    for &c in sc {
        match char::from_u32(c) {
            Some('"') => out.push_str("\\\""),
            Some('\\') => out.push_str("\\\\"),
            Some('\u{08}') => out.push_str("\\b"),
            Some('\u{0c}') => out.push_str("\\f"),
            Some('\n') => out.push_str("\\n"),
            Some('\r') => out.push_str("\\r"),
            Some('\t') => out.push_str("\\t"),
            Some(ch) if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
            Some(ch) => out.push(ch),
            None => {}
        }
    }
    out.push('"');
}

unsafe fn write_json(v: KVal, indent: i64, level: usize, out: &mut String) -> bool {
    let ver = variant_ref(v);
    match ver.variant {
        0 => out.push_str("null"),
        1 => out.push_str(if as_bool(ver.fields[0]) { "true" } else { "false" }),
        2 => out.push_str(&as_int(ver.fields[0]).to_string()),
        3 => json_escape(str_ref(ver.fields[0]), out),
        4 => {
            let list = list_ref(ver.fields[0]);
            if list.items.is_empty() {
                out.push_str("[]");
            } else if indent == 0 {
                out.push('[');
                for (i, it) in list.items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    if !write_json(*it, indent, level + 1, out) {
                        return false;
                    }
                }
                out.push(']');
            } else {
                out.push_str("[\n");
                let pad = " ".repeat((indent as usize) * (level + 1));
                for (i, it) in list.items.iter().enumerate() {
                    out.push_str(&pad);
                    if !write_json(*it, indent, level + 1, out) {
                        return false;
                    }
                    if i + 1 < list.items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat((indent as usize) * level));
                out.push(']');
            }
        }
        5 => {
            let map = map_ref(ver.fields[0]);
            if map.entries.is_empty() {
                out.push_str("{}");
            } else if indent == 0 {
                out.push('{');
                for (i, (k, val)) in map.entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    json_escape(str_ref(*k), out);
                    out.push(':');
                    if !write_json(*val, indent, level + 1, out) {
                        return false;
                    }
                }
                out.push('}');
            } else {
                out.push_str("{\n");
                let pad = " ".repeat((indent as usize) * (level + 1));
                for (i, (k, val)) in map.entries.iter().enumerate() {
                    out.push_str(&pad);
                    json_escape(str_ref(*k), out);
                    out.push_str(": ");
                    if !write_json(*val, indent, level + 1, out) {
                        return false;
                    }
                    if i + 1 < map.entries.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&" ".repeat((indent as usize) * level));
                out.push('}');
            }
        }
        _ => return false,
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn kriv_json_stringify(v: KVal, indent: KVal, line: i32) -> KVal {
    let n = as_int(indent);
    if n < 0 {
        fail_at(4, "invalid argument to json.stringify: indent < 0", line);
    }
    let mut out = String::new();
    if v.tag == K_NULL {
        out.push_str("null");
    } else if v.tag != K_VARIANT {
        fail_at(4, "invalid argument to json.stringify: not a Json value", line);
    } else if !write_json(v, n, 0, &mut out) {
        fail_at(4, "invalid argument to json.stringify: not a Json value", line);
    }
    str_from_rust(&out)
}

// ---------------------------------------------------------------------------
// Test harness
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn kriv_test_prepare(
    pass: i32,
    idx: i32,
    name: *const c_char,
    file: *const c_char,
    line: i32,
) {
    let n = unsafe { CStr::from_ptr(name) }.to_string_lossy().into_owned();
    let f = unsafe { CStr::from_ptr(file) }.to_string_lossy().into_owned();
    RT.with(|rt| {
        let mut r = rt.borrow_mut();
        r.meta = Some(TestMeta { name: n, file: f, line });
        r.prepared = Some((pass, idx));
        r.last_err = None;
        r.current_line = 0;
        r.frames.clear();
        r.handlers.clear();
    });
}

fn t_failure(code: i32, message: &str, line: i32, expected: Option<String>, actual: Option<String>, path: Option<String>) -> ! {
    let stack = RT.with(|rt| rt.borrow().frames.clone());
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
    let err = RT.with(|rt| rt.borrow_mut().last_err.take());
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
    let _ = line;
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
        let mut r = rt.borrow_mut();
        r.last_err.take().unwrap_or(Failure {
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
        let mut r = rt.borrow_mut();
        let slot = (pass * r.test_count + idx) as usize;
        if r.results.len() <= slot {
            r.results.resize(slot + 1, TestResult {
                status: "pass",
                code: String::new(),
                message: String::new(),
                line: 0,
                expected: None,
                actual: None,
                path: None,
                detail: None,
            });
        }
        r.results[slot] = TestResult {
            status: "pass",
            code: String::new(),
            message: String::new(),
            line: 0,
            expected: None,
            actual: None,
            path: None,
            detail: None,
        };
    });
}

#[no_mangle]
pub extern "C" fn kriv_test_error(pass: i32, idx: i32) {
    let f = take_failure_for_result();
    let res = result_from_failure(f);
    RT.with(|rt| {
        let mut r = rt.borrow_mut();
        let slot = (pass * r.test_count + idx) as usize;
        if r.results.len() <= slot {
            r.results.resize(slot + 1, TestResult {
                status: "pass",
                code: String::new(),
                message: String::new(),
                line: 0,
                expected: None,
                actual: None,
                path: None,
                detail: None,
            });
        }
        r.results[slot] = res;
    });
}

#[no_mangle]
pub extern "C" fn kriv_test_report(json: i32) -> i32 {
    let (meta, results, count) = RT.with(|rt| {
        let mut r = rt.borrow_mut();
        let results = std::mem::take(&mut r.results);
        let meta = r.meta.clone();
        let count = r.test_count;
        (meta, results, count)
    });
    let _ = meta;
    let n = count as usize;
    let mut failures_total = 0usize;
    let mut entries: Vec<(String, String, i32, Vec<TestResult>)> = Vec::new();
    let file = RT.with(|rt| rt.borrow().meta.as_ref().map(|m| m.file.clone()).unwrap_or_default());
    let _ = file;
    // Meta holds only the last test; we need test metadata from prepare. We stored only the last,
    // so keep a global list of test descriptors by asking the generated main to prepare in order.
    // Instead, store metadata per slot in a separate table below.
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
            out.push_str(&json_string(name));
            out.push_str(",\"file\":");
            out.push_str(&json_string(tfile));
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
                    out.push_str(&json_string(&f.code));
                    out.push_str(",\"message\":");
                    out.push_str(&json_string(&f.message));
                    out.push_str(&format!(",\"line\":{}", f.line));
                    if let Some(e) = &f.expected {
                        out.push_str(",\"expected\":");
                        out.push_str(&json_string(e));
                    }
                    if let Some(a) = &f.actual {
                        out.push_str(",\"actual\":");
                        out.push_str(&json_string(a));
                    }
                    if let Some(p) = &f.path {
                        out.push_str(",\"path\":");
                        out.push_str(&json_string(p));
                    }
                    if let Some(d) = &f.detail {
                        out.push_str(",\"detail\":");
                        out.push_str(&json_string(d));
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

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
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
    RT.with(|rt| {
        let mut r = rt.borrow_mut();
        if r.test_count <= idx {
            r.test_count = idx + 1;
        }
    });
}

#[no_mangle]
pub extern "C" fn kriv_report_runtime_error() -> i32 {
    let text = RT.with(|rt| rt.borrow().last_err.as_ref().map(format_failure));
    if let Some(t) = text {
        eprintln!("{}", t);
    }
    1
}
