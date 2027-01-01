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
pub(crate) const K_TCP: i64 = 8;
pub(crate) const K_BOX: i64 = 9;
pub(crate) const K_CLOSURE: i64 = 10;
pub(crate) const K_FLOAT: i64 = 11;

#[repr(C)]
pub(crate) struct KTemps {
    data: *mut KVal,
    len: usize,
    cap: usize,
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
pub(crate) fn k_float(x: f64) -> KVal {
    KVal { tag: K_FLOAT, payload: x.to_bits() as i64 }
}
pub(crate) fn as_float(v: KVal) -> f64 {
    f64::from_bits(v.payload as u64)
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
pub(crate) struct KList {
    h: KHeader,
    pub(crate) items: Vec<KVal>,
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

#[repr(C)]
struct KBox {
    h: KHeader,
    value: KVal,
}

pub(crate) type KClosureFn = extern "C" fn(*const KVal, *const KVal) -> KVal;

#[repr(C)]
struct KClosure {
    h: KHeader,
    func: KClosureFn,
    env: Vec<KVal>,
}

#[repr(C)]
pub(crate) struct KTcp {
    h: KHeader,
    pub(crate) reader: std::io::BufReader<std::net::TcpStream>,
    pub(crate) closed: bool,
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

pub(crate) fn alloc_tcp(reader: std::io::BufReader<std::net::TcpStream>) -> KVal {
    let b = Box::new(KTcp { h: KHeader { refs: 1, kind: K_TCP }, reader, closed: false });
    KVal { tag: K_TCP, payload: Box::into_raw(b) as i64 }
}

pub(crate) fn alloc_box(value: KVal) -> KVal {
    let v = retain(value);
    let b = Box::new(KBox { h: KHeader { refs: 1, kind: K_BOX }, value: v });
    KVal { tag: K_BOX, payload: Box::into_raw(b) as i64 }
}

pub(crate) fn alloc_closure(func: KClosureFn, env: &[KVal]) -> KVal {
    let items: Vec<KVal> = env.iter().map(|v| retain(*v)).collect();
    let b = Box::new(KClosure { h: KHeader { refs: 1, kind: K_CLOSURE }, func, env: items });
    KVal { tag: K_CLOSURE, payload: Box::into_raw(b) as i64 }
}

pub(crate) unsafe fn box_get(b: KVal) -> KVal {
    retain((*(b.payload as *const KBox)).value)
}

pub(crate) unsafe fn box_set(b: KVal, value: KVal) {
    let bx = &mut *(b.payload as *mut KBox);
    let old = bx.value;
    bx.value = retain(value);
    release(old);
}

pub(crate) unsafe fn closure_func(c: KVal) -> KClosureFn {
    (*(c.payload as *const KClosure)).func
}

pub(crate) unsafe fn closure_env_ptr(c: KVal) -> *const KVal {
    (*(c.payload as *const KClosure)).env.as_ptr()
}

pub(crate) unsafe fn str_ref<'a>(v: KVal) -> &'a [u32] {
    &(*(v.payload as *const KStr)).s
}
pub(crate) unsafe fn list_items<'a>(v: KVal) -> &'a [KVal] {
    &(*(v.payload as *const KList)).items
}
pub(crate) unsafe fn list_set(v: KVal, idx: usize, val: KVal) {
    let items = &mut (*(v.payload as *mut KList)).items;
    items[idx] = val;
}
pub(crate) unsafe fn list_push(v: KVal, val: KVal) {
    let items = &mut (*(v.payload as *mut KList)).items;
    items.push(val);
}
pub(crate) unsafe fn list_pop(v: KVal) -> Option<KVal> {
    let items = &mut (*(v.payload as *mut KList)).items;
    items.pop()
}
pub(crate) unsafe fn list_insert(v: KVal, idx: usize, val: KVal) {
    let items = &mut (*(v.payload as *mut KList)).items;
    items.insert(idx, val);
}
pub(crate) unsafe fn list_remove(v: KVal, idx: usize) -> KVal {
    let items = &mut (*(v.payload as *mut KList)).items;
    items.remove(idx)
}
pub(crate) unsafe fn list_sort_by(v: KVal, mut cmp: impl FnMut(&KVal, &KVal) -> std::cmp::Ordering) {
    let items = &mut (*(v.payload as *mut KList)).items;
    items.sort_by(|a, b| cmp(a, b));
}
pub(crate) unsafe fn map_entries<'a>(v: KVal) -> &'a [(KVal, KVal)] {
    &(*(v.payload as *const KMap)).entries
}
pub(crate) unsafe fn map_set_value(v: KVal, idx: usize, val: KVal) {
    let entries = &mut (*(v.payload as *mut KMap)).entries;
    entries[idx].1 = val;
}
pub(crate) unsafe fn map_push_entry(v: KVal, key: KVal, val: KVal) {
    let entries = &mut (*(v.payload as *mut KMap)).entries;
    entries.push((key, val));
}
pub(crate) unsafe fn map_remove_entry(v: KVal, idx: usize) -> (KVal, KVal) {
    let entries = &mut (*(v.payload as *mut KMap)).entries;
    entries.remove(idx)
}
pub(crate) unsafe fn struct_type_id(v: KVal) -> i32 {
    (*(v.payload as *const KStruct)).type_id
}
pub(crate) unsafe fn struct_fields<'a>(v: KVal) -> &'a [KVal] {
    &(*(v.payload as *const KStruct)).fields
}
pub(crate) unsafe fn struct_fields_mut<'a>(v: KVal) -> &'a mut [KVal] {
    &mut (*(v.payload as *mut KStruct)).fields
}
pub(crate) unsafe fn variant_type_id(v: KVal) -> i32 {
    (*(v.payload as *const KVariant)).type_id
}
pub(crate) unsafe fn variant_index(v: KVal) -> i32 {
    (*(v.payload as *const KVariant)).variant
}
pub(crate) unsafe fn variant_fields<'a>(v: KVal) -> &'a [KVal] {
    &(*(v.payload as *const KVariant)).fields
}
pub(crate) unsafe fn tcp_state<'a>(v: KVal) -> &'a mut KTcp {
    &mut *(v.payload as *mut KTcp)
}

fn is_heap(v: KVal) -> bool {
    matches!(v.tag, K_STR | K_LIST | K_MAP | K_STRUCT | K_VARIANT | K_TCP | K_BOX | K_CLOSURE)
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
        K_TCP => {
            drop(Box::from_raw(v.payload as *mut KTcp));
        }
        K_BOX => {
            let bx = Box::from_raw(v.payload as *mut KBox);
            release((*bx).value);
            drop(bx);
        }
        K_CLOSURE => {
            let mut b = Box::from_raw(v.payload as *mut KClosure);
            let env = std::mem::take(&mut (*b).env);
            for e in env {
                release(e);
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
