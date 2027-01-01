//! Structural equality with cycle detection.

use crate::collections::map_find;
use crate::runtime::fail_at;
use crate::value::{
    as_float, k_bool, list_items, map_entries, str_ref, struct_fields, struct_type_id, variant_fields,
    variant_index, variant_type_id, KVal, K_BOOL, K_FLOAT, K_INT, K_LIST, K_MAP, K_NULL, K_STR,
    K_STRUCT, K_TCP, K_VARIANT,
};

fn check_cycle(a: KVal, b: KVal, visiting: &mut Vec<(i64, i64)>, line: i32) {
    let pair = (a.payload, b.payload);
    if visiting.contains(&pair) {
        fail_at(9, "cyclic value in equality", line);
    }
    visiting.push(pair);
}

pub(crate) unsafe fn eq_val(a: KVal, b: KVal, visiting: &mut Vec<(i64, i64)>, line: i32) -> bool {
    if a.tag != b.tag {
        return false;
    }
    match a.tag {
        K_NULL => true,
        K_BOOL | K_INT => a.payload == b.payload,
        K_FLOAT => as_float(a) == as_float(b),
        K_STR => str_ref(a) == str_ref(b),
        K_LIST => {
            check_cycle(a, b, visiting, line);
            let la = list_items(a);
            let lb = list_items(b);
            let mut ok = la.len() == lb.len();
            if ok {
                for i in 0..la.len() {
                    if !eq_val(la[i], lb[i], visiting, line) {
                        ok = false;
                        break;
                    }
                }
            }
            visiting.pop();
            ok
        }
        K_MAP => {
            check_cycle(a, b, visiting, line);
            let ma = map_entries(a);
            let mb = map_entries(b);
            let mut ok = ma.len() == mb.len();
            if ok {
                for (ka, va) in ma.iter() {
                    match map_find(mb, str_ref(*ka)) {
                        Some(i) => {
                            if !eq_val(*va, mb[i].1, visiting, line) {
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
            check_cycle(a, b, visiting, line);
            let sa = struct_fields(a);
            let sb = struct_fields(b);
            let mut ok = struct_type_id(a) == struct_type_id(b) && sa.len() == sb.len();
            if ok {
                for i in 0..sa.len() {
                    if !eq_val(sa[i], sb[i], visiting, line) {
                        ok = false;
                        break;
                    }
                }
            }
            visiting.pop();
            ok
        }
        K_VARIANT => {
            check_cycle(a, b, visiting, line);
            let va = variant_fields(a);
            let vb = variant_fields(b);
            let mut ok = variant_type_id(a) == variant_type_id(b)
                && variant_index(a) == variant_index(b)
                && va.len() == vb.len();
            if ok {
                for i in 0..va.len() {
                    if !eq_val(va[i], vb[i], visiting, line) {
                        ok = false;
                        break;
                    }
                }
            }
            visiting.pop();
            ok
        }
        K_TCP => a.payload == b.payload,
        _ => false,
    }
}

#[no_mangle]
pub extern "C" fn kriv_equal(a: KVal, b: KVal, line: i32) -> KVal {
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    unsafe { k_bool(eq_val(a, b, &mut visiting, line)) }
}

pub(crate) unsafe fn eq_quiet(a: KVal, b: KVal) -> bool {
    // Used for path computation after equality already failed; no cycles expected here.
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    eq_val(a, b, &mut visiting, 0)
}

