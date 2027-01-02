//! Lexer for Kriv. Collects errors instead of stopping at the first one.

use crate::ast::{Error, Sources, Span};
use crate::diagnostics::{make_edit, make_error, with_fix};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kw {
    Fn,
    Type,
    Interface,
    Import,
    From,
    Test,
    Needs,
    Let,
    If,
    Else,
    For,
    While,
    In,
    Break,
    Continue,
    Return,
    Fail,
    Try,
    Match,
    True,
    False,
    Null,
    And,
    Or,
    Not,
    Expect,
    ExpectFail,
}

impl Kw {
    pub fn text(self) -> &'static str {
        match self {
            Kw::Fn => "fn",
            Kw::Type => "type",
            Kw::Interface => "interface",
            Kw::Import => "import",
            Kw::From => "from",
            Kw::Test => "test",
            Kw::Needs => "needs",
            Kw::Let => "let",
            Kw::If => "if",
            Kw::Else => "else",
            Kw::For => "for",
            Kw::While => "while",
            Kw::In => "in",
            Kw::Break => "break",
            Kw::Continue => "continue",
            Kw::Return => "return",
            Kw::Fail => "fail",
            Kw::Try => "try",
            Kw::Match => "match",
            Kw::True => "true",
            Kw::False => "false",
            Kw::Null => "null",
            Kw::And => "and",
            Kw::Or => "or",
            Kw::Not => "not",
            Kw::Expect => "expect",
            Kw::ExpectFail => "expect_fail",
        }
    }
}

pub fn keyword(s: &str) -> Option<Kw> {
    Some(match s {
        "fn" => Kw::Fn,
        "type" => Kw::Type,
        "interface" if crate::v1::enabled() => Kw::Interface,
        "import" => Kw::Import,
        "from" => Kw::From,
        "test" => Kw::Test,
        "needs" => Kw::Needs,
        "let" => Kw::Let,
        "if" => Kw::If,
        "else" => Kw::Else,
        "for" => Kw::For,
        "while" if crate::v1::enabled() => Kw::While,
        "in" => Kw::In,
        "break" => Kw::Break,
        "continue" => Kw::Continue,
        "return" => Kw::Return,
        "fail" => Kw::Fail,
        "try" if crate::v1::enabled() => Kw::Try,
        "match" => Kw::Match,
        "true" => Kw::True,
        "false" => Kw::False,
        "null" => Kw::Null,
        "and" => Kw::And,
        "or" => Kw::Or,
        "not" => Kw::Not,
        "expect" => Kw::Expect,
        "expect_fail" => Kw::ExpectFail,
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Ident(String),
    Int(i64),
    Float(f64),
    FloatBad,
    Str(String),
    Kw(Kw),
    Punct(String),
    Eof,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Tok,
    pub start: usize,
    pub end: usize,
    pub line: u32,
    pub col: u32,
}

impl Token {
    pub fn text<'a>(&self, text: &'a str) -> &'a str {
        &text[self.start.min(text.len())..self.end.min(text.len())]
    }
}

#[derive(Clone, Debug)]
pub struct Comment {
    pub text: String,
    pub line: u32,
    pub start: usize,
    pub end: usize,
    pub trailing: bool,
}

pub struct LexResult {
    pub tokens: Vec<Token>,
    pub errors: Vec<Error>,
    pub comments: Vec<Comment>,
}

struct Lexer<'a> {
    file: usize,
    text: &'a str,
    i: usize,
    line: u32,
    col: u32,
    tokens: Vec<Token>,
    errors: Vec<Error>,
    comments: Vec<Comment>,
    line_has_code: bool,
}

impl<'a> Lexer<'a> {
    fn peek_char(&self) -> Option<char> {
        self.text[self.i..].chars().next()
    }
    fn bump(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.i += ch.len_utf8();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
            self.line_has_code = false;
        } else {
            self.col += 1;
        }
        Some(ch)
    }
    fn push_tok(&mut self, kind: Tok, start: usize, line: u32, col: u32) {
        self.tokens.push(Token { kind, start, end: self.i, line, col });
        if !matches!(self.tokens.last().map(|t| &t.kind), Some(Tok::Eof)) {
            self.line_has_code = true;
        }
    }
}

pub fn lex(sources: &Sources, file: usize) -> LexResult {
    let text = &sources.file(file).text;
    let mut lx = Lexer {
        file,
        text,
        i: 0,
        line: 1,
        col: 1,
        tokens: Vec::new(),
        errors: Vec::new(),
        comments: Vec::new(),
        line_has_code: false,
    };
    lex_all(&mut lx, sources);
    LexResult { tokens: lx.tokens, errors: lx.errors, comments: lx.comments }
}

fn push_error(lx: &mut Lexer, sources: &Sources, code: &str, start: usize, found: &str, needed: &str, args: &[(&str, &str)]) -> Error {
    let end = start + found.len();
    let span = Span::new(lx.file, start, end);
    make_error(sources, code, &span, found, needed, args)
}

fn lex_all(lx: &mut Lexer, sources: &Sources) {
    loop {
        let Some(ch) = lx.peek_char() else { break };
        match ch {
            ' ' | '\t' | '\r' | '\n' => {
                lx.bump();
            }
            '#' => {
                let start = lx.i;
                let line = lx.line;
                let trailing = lx.line_has_code;
                while let Some(c) = lx.peek_char() {
                    if c == '\n' {
                        break;
                    }
                    lx.bump();
                }
                let text = lx.text[start..lx.i].trim_end().to_string();
                lx.comments.push(Comment { text, line, start, end: lx.i, trailing });
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let start = lx.i;
                let line = lx.line;
                let col = lx.col;
                while let Some(c) = lx.peek_char() {
                    if c.is_ascii_alphanumeric() || c == '_' {
                        lx.bump();
                    } else {
                        break;
                    }
                }
                let word = &lx.text[start..lx.i];
                let kind = if let Some(kw) = keyword(word) {
                    Tok::Kw(kw)
                } else {
                    Tok::Ident(word.to_string())
                };
                lx.push_tok(kind, start, line, col);
            }
            '0'..='9' => {
                let start = lx.i;
                let line = lx.line;
                let col = lx.col;
                while let Some(c) = lx.peek_char() {
                    if c.is_ascii_digit() {
                        lx.bump();
                    } else {
                        break;
                    }
                }
                if crate::v1::enabled() {
                    let mut is_float = false;
                    // Fraction: `.` starts a fraction only when a digit follows it,
                    // so `1..2` keeps range lexing.
                    if lx.peek_char() == Some('.') && starts_digit(lx.text, lx.i + 1) {
                        lx.bump();
                        while let Some(c) = lx.peek_char() {
                            if c.is_ascii_digit() {
                                lx.bump();
                            } else {
                                break;
                            }
                        }
                        is_float = true;
                    }
                    // Exponent: `e`/`E`, optional sign, one or more digits.
                    if matches!(lx.peek_char(), Some('e') | Some('E')) {
                        let mut j = lx.i + 1;
                        let bytes = lx.text.as_bytes();
                        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
                            j += 1;
                        }
                        if j < bytes.len() && bytes[j].is_ascii_digit() {
                            lx.bump();
                            if matches!(lx.peek_char(), Some('+') | Some('-')) {
                                lx.bump();
                            }
                            while let Some(c) = lx.peek_char() {
                                if c.is_ascii_digit() {
                                    lx.bump();
                                } else {
                                    break;
                                }
                            }
                            is_float = true;
                        }
                    }
                    if is_float {
                        let raw = &lx.text[start..lx.i];
                        match raw.parse::<f64>() {
                            Ok(x) if x.is_finite() => lx.push_tok(Tok::Float(x), start, line, col),
                            Ok(_) => {
                                let err = push_error(lx, sources, "KRV-E362", start, raw, "a finite Float literal", &[]);
                                lx.errors.push(err);
                                lx.push_tok(Tok::FloatBad, start, line, col);
                            }
                            Err(_) => {
                                let err = push_error(lx, sources, "KRV-E362", start, raw, "a finite Float literal", &[]);
                                lx.errors.push(err);
                                lx.push_tok(Tok::FloatBad, start, line, col);
                            }
                        }
                        continue;
                    }
                }
                let raw = &lx.text[start..lx.i];
                match raw.parse::<i64>() {
                    Ok(n) => lx.push_tok(Tok::Int(n), start, line, col),
                    Err(_) => {
                        let err = push_error(lx, sources, "KRV-E005", start, raw, "64-bit signed literal", &[]);
                        lx.errors.push(err);
                        lx.push_tok(Tok::Int(0), start, line, col);
                    }
                }
            }
            '"' => lex_double_string(lx, sources),
            '\'' => lex_single_string(lx, sources),
            ';' => {
                let start = lx.i;
                let line = lx.line;
                lx.bump();
                let rest = &lx.text[lx.i..];
                let line_end = rest.find('\n').unwrap_or(rest.len());
                let after = &rest[..line_end];
                let delete_only = after.chars().all(|c| c == ' ' || c == '\t' || c == '\r');
                let mut err = push_error(lx, sources, "KRV-E006", start, ";", "", &[]);
                let new_text = if delete_only {
                    String::new()
                } else {
                    // indentation of the current line
                    let line_start = lx.text[..start].rfind('\n').map(|p| p + 1).unwrap_or(0);
                    let indent: String = lx.text[line_start..]
                        .chars()
                        .take_while(|c| *c == ' ' || *c == '\t')
                        .collect();
                    format!("\n{}", indent)
                };
                err.needed = new_text.clone();
                let edit = make_edit(sources, lx.file, start, start + 1, &new_text);
                lx.errors.push(with_fix(err, vec![edit]));
                let _ = line;
            }
            _ => {
                let start = lx.i;
                let line = lx.line;
                let col = lx.col;
                if crate::v1::enabled() && ch == '?' {
                    let next = lx.text[start..].chars().nth(1);
                    if next == Some('.') {
                        lx.bump();
                        lx.bump();
                        lx.push_tok(Tok::Punct("?.".to_string()), start, line, col);
                        continue;
                    }
                    if next == Some('?') {
                        lx.bump();
                        lx.bump();
                        lx.push_tok(Tok::Punct("??".to_string()), start, line, col);
                        continue;
                    }
                    lx.bump();
                    lx.push_tok(Tok::Punct("?".to_string()), start, line, col);
                    continue;
                }
                // multi-character punctuation
                let two: String = lx.text[start..].chars().take(2).collect();
                let three: String = lx.text[start..].chars().take(3).collect();
                let _ = three;
                let punct2 = match two.as_str() {
                    ".." | "->" | "=>" | "==" | "!=" | "<=" | ">=" => Some(two.as_str()),
                    _ => None,
                };
                if let Some(p) = punct2 {
                    lx.bump();
                    lx.bump();
                    lx.push_tok(Tok::Punct(p.to_string()), start, line, col);
                    continue;
                }
                let single = matches!(
                    ch,
                    '(' | ')' | '{' | '}' | '[' | ']' | ',' | ':' | '.' | '|' | '+' | '-' | '*' | '/' | '%' | '<' | '>' | '='
                );
                if single {
                    lx.bump();
                    lx.push_tok(Tok::Punct(ch.to_string()), start, line, col);
                    continue;
                }
                lx.bump();
                let found = ch.to_string();
                let err = push_error(lx, sources, "KRV-E001", start, &found, "", &[("ch", &found)]);
                lx.errors.push(err);
            }
        }
    }
    lx.tokens.push(Token { kind: Tok::Eof, start: lx.i, end: lx.i, line: lx.line, col: lx.col });
}

fn starts_digit(text: &str, byte_index: usize) -> bool {
    text.as_bytes().get(byte_index).map(|b| b.is_ascii_digit()).unwrap_or(false)
}

fn encode_double(scalars: &[char]) -> String {
    let mut out = String::from("\"");
    for &c in scalars {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn lex_double_string(lx: &mut Lexer, sources: &Sources) {
    let start = lx.i;
    let line = lx.line;
    let col = lx.col;
    lx.bump(); // opening quote
    let mut value = String::new();
    let mut closed = false;
    while let Some(ch) = lx.peek_char() {
        if ch == '\n' {
            break;
        }
        if ch == '"' {
            lx.bump();
            closed = true;
            break;
        }
        if ch == '\\' {
            let esc_start = lx.i;
            lx.bump();
            match lx.peek_char() {
                Some('"') => {
                    lx.bump();
                    value.push('"');
                }
                Some('\\') => {
                    lx.bump();
                    value.push('\\');
                }
                Some('n') => {
                    lx.bump();
                    value.push('\n');
                }
                Some('t') => {
                    lx.bump();
                    value.push('\t');
                }
                Some('r') => {
                    lx.bump();
                    value.push('\r');
                }
                Some(other) => {
                    lx.bump();
                    let esc: String = format!("\\{}", other);
                    let err = push_error(lx, sources, "KRV-E004", esc_start, &esc, "one of \\\" \\\\ \\n \\t \\r", &[("esc", &esc)]);
                    lx.errors.push(err);
                    value.push(other);
                }
                None => break,
            }
            continue;
        }
        value.push(ch);
        lx.bump();
    }
    if !closed {
        let err = push_error(lx, sources, "KRV-E003", start, "\"", "\"", &[]);
        lx.errors.push(err);
        return;
    }
    let end = lx.i;
    let _ = end;
    lx.push_tok(Tok::Str(value), start, line, col);
}

fn lex_single_string(lx: &mut Lexer, sources: &Sources) {
    let start = lx.i;
    let line = lx.line;
    let col = lx.col;
    lx.bump(); // opening quote
    let mut value = String::new();
    let mut closed = false;
    let mut bad_escape = false;
    while let Some(ch) = lx.peek_char() {
        if ch == '\n' {
            break;
        }
        if ch == '\'' {
            lx.bump();
            closed = true;
            break;
        }
        if ch == '\\' {
            let esc_start = lx.i;
            lx.bump();
            match lx.peek_char() {
                Some('\'') => {
                    lx.bump();
                    value.push('\'');
                }
                Some('"') => {
                    lx.bump();
                    value.push('"');
                }
                Some('\\') => {
                    lx.bump();
                    value.push('\\');
                }
                Some('n') => {
                    lx.bump();
                    value.push('\n');
                }
                Some('t') => {
                    lx.bump();
                    value.push('\t');
                }
                Some('r') => {
                    lx.bump();
                    value.push('\r');
                }
                Some(other) => {
                    lx.bump();
                    let esc: String = format!("\\{}", other);
                    let err = push_error(lx, sources, "KRV-E004", esc_start, &esc, "one of \\\" \\\\ \\n \\t \\r", &[("esc", &esc)]);
                    lx.errors.push(err);
                    bad_escape = true;
                    value.push(other);
                }
                None => break,
            }
            continue;
        }
        value.push(ch);
        lx.bump();
    }
    if !closed {
        let err = push_error(lx, sources, "KRV-E003", start, "\"", "\"", &[]);
        lx.errors.push(err);
        return;
    }
    let end = lx.i;
    if !bad_escape {
        let raw = &lx.text[start..end];
        let chars: Vec<char> = value.chars().collect();
        let needed = encode_double(&chars);
        let span = Span::new(lx.file, start, end);
        let err = make_error(sources, "KRV-E002", &span, raw, &needed, &[]);
        let edit = make_edit(sources, lx.file, start, end, &needed);
        lx.errors.push(with_fix(err, vec![edit]));
    }
    lx.push_tok(Tok::Str(value), start, line, col);
}

