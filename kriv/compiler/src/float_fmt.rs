//! Canonical Float text for the formatter and literal patterns.

/// Canonical finite Float text shared with the runtime `str.from_float`.
pub fn format_float(x: f64) -> String {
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
