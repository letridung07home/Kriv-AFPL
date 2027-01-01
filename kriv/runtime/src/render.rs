//! Value rendering and first-difference paths.

use std::ffi::CStr;
use std::os::raw::c_char;

use crate::collections::map_find;
use crate::escape::quote_scalars;
use crate::equality::eq_quiet;
use crate::float::format_float;
use crate::value::{
    as_bool, as_float, as_int, list_items, map_entries, str_ref, struct_fields, struct_type_id,
    variant_fields, variant_index, variant_type_id, KProgramInfo, KTypeInfo, KVal, K_BOOL, K_FLOAT,
    K_INT, K_LIST, K_MAP, K_NULL, K_STR, K_STRUCT, K_TCP, K_VARIANT,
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
            K_FLOAT => format_float(as_float(v)),
            K_STR => render_string_escaped(str_ref(v)),
            K_LIST => {
                let items = list_items(v);
                let parts: Vec<String> = items.iter().map(|it| render(*it)).collect();
                format!("[{}]", parts.join(", "))
            }
            K_MAP => {
                let entries = map_entries(v);
                let parts: Vec<String> = entries
                    .iter()
                    .map(|(k, val)| format!("{}: {}", render(*k), render(*val)))
                    .collect();
                format!("{{{}}}", parts.join(", "))
            }
            K_STRUCT => {
                let d = desc(struct_type_id(v));
                let fields = struct_fields(v);
                let mut parts = Vec::new();
                for (i, f) in fields.iter().enumerate() {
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
                let d = desc(variant_type_id(v));
                let vidx = variant_index(v);
                let fields = variant_fields(v);
                let tname = d.map(|d| cstr(d.name)).unwrap_or_else(|| "?".to_string());
                let vname = d
                    .map(|d| {
                        if vidx < d.nvariants {
                            cstr(*d.variants.add(vidx as usize))
                        } else {
                            vidx.to_string()
                        }
                    })
                    .unwrap_or_else(|| vidx.to_string());
                if fields.is_empty() {
                    format!("{}.{}", tname, vname)
                } else {
                    let kind = d
                        .map(|d| *d.variant_payload_kinds.add(vidx as usize))
                        .unwrap_or(1);
                    if kind == 2 {
                        let names = d.map(|d| *d.variant_fields.add(vidx as usize));
                        let mut parts = Vec::new();
                        for (i, f) in fields.iter().enumerate() {
                            let fname = names
                                .map(|arr| {
                                    if !arr.is_null() && i < *d.unwrap().variant_nfields.add(vidx as usize) as usize {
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
                        let parts: Vec<String> = fields.iter().map(|f| render(*f)).collect();
                        format!("{}.{}({})", tname, vname, parts.join(", "))
                    }
                }
            }
            K_TCP => "Tcp".to_string(),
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
            K_NULL | K_BOOL | K_INT | K_FLOAT | K_TCP => String::new(),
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
                let la = list_items(a);
                let lb = list_items(b);
                let n = la.len().min(lb.len());
                for i in 0..n {
                    if !eq_quiet(la[i], lb[i]) {
                        let sub = diff_path(la[i], lb[i]);
                        return format!("[{}]{}", i, sub);
                    }
                }
                format!("[{}]", n)
            }
            K_MAP => {
                let ma = map_entries(a);
                let mb = map_entries(b);
                for (ka, va) in ma.iter() {
                    match map_find(mb, str_ref(*ka)) {
                        Some(i) => {
                            if !eq_quiet(*va, mb[i].1) {
                                let sub = diff_path(*va, mb[i].1);
                                return format!("{{{}}}{}", render(*ka), sub);
                            }
                        }
                        None => return format!("{{{}}}", render(*ka)),
                    }
                }
                for (kb, _) in mb.iter() {
                    if map_find(ma, str_ref(*kb)).is_none() {
                        return format!("{{{}}}", render(*kb));
                    }
                }
                String::new()
            }
            K_STRUCT => {
                let d = desc(struct_type_id(a));
                let sa = struct_fields(a);
                let sb = struct_fields(b);
                let n = sa.len().min(sb.len());
                for i in 0..n {
                    if !eq_quiet(sa[i], sb[i]) {
                        let name = d
                            .map(|d| {
                                if i < d.nfields as usize {
                                    cstr(*d.fields.add(i))
                                } else {
                                    i.to_string()
                                }
                            })
                            .unwrap_or_else(|| i.to_string());
                        let sub = diff_path(sa[i], sb[i]);
                        return format!(".{}{}", name, sub);
                    }
                }
                String::new()
            }
            K_VARIANT => {
                let va_idx = variant_index(a);
                let vb_idx = variant_index(b);
                if va_idx != vb_idx {
                    return String::new();
                }
                let d = desc(variant_type_id(a));
                let kind = d
                    .map(|d| *d.variant_payload_kinds.add(va_idx as usize))
                    .unwrap_or(1);
                let va = variant_fields(a);
                let vb = variant_fields(b);
                let n = va.len().min(vb.len());
                for i in 0..n {
                    if !eq_quiet(va[i], vb[i]) {
                        let sub = diff_path(va[i], vb[i]);
                        if variant_type_id(a) == 1 {
                            // Json is a built-in union: its single payload is an implementation detail.
                            return sub;
                        }
                        if kind == 2 {
                            let name = d
                                .map(|d| {
                                    let ptrs = *d.variant_fields.add(va_idx as usize);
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

