//! List, map, struct and union operations.

use std::cmp::Ordering;

use crate::functions::call_closure;
use crate::runtime::fail_at;
use crate::value::{
    alloc_list, alloc_str, as_bool, as_float, as_int, k_bool, k_int, k_null, list_insert, list_items, list_pop,
    list_push, list_remove, list_set, list_sort_by, map_entries, map_push_entry,
    map_remove_entry, map_set_value, release, retain, str_ref, struct_fields, struct_fields_mut,
    variant_fields, variant_index, KVal,
};

#[no_mangle]
pub unsafe extern "C" fn kriv_list_len(l: KVal) -> KVal {
    k_int(list_items(l).len() as i64)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_get(l: KVal, i: KVal, line: i32) -> KVal {
    let items = list_items(l);
    let idx = as_int(i);
    if idx < 0 || idx as usize >= items.len() {
        fail_at(3, format!("index out of range: {} for length {}", idx, items.len()), line);
    }
    retain(items[idx as usize])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_set(l: KVal, i: KVal, v: KVal, line: i32) {
    let idx = as_int(i);
    let len = list_items(l).len();
    if idx < 0 || idx as usize >= len {
        fail_at(3, format!("index out of range: {} for length {}", idx, len), line);
    }
    let old = list_items(l)[idx as usize];
    list_set(l, idx as usize, retain(v));
    release(old);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_push(l: KVal, v: KVal) {
    list_push(l, retain(v));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_pop(l: KVal, line: i32) -> KVal {
    match list_pop(l) {
        Some(v) => v,
        None => fail_at(3, "index out of range: pop on empty list", line),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_insert(l: KVal, i: KVal, v: KVal, line: i32) {
    let idx = as_int(i);
    let len = list_items(l).len();
    if idx < 0 || idx as usize > len {
        fail_at(3, format!("index out of range: {} for length {}", idx, len), line);
    }
    list_insert(l, idx as usize, retain(v));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_remove(l: KVal, i: KVal, line: i32) -> KVal {
    let idx = as_int(i);
    let len = list_items(l).len();
    if idx < 0 || idx as usize >= len {
        fail_at(3, format!("index out of range: {} for length {}", idx, len), line);
    }
    list_remove(l, idx as usize)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_sort_int(l: KVal) {
    list_sort_by(l, |a, b| as_int(*a).cmp(&as_int(*b)));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_sort_str(l: KVal) {
    list_sort_by(l, |a, b| str_ref(*a).cmp(str_ref(*b)));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_sort_float(l: KVal) {
    list_sort_by(l, |a, b| {
        as_float(*a)
            .partial_cmp(&as_float(*b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

unsafe fn call_cmp(cmp: KVal, a: KVal, b: KVal) -> Ordering {
    let args = [a, b];
    let r = call_closure(cmp, 2, args.as_ptr());
    let v = as_int(r);
    release(r);
    if v < 0 {
        Ordering::Less
    } else if v > 0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_sort_by(l: KVal, cmp: KVal, _line: i32) {
    // Stable in-place sort with the callback as comparator. The callback is
    // pure; a failure longjmps out and the list contents are unspecified.
    let items = &mut (*(l.payload as *mut crate::value::KList)).items;
    items.sort_by(|a, b| call_cmp(cmp, *a, *b));
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_map(l: KVal, f: KVal, _line: i32) -> KVal {
    let n = list_items(l).len();
    let mut out: Vec<KVal> = Vec::with_capacity(n);
    for i in 0..n {
        let x = list_items(l)[i];
        let args = [x];
        let r = call_closure(f, 1, args.as_ptr());
        out.push(r);
    }
    alloc_list(out)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_filter(l: KVal, f: KVal, _line: i32) -> KVal {
    let n = list_items(l).len();
    let mut out: Vec<KVal> = Vec::new();
    for i in 0..n {
        let x = list_items(l)[i];
        let args = [x];
        let r = call_closure(f, 1, args.as_ptr());
        let keep = as_bool(r);
        release(r);
        if keep {
            out.push(retain(x));
        }
    }
    alloc_list(out)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_fold(l: KVal, init: KVal, f: KVal, _line: i32) -> KVal {
    let n = list_items(l).len();
    let mut acc = retain(init);
    for i in 0..n {
        let x = list_items(l)[i];
        let args = [acc, x];
        let r = call_closure(f, 2, args.as_ptr());
        release(acc);
        acc = r;
    }
    acc
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_join(l: KVal, sep: KVal) -> KVal {
    let items = list_items(l);
    let sp = str_ref(sep);
    let mut out: Vec<u32> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(sp);
        }
        out.extend_from_slice(str_ref(*item));
    }
    alloc_str(out)
}

pub(crate) fn map_find(entries: &[(KVal, KVal)], key: &[u32]) -> Option<usize> {
    unsafe {
        for (i, (k, _)) in entries.iter().enumerate() {
            if str_ref(*k) == key {
                return Some(i);
            }
        }
    }
    None
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_len(m: KVal) -> KVal {
    k_int(map_entries(m).len() as i64)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_get(m: KVal, k: KVal) -> KVal {
    let entries = map_entries(m);
    match map_find(entries, str_ref(k)) {
        Some(i) => retain(entries[i].1),
        None => k_null(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_set(m: KVal, k: KVal, v: KVal) {
    match map_find(map_entries(m), str_ref(k)) {
        Some(i) => {
            let old = map_entries(m)[i].1;
            map_set_value(m, i, retain(v));
            release(old);
        }
        None => map_push_entry(m, retain(k), retain(v)),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_has(m: KVal, k: KVal) -> KVal {
    k_bool(map_find(map_entries(m), str_ref(k)).is_some())
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_remove(m: KVal, k: KVal) -> KVal {
    match map_find(map_entries(m), str_ref(k)) {
        Some(i) => {
            let (kk, vv) = map_remove_entry(m, i);
            release(kk);
            release(vv);
            k_bool(true)
        }
        None => k_bool(false),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_map_keys(m: KVal) -> KVal {
    let entries = map_entries(m);
    let items: Vec<KVal> = entries.iter().map(|(k, _)| retain(*k)).collect();
    alloc_list(items)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_struct_get(s: KVal, idx: i32) -> KVal {
    retain(struct_fields(s)[idx as usize])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_struct_set(s: KVal, idx: i32, v: KVal) {
    let fields = struct_fields_mut(s);
    let old = fields[idx as usize];
    fields[idx as usize] = retain(v);
    release(old);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_variant_get(v: KVal, idx: i32) -> KVal {
    retain(variant_fields(v)[idx as usize])
}

#[no_mangle]
pub unsafe extern "C" fn kriv_variant_tag(v: KVal) -> i32 {
    variant_index(v)
}

