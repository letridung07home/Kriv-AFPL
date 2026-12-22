//! Value rendering and first-difference paths.

use std::ffi::CStr;
use std::os::raw::c_char;

use crate::collections::map_find;
use crate::escape::quote_scalars;
use crate::equality::eq_quiet;
use crate::value::{
    as_bool, as_int, list_ref, map_ref, str_ref, struct_ref, variant_ref, KProgramInfo,
    KTypeInfo, KVal, K_BOOL, K_INT, K_LIST, K_MAP, K_NULL, K_STR, K_STRUCT, K_VARIANT,
};

extern "C" {
    static kriv_program_info: KProgramInfo;
}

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
    let mut out = String::new();
    quote_scalars(sc, &mut out, false);
    out
}

pub(crate) fn render(v: KVal) -> String {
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

pub(crate) fn diff_path(a: KVal, b: KVal) -> String {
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

