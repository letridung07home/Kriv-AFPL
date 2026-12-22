//! C ABI constructors for strings, lists, maps, structs and unions.

use std::ffi::CStr;
use std::os::raw::c_char;

use crate::value::{
    alloc_list, alloc_map, alloc_str, alloc_struct, alloc_variant, release, retain, str_ref, KVal,
};

pub(crate) fn str_from_rust(s: &str) -> KVal {
    alloc_str(s.chars().map(|c| c as u32).collect())
}

pub(crate) fn scalars_to_string(s: &[u32]) -> String {
    s.iter().filter_map(|&c| char::from_u32(c)).collect()
}

unsafe fn retain_fields(n: i64, fields: *const KVal) -> Vec<KVal> {
    let mut out = Vec::with_capacity(n.max(0) as usize);
    for i in 0..n.max(0) as usize {
        out.push(retain(*fields.add(i)));
    }
    out
}

#[no_mangle]
pub unsafe extern "C" fn kriv_str_lit(utf8: *const c_char) -> KVal {
    let s = CStr::from_ptr(utf8).to_string_lossy().into_owned();
    str_from_rust(&s)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_list_new(n: i64, items: *const KVal) -> KVal {
    alloc_list(retain_fields(n, items))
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
    alloc_struct(type_id, retain_fields(n, fields))
}

#[no_mangle]
pub unsafe extern "C" fn kriv_variant_new(
    type_id: i32,
    variant: i32,
    n: i64,
    fields: *const KVal,
) -> KVal {
    alloc_variant(type_id, variant, retain_fields(n, fields))
}

