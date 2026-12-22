//! Structural equality with cycle detection.

use crate::collections::map_find;
use crate::runtime::fail_at;
use crate::value::{
    k_bool, list_ref, map_ref, str_ref, struct_ref, variant_ref, KVal, K_BOOL, K_INT, K_LIST,
    K_MAP, K_NULL, K_STR, K_STRUCT, K_VARIANT,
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
        K_STR => str_ref(a) == str_ref(b),
        K_LIST => {
            check_cycle(a, b, visiting, line);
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
            check_cycle(a, b, visiting, line);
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
            check_cycle(a, b, visiting, line);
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
            check_cycle(a, b, visiting, line);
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

pub(crate) unsafe fn eq_quiet(a: KVal, b: KVal) -> bool {
    // Used for path computation after equality already failed; no cycles expected here.
    let mut visiting: Vec<(i64, i64)> = Vec::new();
    eq_val(a, b, &mut visiting, 0)
}

