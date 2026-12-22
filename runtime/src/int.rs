//! Integer operations.

use crate::runtime::fail_at;
use crate::value::{as_int, k_int, KVal};

#[no_mangle]
pub extern "C" fn kriv_int_add(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).wrapping_add(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_int_sub(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).wrapping_sub(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_int_mul(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).wrapping_mul(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_int_neg(a: KVal) -> KVal {
    k_int(as_int(a).wrapping_neg())
}
#[no_mangle]
pub extern "C" fn kriv_int_div(a: KVal, b: KVal, line: i32) -> KVal {
    let x = as_int(a);
    let y = as_int(b);
    if y == 0 {
        fail_at(2, "division by zero", line);
    }
    if x == i64::MIN && y == -1 {
        return k_int(i64::MIN);
    }
    k_int(x / y)
}
#[no_mangle]
pub extern "C" fn kriv_int_mod(a: KVal, b: KVal, line: i32) -> KVal {
    let x = as_int(a);
    let y = as_int(b);
    if y == 0 {
        fail_at(2, "division by zero", line);
    }
    if x == i64::MIN && y == -1 {
        return k_int(0);
    }
    k_int(x % y)
}
#[no_mangle]
pub extern "C" fn kriv_min(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).min(as_int(b)))
}
#[no_mangle]
pub extern "C" fn kriv_max(a: KVal, b: KVal) -> KVal {
    k_int(as_int(a).max(as_int(b)))
}
