//! List, map, struct and union operations.

use crate::runtime::fail_at;
use crate::value::{
    alloc_list, alloc_str, as_int, k_bool, k_int, k_null, list_ref, map_ref, release, retain, str_ref,
    struct_ref, variant_ref, KMap, KVal,
};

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

pub(crate) fn map_find(m: &KMap, key: &[u32]) -> Option<usize> {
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

