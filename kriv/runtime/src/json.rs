//! JSON parse and stringify.

use crate::construct::str_from_rust;
use crate::escape::quote_scalars;
use crate::float::format_float;
use crate::runtime::fail_at;
use crate::value::{
    alloc_list, alloc_map, alloc_str, alloc_variant, as_bool, as_float, as_int, k_bool, k_float,
    k_int, k_null, list_items, map_entries, release, str_ref, variant_fields, variant_index, KVal,
    K_FLOAT, K_NULL, K_VARIANT,
};

const JSON_TYPE: i32 = 1;

fn json_null() -> KVal {
    alloc_variant(JSON_TYPE, 0, Vec::new())
}
fn json_bool(b: bool) -> KVal {
    alloc_variant(JSON_TYPE, 1, vec![k_bool(b)])
}
fn json_int(i: i64) -> KVal {
    alloc_variant(JSON_TYPE, 2, vec![k_int(i)])
}
fn json_float(x: f64) -> KVal {
    alloc_variant(JSON_TYPE, 3, vec![k_float(x)])
}
fn json_str(s: Vec<u32>, v1: bool) -> KVal {
    let sv = alloc_str(s);
    alloc_variant(JSON_TYPE, if v1 { 4 } else { 3 }, vec![sv])
}
fn json_arr(items: Vec<KVal>, v1: bool) -> KVal {
    let lv = alloc_list(items);
    alloc_variant(JSON_TYPE, if v1 { 5 } else { 4 }, vec![lv])
}
fn json_obj(entries: Vec<(KVal, KVal)>, v1: bool) -> KVal {
    let mv = alloc_map(entries);
    alloc_variant(JSON_TYPE, if v1 { 6 } else { 5 }, vec![mv])
}

struct JsonParser<'a> {
    s: &'a [u32],
    i: usize,
    v1: bool,
}

impl<'a> JsonParser<'a> {
    fn peek(&self) -> Option<u32> {
        self.s.get(self.i).copied()
    }
    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c == 0x20 || c == 0x09 || c == 0x0a || c == 0x0d {
                self.i += 1;
            } else {
                break;
            }
        }
    }
    fn advance(&mut self) -> Option<u32> {
        let c = self.peek()?;
        self.i += 1;
        Some(c)
    }
    fn eat(&mut self, c: u32) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn parse_value(&mut self, depth: usize) -> Option<KVal> {
        if depth > 512 {
            return None;
        }
        self.skip_ws();
        match self.peek()? {
            0x6e => self.parse_null_lit(),
            0x74 | 0x66 => self.parse_bool_lit(),
            0x22 => {
                let st = self.parse_string()?;
                Some(json_str(st, self.v1))
            }
            0x5b => self.parse_array(depth),
            0x7b => self.parse_object(depth),
            0x2d | 0x30..=0x39 => self.parse_number(),
            _ => None,
        }
    }
    fn parse_null_lit(&mut self) -> Option<KVal> {
        for c in "null".chars() {
            if !self.eat(c as u32) {
                return None;
            }
        }
        Some(json_null())
    }
    fn parse_bool_lit(&mut self) -> Option<KVal> {
        let first = self.peek()?;
        if first == 't' as u32 {
            for c in "true".chars() {
                if !self.eat(c as u32) {
                    return None;
                }
            }
            Some(json_bool(true))
        } else {
            for c in "false".chars() {
                if !self.eat(c as u32) {
                    return None;
                }
            }
            Some(json_bool(false))
        }
    }
    fn parse_hex4(&mut self) -> Option<u32> {
        let mut v = 0u32;
        for _ in 0..4 {
            let c = self.advance()?;
            let d = match c {
                0x30..=0x39 => c - 0x30,
                0x41..=0x46 => c - 0x41 + 10,
                0x61..=0x66 => c - 0x61 + 10,
                _ => return None,
            };
            v = v * 16 + d;
        }
        Some(v)
    }
    fn parse_string(&mut self) -> Option<Vec<u32>> {
        if !self.eat('"' as u32) {
            return None;
        }
        let mut out: Vec<u32> = Vec::new();
        loop {
            let c = self.advance()?;
            match c {
                0x22 => return Some(out),
                0x5c => {
                    let e = self.advance()?;
                    match e {
                        0x22 => out.push(0x22),
                        0x5c => out.push(0x5c),
                        0x2f => out.push(0x2f),
                        0x62 => out.push(0x08),
                        0x66 => out.push(0x0c),
                        0x6e => out.push(0x0a),
                        0x72 => out.push(0x0d),
                        0x74 => out.push(0x09),
                        0x75 => {
                            let cp = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&cp) {
                                if !self.eat(0x5c) || !self.eat(0x75) {
                                    return None;
                                }
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return None;
                                }
                                let full = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                out.push(full);
                            } else if (0xDC00..=0xDFFF).contains(&cp) {
                                return None;
                            } else {
                                out.push(cp);
                            }
                        }
                        _ => return None,
                    }
                }
                c if c < 0x20 => return None,
                c => out.push(c),
            }
        }
    }
    fn parse_number(&mut self) -> Option<KVal> {
        let start = self.i;
        self.eat('-' as u32);
        match self.peek()? {
            0x30 => {
                self.i += 1;
                if let Some(c) = self.peek() {
                    if (0x30..=0x39).contains(&c) {
                        return None;
                    }
                }
            }
            0x31..=0x39 => {
                while let Some(c) = self.peek() {
                    if (0x30..=0x39).contains(&c) {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
            }
            _ => return None,
        }
        let mut is_int = true;
        if self.peek() == Some('.' as u32) {
            is_int = false;
            self.i += 1;
            let mut digits = 0;
            while let Some(c) = self.peek() {
                if (0x30..=0x39).contains(&c) {
                    self.i += 1;
                    digits += 1;
                } else {
                    break;
                }
            }
            if digits == 0 {
                return None;
            }
        }
        if matches!(self.peek(), Some(c) if c == 'e' as u32 || c == 'E' as u32) {
            is_int = false;
            self.i += 1;
            if matches!(self.peek(), Some(c) if c == '+' as u32 || c == '-' as u32) {
                self.i += 1;
            }
            let mut digits = 0;
            while let Some(c) = self.peek() {
                if (0x30..=0x39).contains(&c) {
                    self.i += 1;
                    digits += 1;
                } else {
                    break;
                }
            }
            if digits == 0 {
                return None;
            }
        }
        let text: String = self.s[start..self.i]
            .iter()
            .filter_map(|&c| char::from_u32(c))
            .collect();
        if !is_int {
            if !self.v1 {
                return None;
            }
            return match text.parse::<f64>() {
                Ok(x) if x.is_finite() => Some(json_float(x)),
                _ => None,
            };
        }
        match text.parse::<i64>() {
            Ok(n) => Some(json_int(n)),
            Err(_) => None,
        }
    }
    fn parse_array(&mut self, depth: usize) -> Option<KVal> {
        if !self.eat('[' as u32) {
            return None;
        }
        let mut items: Vec<KVal> = Vec::new();
        self.skip_ws();
        if self.eat(']' as u32) {
            return Some(json_arr(items, self.v1));
        }
        loop {
            let v = match self.parse_value(depth + 1) {
                Some(v) => v,
                None => {
                    for it in items {
                        unsafe { release(it) };
                    }
                    return None;
                }
            };
            items.push(v);
            self.skip_ws();
            if self.eat(',' as u32) {
                continue;
            }
            if self.eat(']' as u32) {
                return Some(json_arr(items, self.v1));
            }
            for it in items {
                unsafe { release(it) };
            }
            return None;
        }
    }
    fn parse_object(&mut self, depth: usize) -> Option<KVal> {
        if !self.eat('{' as u32) {
            return None;
        }
        let mut entries: Vec<(KVal, KVal)> = Vec::new();
        self.skip_ws();
        if self.eat('}' as u32) {
            return Some(json_obj(entries, self.v1));
        }
        loop {
            self.skip_ws();
            let key = match self.parse_string() {
                Some(s) => s,
                None => {
                    for (k, v) in entries {
                        unsafe {
                            release(k);
                            release(v);
                        }
                    }
                    return None;
                }
            };
            self.skip_ws();
            if !self.eat(':' as u32) {
                unsafe { release(alloc_str(key)) };
                for (k, v) in entries {
                    unsafe {
                        release(k);
                        release(v);
                    }
                }
                return None;
            }
            let val = match self.parse_value(depth + 1) {
                Some(v) => v,
                None => {
                    unsafe { release(alloc_str(key)) };
                    for (k, v) in entries {
                        unsafe {
                            release(k);
                            release(v);
                        }
                    }
                    return None;
                }
            };
            let kv = alloc_str(key);
            let mut found = None;
            for (idx, (ek, _)) in entries.iter().enumerate() {
                if unsafe { str_ref(*ek) } == unsafe { str_ref(kv) } {
                    found = Some(idx);
                    break;
                }
            }
            if let Some(idx) = found {
                let old = entries[idx].1;
                entries[idx].1 = val;
                unsafe {
                    release(old);
                    release(kv);
                }
            } else {
                entries.push((kv, val));
            }
            self.skip_ws();
            if self.eat(',' as u32) {
                continue;
            }
            if self.eat('}' as u32) {
                return Some(json_obj(entries, self.v1));
            }
            for (k, v) in entries {
                unsafe {
                    release(k);
                    release(v);
                }
            }
            return None;
        }
    }
}

unsafe fn json_parse_impl(text: KVal, v1: bool) -> KVal {
    let sc = str_ref(text);
    let mut p = JsonParser { s: sc, i: 0, v1 };
    let parsed = p.parse_value(0);
    match parsed {
        Some(v) => {
            p.skip_ws();
            if p.i == p.s.len() {
                v
            } else {
                release(v);
                k_null()
            }
        }
        None => k_null(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kriv_json_parse(text: KVal, _line: i32) -> KVal {
    json_parse_impl(text, false)
}

#[no_mangle]
pub unsafe extern "C" fn kriv_json_parse_v1(text: KVal, _line: i32) -> KVal {
    json_parse_impl(text, true)
}

fn json_escape(sc: &[u32], out: &mut String) {
    quote_scalars(sc, out, true);
}

unsafe fn write_json(v: KVal, indent: i64, level: usize, out: &mut String) -> bool {
    let fields = variant_fields(v);
    let idx = variant_index(v);
    if idx == 0 {
        out.push_str("null");
        return true;
    }
    if fields.is_empty() {
        return false;
    }
    if idx == 1 {
        out.push_str(if as_bool(fields[0]) { "true" } else { "false" });
        return true;
    }
    if idx == 2 {
        out.push_str(&as_int(fields[0]).to_string());
        return true;
    }
    let f = fields[0];
    if f.tag == K_FLOAT {
        out.push_str(&format_float(as_float(f)));
        return true;
    }
    if f.tag == crate::value::K_STR {
        json_escape(str_ref(f), out);
        return true;
    }
    if f.tag == crate::value::K_LIST {
        let items = list_items(f);
        if items.is_empty() {
            out.push_str("[]");
        } else if indent == 0 {
            out.push('[');
            for (i, it) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if !write_json(*it, indent, level + 1, out) {
                    return false;
                }
            }
            out.push(']');
        } else {
            out.push_str("[\n");
            let pad = " ".repeat((indent as usize) * (level + 1));
            for (i, it) in items.iter().enumerate() {
                out.push_str(&pad);
                if !write_json(*it, indent, level + 1, out) {
                    return false;
                }
                if i + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat((indent as usize) * level));
            out.push(']');
        }
        return true;
    }
    if f.tag == crate::value::K_MAP {
        let entries = map_entries(f);
        if entries.is_empty() {
            out.push_str("{}");
        } else if indent == 0 {
            out.push('{');
            for (i, (k, val)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                json_escape(str_ref(*k), out);
                out.push(':');
                if !write_json(*val, indent, level + 1, out) {
                    return false;
                }
            }
            out.push('}');
        } else {
            out.push_str("{\n");
            let pad = " ".repeat((indent as usize) * (level + 1));
            for (i, (k, val)) in entries.iter().enumerate() {
                out.push_str(&pad);
                json_escape(str_ref(*k), out);
                out.push_str(": ");
                if !write_json(*val, indent, level + 1, out) {
                    return false;
                }
                if i + 1 < entries.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str(&" ".repeat((indent as usize) * level));
            out.push('}');
        }
        return true;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn kriv_json_stringify(v: KVal, indent: KVal, line: i32) -> KVal {
    let n = as_int(indent);
    if n < 0 {
        fail_at(4, "invalid argument to json.stringify: indent < 0", line);
    }
    let mut out = String::new();
    if v.tag == K_NULL {
        out.push_str("null");
    } else if v.tag != K_VARIANT {
        fail_at(4, "invalid argument to json.stringify: not a Json value", line);
    } else if !write_json(v, n, 0, &mut out) {
        fail_at(4, "invalid argument to json.stringify: not a Json value", line);
    }
    str_from_rust(&out)
}

