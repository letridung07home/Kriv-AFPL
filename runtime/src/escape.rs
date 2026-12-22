//! Shared string escaping for rendering, JSON and test output.

fn push_escaped(ch: char, out: &mut String, json: bool) {
    match ch {
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        '\u{08}' if json => out.push_str("\\b"),
        '\u{0c}' if json => out.push_str("\\f"),
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
        c => out.push(c),
    }
}

pub(crate) fn quote_str(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        push_escaped(ch, &mut out, true);
    }
    out.push('"');
    out
}

pub(crate) fn quote_scalars(sc: &[u32], out: &mut String, json: bool) {
    out.push('"');
    for &c in sc {
        match char::from_u32(c) {
            Some(ch) => push_escaped(ch, out, json),
            None if json => {}
            None => out.push_str(&format!("\\u{{{:x}}}", c)),
        }
    }
    out.push('"');
}
