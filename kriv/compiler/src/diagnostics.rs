//! Error construction helpers. Every compile error is data.

use crate::ast::{Edit, Error, Sources, Span};
use crate::{catalog, catalog_v1, v1};

fn catalog_template(code: &str) -> &'static str {
    if v1::enabled() {
        catalog_v1::template(code)
    } else {
        catalog::template(code)
    }
}

fn catalog_state(code: &str) -> &'static str {
    if v1::enabled() {
        catalog_v1::state(code)
    } else {
        catalog::state(code)
    }
}

pub fn fill_template(code: &str, args: &[(&str, &str)]) -> String {
    let mut msg = catalog_template(code).to_string();
    for (k, v) in args {
        msg = msg.replace(&format!("{{{}}}", k), v);
    }
    msg
}

pub fn make_error(
    sources: &Sources,
    code: &str,
    span: &Span,
    found: &str,
    needed: &str,
    args: &[(&str, &str)],
) -> Error {
    let (line, column) = if span.file < sources.files.len() {
        sources.pos(span)
    } else {
        (1, 1)
    };
    let file = if span.file < sources.files.len() {
        sources.file(span.file).display.clone()
    } else {
        String::new()
    };
    Error {
        code: code.to_string(),
        file,
        line,
        column,
        state: catalog_state(code).to_string(),
        message: fill_template(code, args),
        found: found.to_string(),
        needed: needed.to_string(),
        fix: None,
    }
}

pub fn make_edit(sources: &Sources, file: usize, start: usize, end: usize, new: &str) -> Edit {
    let src = sources.file(file);
    let (line, column) = src.pos(start);
    let old = src.text[start.min(src.text.len())..end.min(src.text.len())].to_string();
    Edit {
        file: src.display.clone(),
        line,
        column,
        old,
        new: new.to_string(),
        file_index: file,
        start,
        end,
        needs_leading_newline: false,
    }
}

pub fn with_fix(mut err: Error, edits: Vec<Edit>) -> Error {
    err.fix = Some(edits);
    err
}

pub fn with_line(mut err: Error, line: u32, column: u32) -> Error {
    err.line = line;
    err.column = column;
    err
}
