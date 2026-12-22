//! Core values: tags, heap objects, reference counting and frame temps.

use std::os::raw::c_char;
use std::ptr;

pub(crate) const K_NULL: i64 = 0;
pub(crate) const K_BOOL: i64 = 1;
pub(crate) const K_INT: i64 = 2;
pub(crate) const K_STR: i64 = 3;
pub(crate) const K_LIST: i64 = 4;
pub(crate) const K_MAP: i64 = 5;
pub(crate) const K_STRUCT: i64 = 6;
pub(crate) const K_VARIANT: i64 = 7;

#[repr(C)]
pub(crate) struct KTemps {
    pub(crate) data: *mut KVal,
    pub(crate) len: usize,
    pub(crate) cap: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub(crate) struct KVal {
    pub(crate) tag: i64,
    pub(crate) payload: i64,
}

pub(crate) fn k_null() -> KVal {
    KVal { tag: K_NULL, payload: 0 }
}
pub(crate) fn k_bool(b: bool) -> KVal {
    KVal { tag: K_BOOL, payload: if b { 1 } else { 0 } }
}
pub(crate) fn k_int(i: i64) -> KVal {
    KVal { tag: K_INT, payload: i }
}
pub(crate) fn as_bool(v: KVal) -> bool {
    v.payload != 0
}
pub(crate) fn as_int(v: KVal) -> i64 {
    v.payload
}

#[repr(C)]
pub(crate) struct KTypeInfo {
    pub(crate) type_id: i32,
    pub(crate) name: *const c_char,
    pub(crate) nfields: i32,
    pub(crate) fields: *const *const c_char,
    pub(crate) nvariants: i32,
    pub(crate) variants: *const *const c_char,
    pub(crate) variant_payload_kinds: *const i32,
    pub(crate) variant_nfields: *const i32,
    pub(crate) variant_fields: *const *const *const c_char,
}

#[repr(C)]
pub(crate) struct KProgramInfo {
    pub(crate) ntypes: i32,
    pub(crate) types: *const KTypeInfo,
}

#[repr(C)]
pub(crate) struct KHeader {
    pub(crate) refs: i64,
    pub(crate) kind: i64,
}

#[repr(C)]
pub(crate) struct KStr {
    pub(crate) h: KHeader,
    pub(crate) s: Vec<u32>,
}

#[repr(C)]
pub(crate) struct KList {
    pub(crate) h: KHeader,
    pub(crate) items: Vec<KVal>,
}

#[repr(C)]
pub(crate) struct KMap {
    pub(crate) h: KHeader,
    pub(crate) entries: Vec<(KVal, KVal)>,
}

#[repr(C)]
pub(crate) struct KStruct {
    pub(crate) h: KHeader,
    pub(crate) type_id: i32,
    pub(crate) fields: Vec<KVal>,
}

#[repr(C)]
pub(crate) struct KVariant {
    pub(crate) h: KHeader,
    pub(crate) type_id: i32,
    pub(crate) variant: i32,
    pub(crate) fields: Vec<KVal>,
}

fn header(v: KVal) -> *mut KHeader {
    v.payload as *mut KHeader
}

pub(crate) fn alloc_str(scalars: Vec<u32>) -> KVal {
    let b = Box::new(KStr { h: KHeader { refs: 1, kind: K_STR }, s: scalars });
    KVal { tag: K_STR, payload: Box::into_raw(b) as i64 }
}

pub(crate) fn alloc_list(items: Vec<KVal>) -> KVal {
    let b = Box::new(KList { h: KHeader { refs: 1, kind: K_LIST }, items });
    KVal { tag: K_LIST, payload: Box::into_raw(b) as i64 }
}

pub(crate) fn alloc_map(entries: Vec<(KVal, KVal)>) -> KVal {
    let b = Box::new(KMap { h: KHeader { refs: 1, kind: K_MAP }, entries });
    KVal { tag: K_MAP, payload: Box::into_raw(b) as i64 }
}

pub(crate) fn alloc_struct(type_id: i32, fields: Vec<KVal>) -> KVal {
    let b = Box::new(KStruct { h: KHeader { refs: 1, kind: K_STRUCT }, type_id, fields });
    KVal { tag: K_STRUCT, payload: Box::into_raw(b) as i64 }
}

pub(crate) fn alloc_variant(type_id: i32, variant: i32, fields: Vec<KVal>) -> KVal {
    let b = Box::new(KVariant {
        h: KHeader { refs: 1, kind: K_VARIANT },
        type_id,
        variant,
        fields,
    });
    KVal { tag: K_VARIANT, payload: Box::into_raw(b) as i64 }
}

pub(crate) unsafe fn str_ref<'a>(v: KVal) -> &'a [u32] {
    &(*(v.payload as *const KStr)).s
}
pub(crate) unsafe fn list_ref<'a>(v: KVal) -> &'a mut KList {
    &mut *(v.payload as *mut KList)
}
pub(crate) unsafe fn map_ref<'a>(v: KVal) -> &'a mut KMap {
    &mut *(v.payload as *mut KMap)
}
pub(crate) unsafe fn struct_ref<'a>(v: KVal) -> &'a mut KStruct {
    &mut *(v.payload as *mut KStruct)
}
pub(crate) unsafe fn variant_ref<'a>(v: KVal) -> &'a mut KVariant {
    &mut *(v.payload as *mut KVariant)
}

fn is_heap(v: KVal) -> bool {
    matches!(v.tag, K_STR | K_LIST | K_MAP | K_STRUCT | K_VARIANT)
}

pub(crate) unsafe fn release(v: KVal) {
    if !is_heap(v) {
        return;
    }
    let k = v.tag;
    let h = header(v);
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

pub(crate) fn retain(v: KVal) -> KVal {
    if !is_heap(v) {
        return v;
    }
    unsafe {
        let h = header(v);
        (*h).refs += 1;
    }
    v
}

#[no_mangle]
pub extern "C" fn kriv_retain(v: KVal) -> KVal {
    retain(v)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_keep(t: *mut KTemps, v: KVal) -> KVal {
    if !is_heap(v) {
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
