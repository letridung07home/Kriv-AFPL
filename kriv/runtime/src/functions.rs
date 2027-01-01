//! First-class function values: shared capture cells, closures, and calls.

use crate::value::{
    alloc_box, alloc_closure, box_get, box_set, closure_env_ptr, closure_func, KClosureFn, KVal, K_CLOSURE,
};

#[no_mangle]
pub extern "C" fn kriv_box_new(v: KVal) -> KVal {
    alloc_box(v)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_box_get(b: KVal) -> KVal {
    box_get(b)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_box_set(b: KVal, v: KVal) {
    box_set(b, v);
}

#[no_mangle]
pub unsafe extern "C" fn kriv_closure_new(func: KClosureFn, n: i64, env: *const KVal) -> KVal {
    let slice: &[KVal] = if n <= 0 || env.is_null() {
        &[]
    } else {
        std::slice::from_raw_parts(env, n as usize)
    };
    alloc_closure(func, slice)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_call_closure(c: KVal, n: i64, args: *const KVal) -> KVal {
    call_closure(c, n, args)
}

/// Call a closure value. `args` holds `n` borrowed handles; the result is an
/// owned handle. A callback failure longjmps out to the nearest handler.
pub(crate) unsafe fn call_closure(c: KVal, n: i64, args: *const KVal) -> KVal {
    if c.tag != K_CLOSURE {
        return KVal { tag: 0, payload: 0 };
    }
    let f = closure_func(c);
    let env = closure_env_ptr(c);
    let _ = n;
    f(env, args)
}
