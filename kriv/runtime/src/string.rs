//! String operations.

use crate::construct::str_from_rust;
use crate::float::{format_float, parse_float_str};
use crate::runtime::fail_at;
use crate::value::{alloc_str, alloc_list, as_float, as_int, k_bool, k_float, k_int, k_null, str_ref, KVal};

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

#[no_mangle]
pub unsafe extern "C" fn kriv_str_from_float(x: KVal) -> KVal {
    str_from_rust(&format_float(as_float(x)))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_parse_float(s: KVal) -> KVal {
    match parse_float_str(str_ref(s)) {
        Some(x) => k_float(x),
        None => k_null(),
    }
}

fn single_scalar(sc: &[u32]) -> Option<u32> {
    if sc.len() == 1 {
        Some(sc[0])
    } else {
        None
    }
}

fn is_ascii_digit(c: u32) -> bool {
    (0x30..=0x39).contains(&c)
}

fn is_ascii_alpha(c: u32) -> bool {
    (0x41..=0x5A).contains(&c) || (0x61..=0x7A).contains(&c)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_is_digit(s: KVal) -> KVal {
    k_bool(matches!(single_scalar(str_ref(s)), Some(c) if is_ascii_digit(c)))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_is_alpha(s: KVal) -> KVal {
    k_bool(matches!(single_scalar(str_ref(s)), Some(c) if is_ascii_alpha(c)))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_is_alphanumeric(s: KVal) -> KVal {
    k_bool(matches!(single_scalar(str_ref(s)), Some(c) if is_ascii_digit(c) || is_ascii_alpha(c)))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_is_space(s: KVal) -> KVal {
    k_bool(matches!(single_scalar(str_ref(s)), Some(c) if (0x09..=0x0D).contains(&c) || c == 0x20))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_is_upper(s: KVal) -> KVal {
    k_bool(matches!(single_scalar(str_ref(s)), Some(c) if (0x41..=0x5A).contains(&c)))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_is_lower(s: KVal) -> KVal {
    k_bool(matches!(single_scalar(str_ref(s)), Some(c) if (0x61..=0x7A).contains(&c)))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_code_point(s: KVal, i: KVal, line: i32) -> KVal {
    let sc = str_ref(s);
    let idx = as_int(i);
    if idx < 0 || idx as usize >= sc.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, sc.len()), line);
    }
    k_int(sc[idx as usize] as i64)
}

#[no_mangle]
pub extern "C" fn kriv_str_from_code_point(code: KVal, line: i32) -> KVal {
    let c = as_int(code);
    if !(0..=0x10FFFF).contains(&c) || (0xD800..=0xDFFF).contains(&c) {
        fail_at(4, "invalid argument to str.from_code_point: invalid scalar", line);
    }
    alloc_str(vec![c as u32])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_cmp(a: KVal, b: KVal) -> KVal {
    k_int(match str_ref(a).cmp(str_ref(b)) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    })
}
