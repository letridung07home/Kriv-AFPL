//! Finite binary64 Float values: arithmetic, math helpers, and canonical text.

use crate::runtime::fail_at;
use crate::value::{as_float, as_int, k_bool, k_float, k_int, KVal};

/// Canonical Float text shared by `str.from_float`, rendering, and `Json.Float`.
pub(crate) fn format_float(x: f64) -> String {
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".to_string() } else { "0.0".to_string() };
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    let sci = format!("{:e}", ax);
    let (mant, exp_str) = match sci.split_once('e') {
        Some(pair) => pair,
        None => (sci.as_str(), "0"),
    };
    let exp: i32 = exp_str.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let body = if ax >= 1e-4 && ax < 1e15 {
        if exp >= 0 {
            let ip_len = exp as usize + 1;
            if digits.len() <= ip_len {
                let mut ip = digits;
                ip.push_str(&"0".repeat(ip_len - ip.len()));
                format!("{}.0", ip)
            } else {
                format!("{}.{}", &digits[..ip_len], &digits[ip_len..])
            }
        } else {
            let zeros = "0".repeat((-exp - 1) as usize);
            format!("0.{}{}", zeros, digits)
        }
    } else {
        let m = if digits.len() == 1 {
            format!("{}.0", digits)
        } else {
            format!("{}.{}", &digits[..1], &digits[1..])
        };
        let e = if exp >= 0 { format!("e+{}", exp) } else { format!("e{}", exp) };
        format!("{}{}", m, e)
    };
    if neg {
        format!("-{}", body)
    } else {
        body
    }
}

/// Parse the `str.parse_float` grammar; `None` for malformed or non-finite text.
pub(crate) fn parse_float_str(s: &[u32]) -> Option<f64> {
    let mut st = String::new();
    for &c in s {
        if c > 127 {
            return None;
        }
        st.push(c as u8 as char);
    }
    let b = st.as_bytes();
    if b.is_empty() {
        return None;
    }
    let mut i = 0usize;
    if b[0] == b'-' {
        i = 1;
    }
    let digits_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == digits_start {
        return None;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let frac_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == frac_start {
            return None;
        }
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == exp_start {
            return None;
        }
    }
    if i != b.len() {
        return None;
    }
    match st.parse::<f64>() {
        Ok(x) if x.is_finite() => Some(x),
        _ => None,
    }
}

fn check_finite(x: f64, line: i32) -> KVal {
    if !x.is_finite() {
        fail_at(10, "number out of range", line);
    }
    k_float(x)
}

#[no_mangle]
pub extern "C" fn kriv_float_add(a: KVal, b: KVal, line: i32) -> KVal {
    check_finite(as_float(a) + as_float(b), line)
}

#[no_mangle]
pub extern "C" fn kriv_float_sub(a: KVal, b: KVal, line: i32) -> KVal {
    check_finite(as_float(a) - as_float(b), line)
}

#[no_mangle]
pub extern "C" fn kriv_float_mul(a: KVal, b: KVal, line: i32) -> KVal {
    check_finite(as_float(a) * as_float(b), line)
}

#[no_mangle]
pub extern "C" fn kriv_float_div(a: KVal, b: KVal, line: i32) -> KVal {
    let divisor = as_float(b);
    if divisor == 0.0 {
        fail_at(2, "division by zero", line);
    }
    check_finite(as_float(a) / divisor, line)
}

#[no_mangle]
pub extern "C" fn kriv_float_neg(a: KVal) -> KVal {
    k_float(-as_float(a))
}

#[no_mangle]
pub extern "C" fn kriv_float_lt(a: KVal, b: KVal) -> KVal {
    k_bool(as_float(a) < as_float(b))
}

#[no_mangle]
pub extern "C" fn kriv_float_le(a: KVal, b: KVal) -> KVal {
    k_bool(as_float(a) <= as_float(b))
}

#[no_mangle]
pub extern "C" fn kriv_float_gt(a: KVal, b: KVal) -> KVal {
    k_bool(as_float(a) > as_float(b))
}

#[no_mangle]
pub extern "C" fn kriv_float_ge(a: KVal, b: KVal) -> KVal {
    k_bool(as_float(a) >= as_float(b))
}

#[no_mangle]
pub extern "C" fn kriv_float_pat(v: KVal, bits: i64) -> i32 {
    if v.tag != crate::value::K_FLOAT {
        return 0;
    }
    if as_float(v) == f64::from_bits(bits as u64) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn kriv_math_abs(x: KVal) -> KVal {
    k_float(as_float(x).abs())
}

#[no_mangle]
pub extern "C" fn kriv_math_floor(x: KVal) -> KVal {
    k_float(as_float(x).floor())
}

#[no_mangle]
pub extern "C" fn kriv_math_ceil(x: KVal) -> KVal {
    k_float(as_float(x).ceil())
}

#[no_mangle]
pub extern "C" fn kriv_math_round(x: KVal) -> KVal {
    k_float(as_float(x).round())
}

#[no_mangle]
pub extern "C" fn kriv_math_sqrt(x: KVal, line: i32) -> KVal {
    let v = as_float(x);
    if v < 0.0 {
        fail_at(4, "invalid argument to math.sqrt: negative input", line);
    }
    k_float(v.sqrt())
}

#[no_mangle]
pub extern "C" fn kriv_math_pow(x: KVal, y: KVal, line: i32) -> KVal {
    let a = as_float(x);
    let b = as_float(y);
    if a == 0.0 && b < 0.0 {
        fail_at(4, "invalid argument to math.pow: domain error", line);
    }
    if a < 0.0 && b.fract() != 0.0 {
        fail_at(4, "invalid argument to math.pow: domain error", line);
    }
    check_finite(a.powf(b), line)
}

#[no_mangle]
pub extern "C" fn kriv_math_min(a: KVal, b: KVal) -> KVal {
    let x = as_float(a);
    let y = as_float(b);
    if x <= y {
        a
    } else {
        b
    }
}

#[no_mangle]
pub extern "C" fn kriv_math_max(a: KVal, b: KVal) -> KVal {
    let x = as_float(a);
    let y = as_float(b);
    if x >= y {
        a
    } else {
        b
    }
}

#[no_mangle]
pub extern "C" fn kriv_math_to_float(n: KVal) -> KVal {
    k_float(as_int(n) as f64)
}

#[no_mangle]
pub extern "C" fn kriv_math_to_int(x: KVal, line: i32) -> KVal {
    let t = as_float(x).trunc();
    let lo = -9223372036854775808.0_f64; // -2^63
    let hi = 9223372036854775808.0_f64; // 2^63
    if t < lo || t >= hi {
        fail_at(10, "number out of range", line);
    }
    k_int(t as i64)
}
