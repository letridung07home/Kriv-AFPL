//! Recursive-descent parser for Kriv.

use crate::ast::*;
use crate::diagnostics::make_error;
use crate::lexer::{lex, Kw, Tok, Token};

pub struct ParseResult {
    pub program: Program,
    pub errors: Vec<Error>,
    pub comments: Vec<crate::lexer::Comment>,
}

pub fn parse(sources: &Sources, file: usize) -> ParseResult {
    let lexed = lex(sources, file);
    let mut p = Parser {
        sources,
        file,
        tokens: lexed.tokens,
        pos: 0,
        errors: lexed.errors,
        next_id: 1,
        last_line: 1,
    };
    let items = p.parse_items();
    ParseResult {
        program: Program { file, items },
        errors: p.errors,
        comments: lexed.comments,
    }
}

struct Parser<'a> {
    sources: &'a Sources,
    file: usize,
    tokens: Vec<Token>,
    pos: usize,
    errors: Vec<Error>,
    next_id: u32,
    last_line: u32,
}

impl<'a> Parser<'a> {
    fn cur(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }
    fn peek(&self, n: usize) -> &Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }
    fn text(&self) -> &'a str {
        &self.sources.file(self.file).text
    }
    fn tok_text(&self, t: &Token) -> String {
        t.text(self.text()).to_string()
    }
    fn advance(&mut self) -> Token {
        let t = self.cur().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        self.last_line = t.line;
        t
    }
    fn at_punct(&self, p: &str) -> bool {
        matches!(&self.cur().kind, Tok::Punct(s) if s == p)
    }
    fn peek_punct(&self, n: usize, p: &str) -> bool {
        matches!(&self.peek(n).kind, Tok::Punct(s) if s == p)
    }
    fn at_kw(&self, k: Kw) -> bool {
        matches!(self.cur().kind, Tok::Kw(x) if x == k)
    }
    fn at_eof(&self) -> bool {
        matches!(self.cur().kind, Tok::Eof)
    }
    fn eat_punct(&mut self, p: &str) -> bool {
        if self.at_punct(p) {
            self.advance();
            true
        } else {
            false
        }
    }
    fn prev_end(&self, fallback: usize) -> usize {
        if self.pos > 0 {
            self.tokens[self.pos - 1].end
        } else {
            fallback
        }
    }
    fn span_from(&self, start: &Token) -> Span {
        let end = if self.pos > 0 { self.tokens[self.pos - 1].end } else { start.end };
        Span::new(self.file, start.start, end)
    }
    fn span_tok(&self, t: &Token) -> Span {
        Span::new(self.file, t.start, t.end)
    }
    fn error(&mut self, span: Span, found: &str, needed: &str) {
        let err = make_error(self.sources, "KRV-E007", &span, found, needed, &[("needed", needed), ("found", found)]);
        self.errors.push(err);
    }
    fn expected(&mut self, needed: &str) {
        let t = self.cur().clone();
        let found = if matches!(t.kind, Tok::Eof) { "end of file".to_string() } else { self.tok_text(&t) };
        let span = self.span_tok(&t);
        self.error(span, &found, needed);
    }
    fn expect_punct(&mut self, p: &str, needed: &str) -> bool {
        if self.eat_punct(p) {
            true
        } else {
            self.expected(needed);
            false
        }
    }
    fn expect_ident(&mut self, needed: &str) -> Option<(String, Span)> {
        if let Tok::Ident(name) = &self.cur().kind {
            let t = self.cur().clone();
            let span = self.span_tok(&t);
            let name = name.clone();
            self.advance();
            Some((name, span))
        } else {
            self.expected(needed);
            None
        }
    }

    /// Accept a name in a position where v1 allows the keyword `from` as an
    /// ordinary field, parameter, local, or binding name. Top-level names,
    /// imports, union variants, and type positions use `expect_ident` instead.
    fn expect_name(&mut self, needed: &str) -> Option<(String, Span)> {
        if crate::v1::enabled() && self.at_kw(Kw::From) {
            let t = self.cur().clone();
            let span = self.span_tok(&t);
            self.advance();
            return Some(("from".to_string(), span));
        }
        self.expect_ident(needed)
    }
    fn new_expr(&mut self, kind: ExprKind, span: Span) -> Expr {
        let id = self.next_id;
        self.next_id += 1;
        Expr { id, kind, span, ty: Type::Error, res: Res::None }
    }

    fn synchronize_stmt(&mut self) {
        while !self.at_eof() {
            if self.at_punct("}") {
                return;
            }
            let t = self.cur().clone();
            if t.line > self.last_line {
                return;
            }
            self.advance();
        }
    }

    // -----------------------------------------------------------------------
    // Top level
    // -----------------------------------------------------------------------

    fn parse_items(&mut self) -> Vec<Item> {
        let mut items = Vec::new();
        let mut seen_non_import = false;
        while !self.at_eof() {
            match &self.cur().kind {
                Tok::Kw(Kw::Import) => {
                    let start = self.cur().clone();
                    if seen_non_import {
                        self.expected("top-level declaration");
                        self.synchronize_stmt();
                        continue;
                    }
                    if let Some(imp) = self.parse_import(&start) {
                        items.push(Item::Import(imp));
                    }
                }
                Tok::Kw(Kw::Type) => {
                    seen_non_import = true;
                    let start = self.cur().clone();
                    if let Some(td) = self.parse_type_decl(&start) {
                        items.push(Item::Type(td));
                    }
                }
                Tok::Kw(Kw::Interface) => {
                    seen_non_import = true;
                    let start = self.cur().clone();
                    if let Some(id) = self.parse_interface_decl(&start) {
                        items.push(Item::Interface(id));
                    }
                }
                Tok::Kw(Kw::Fn) => {
                    seen_non_import = true;
                    let start = self.cur().clone();
                    if let Some(fd) = self.parse_fn_decl(&start) {
                        items.push(Item::Fn(fd));
                    }
                }
                Tok::Kw(Kw::Test) => {
                    seen_non_import = true;
                    let start = self.cur().clone();
                    if let Some(td) = self.parse_test_decl(&start) {
                        items.push(Item::Test(td));
                    }
                }
                Tok::Ident(name) if name == "while" => {
                    seen_non_import = true;
                    let start = self.cur().clone();
                    self.parse_while_stmt(&start);
                }
                _ => {
                    seen_non_import = true;
                    self.expected("top-level declaration");
                    // skip the bad token to make progress
                    if !self.at_eof() {
                        self.advance();
                    }
                    self.synchronize_stmt();
                }
            }
        }
        items
    }

    fn parse_import(&mut self, start: &Token) -> Option<ImportDecl> {
        self.advance(); // import
        let mut names = Vec::new();
        if self.expect_punct("{", "`{`") {
            if self.at_punct("}") {
                self.expected("import name");
            }
            loop {
                if let Some((name, span)) = self.expect_ident("import name") {
                    names.push(NameRef { name, span });
                } else {
                    break;
                }
                if self.eat_punct(",") {
                    if self.at_punct("}") {
                        break;
                    }
                    continue;
                }
                break;
            }
            self.expect_punct("}", "`}`");
        }
        if !self.at_kw(Kw::From) {
            self.expected("`from`");
        } else {
            self.advance();
        }
        let path_token = self.cur().clone();
        let (path, path_raw, path_span) = match &path_token.kind {
            Tok::Str(s) => {
                let raw = self.tok_text(&path_token);
                let span = self.span_tok(&path_token);
                self.advance();
                (s.clone(), raw, span)
            }
            _ => {
                self.expected("import path string");
                self.synchronize_stmt();
                return None;
            }
        };
        let span = self.span_from(start);
        Some(ImportDecl { names, path, path_raw, path_span, span })
    }

    fn parse_type_decl(&mut self, start: &Token) -> Option<TypeDecl> {
        self.advance(); // type
        let Some((name, name_span)) = self.expect_ident("type name") else {
            self.synchronize_stmt();
            return None;
        };
        let type_params = if crate::v1::enabled() && self.at_punct("<") {
            self.parse_type_params(false)
        } else {
            Vec::new()
        };
        if !self.eat_punct("=") {
            self.expected("`=`");
            self.synchronize_stmt();
            return None;
        }
        let kind = if self.at_punct("{") {
            let fields = self.parse_field_list();
            TypeDeclKind::Struct(fields)
        } else if crate::v1::enabled() {
            self.parse_v1_type_rhs()
        } else {
            TypeDeclKind::Union(self.parse_union_variants())
        };
        let span = self.span_from(start);
        // A type declaration ends the line.
        if !self.at_eof() && !self.at_punct("}") && self.cur().line == self.last_line {
            self.expected("newline");
            self.synchronize_stmt();
        }
        Some(TypeDecl { name, name_span, type_params, span, kind })
    }

    /// v1 `type` RHS: a single type or `T | Null` is an alias; any other
    /// top-level `|` declares a union.
    fn parse_v1_type_rhs(&mut self) -> TypeDeclKind {
        let save_pos = self.pos;
        let save_errors = self.errors.len();
        let save_line = self.last_line;
        if let Some(te) = self.parse_type() {
            let at_end = self.at_eof() || self.at_punct("}") || self.cur().line > self.last_line;
            if at_end && !matches!(te.kind, TypeExprKind::Union(_)) {
                return TypeDeclKind::Alias(te);
            }
        }
        self.pos = save_pos;
        self.errors.truncate(save_errors);
        self.last_line = save_line;
        TypeDeclKind::Union(self.parse_union_variants())
    }

    fn parse_union_variants(&mut self) -> Vec<VariantDecl> {
        let mut variants = Vec::new();
        loop {
            let Some((vname, vspan)) = self.expect_ident("variant name") else {
                break;
            };
            let payload = if self.eat_punct("(") {
                let mut tys = Vec::new();
                if !self.at_punct(")") {
                    loop {
                        if let Some(t) = self.parse_type() {
                            tys.push(t);
                        } else {
                            break;
                        }
                        if self.eat_punct(",") {
                            if self.at_punct(")") {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(")", "`)`");
                if tys.is_empty() {
                    // `V()` is not a valid payload form
                    PayloadDecl::Unit
                } else {
                    PayloadDecl::Tuple(tys)
                }
            } else if self.at_punct("{") {
                let fields = self.parse_field_list();
                PayloadDecl::Named(fields)
            } else {
                PayloadDecl::Unit
            };
            let vspan_end = self.prev_end(vspan.end);
            variants.push(VariantDecl {
                name: vname,
                name_span: vspan.clone(),
                payload,
                span: Span::new(self.file, vspan.start, vspan_end),
            });
            if self.eat_punct("|") {
                continue;
            }
            break;
        }
        variants
    }

    fn parse_interface_decl(&mut self, start: &Token) -> Option<InterfaceDecl> {
        self.advance(); // interface
        let Some((name, name_span)) = self.expect_ident("interface name") else {
            self.synchronize_stmt();
            return None;
        };
        let type_params = if self.at_punct("<") {
            self.parse_type_params(false)
        } else {
            Vec::new()
        };
        if !self.at_punct("{") {
            self.expected("interface body `{`");
            self.synchronize_stmt();
            return None;
        }
        let fields = self.parse_field_list();
        let span = self.span_from(start);
        if !self.at_eof() && !self.at_punct("}") && self.cur().line == self.last_line {
            self.expected("newline");
            self.synchronize_stmt();
        }
        Some(InterfaceDecl { name, name_span, type_params, fields, span })
    }

    /// v1 generic parameter list `<T [: Bound[<args>]] , ...>`. Bounds are
    /// parsed only for generic functions; `:` elsewhere is KRV-E007.
    fn parse_type_params(&mut self, allow_bounds: bool) -> Vec<TypeParamDecl> {
        let mut out = Vec::new();
        if !self.eat_punct("<") {
            return out;
        }
        if self.at_punct(">") {
            self.expected("type parameter");
            self.advance();
            return out;
        }
        loop {
            if self.at_eof() || self.at_punct(">") {
                self.expected("type parameter");
                break;
            }
            let Some((name, name_span)) = self.expect_ident("type parameter") else {
                break;
            };
            let mut bound = None;
            if self.at_punct(":") {
                let colon = self.cur().clone();
                if !allow_bounds {
                    let cspan = self.span_tok(&colon);
                    self.error(cspan, ":", "`,` or `>`");
                    self.advance();
                    while !self.at_eof() && !self.at_punct(",") && !self.at_punct(">") {
                        self.advance();
                    }
                } else {
                    self.advance();
                    if let Some((bname, bspan)) = self.expect_ident("interface bound") {
                        let mut bargs = Vec::new();
                        let mut bname_end = bspan.end;
                        if self.at_punct("<") {
                            let (args, end) = self.parse_type_args_required();
                            bargs = args;
                            bname_end = end;
                        }
                        let bspan_full = Span::new(self.file, bspan.start, bname_end);
                        bound = Some(BoundDecl {
                            name: bname,
                            name_span: bspan,
                            args: bargs,
                            span: bspan_full,
                        });
                        if !self.at_punct(",") && !self.at_punct(">") {
                            let t = self.cur().clone();
                            let found = if matches!(t.kind, Tok::Eof) { "end of file".to_string() } else { self.tok_text(&t) };
                            let sp = self.span_tok(&t);
                            self.error(sp, &found, "`,` or `>`");
                            while !self.at_eof() && !self.at_punct(",") && !self.at_punct(">") {
                                self.advance();
                            }
                        }
                    } else {
                        while !self.at_eof() && !self.at_punct(",") && !self.at_punct(">") {
                            self.advance();
                        }
                    }
                }
            }
            let end = self.prev_end(name_span.end);
            out.push(TypeParamDecl {
                name,
                name_span: name_span.clone(),
                bound,
                span: Span::new(self.file, name_span.start, end),
            });
            if self.eat_punct(",") {
                if self.at_punct(">") {
                    self.expected("type parameter");
                    break;
                }
                continue;
            }
            break;
        }
        if !self.at_punct(">") {
            self.expected("`>`");
        } else {
            self.advance();
        }
        out
    }

    /// Type argument list starting at `<`; returns the arguments and the end
    /// offset of the closing `>`. Used in types and bounds.
    fn parse_type_args_required(&mut self) -> (Vec<TypeExpr>, usize) {
        let mut args = Vec::new();
        if !self.eat_punct("<") {
            return (args, self.prev_end(0));
        }
        if self.at_punct(">") {
            let t = self.cur().clone();
            self.advance();
            return (args, t.end);
        }
        loop {
            if let Some(a) = self.parse_type() {
                args.push(a);
            } else {
                break;
            }
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        let end = if self.at_punct(">") {
            let t = self.cur().clone();
            self.advance();
            t.end
        } else {
            self.expected("`>`");
            self.prev_end(0)
        };
        (args, end)
    }

    fn parse_field_list(&mut self) -> Vec<FieldDecl> {
        let mut fields = Vec::new();
        if !self.expect_punct("{", "`{`") {
            return fields;
        }
        if self.at_punct("}") {
            self.expected("field");
        }
        while !self.at_punct("}") && !self.at_eof() {
            let Some((fname, fspan)) = self.expect_name("field name") else {
                break;
            };
            if !self.eat_punct(":") {
                self.expected("`:`");
                break;
            }
            let Some(ty) = self.parse_type() else {
                break;
            };
            let fspan_end = self.prev_end(fspan.end);
            fields.push(FieldDecl {
                name: fname,
                name_span: fspan.clone(),
                ty,
                span: Span::new(self.file, fspan.start, fspan_end),
            });
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        self.expect_punct("}", "`}`");
        fields
    }

    fn parse_fn_decl(&mut self, start: &Token) -> Option<FnDecl> {
        self.advance(); // fn
        let Some((name, name_span)) = self.expect_ident("function name") else {
            self.synchronize_stmt();
            return None;
        };
        let type_params = if crate::v1::enabled() && self.at_punct("<") {
            self.parse_type_params(true)
        } else {
            Vec::new()
        };
        let mut params = Vec::new();
        if self.expect_punct("(", "`(`") {
            while !self.at_punct(")") && !self.at_eof() {
                let Some((pname, pspan)) = self.expect_name("parameter name") else {
                    break;
                };
                if !self.eat_punct(":") {
                    self.expected("`:`");
                    break;
                }
                let Some(pty) = self.parse_type() else {
                    break;
                };
                params.push(Param { name: pname, span: pspan, ty: pty, binding: 0 });
                if self.eat_punct(",") {
                    continue;
                }
                break;
            }
            self.expect_punct(")", "`)`");
        }
        let ret = if self.eat_punct("->") {
            self.parse_type()
        } else {
            None
        };
        let needs = if self.at_kw(Kw::Needs) {
            Some(self.parse_needs())
        } else {
            None
        };
        if !self.at_punct("{") {
            self.expected("function body `{`");
            self.synchronize_stmt();
            return None;
        }
        let body = self.parse_block();
        let span = self.span_from(start);
        Some(FnDecl { name, name_span, type_params, params, ret, needs, body, span })
    }

    fn parse_needs(&mut self) -> NeedsClause {
        let start = self.cur().clone();
        self.advance(); // needs
        let mut caps = Vec::new();
        if self.expect_punct("{", "`{`") {
            if self.at_punct("}") {
                self.expected("capability");
            }
            while !self.at_punct("}") && !self.at_eof() {
                if let Some((cname, cspan)) = self.expect_ident("capability") {
                    caps.push(CapRef { name: cname, span: cspan });
                } else {
                    break;
                }
                if self.eat_punct(",") {
                    continue;
                }
                break;
            }
            self.expect_punct("}", "`}`");
        }
        let span = self.span_from(&start);
        NeedsClause { caps, span }
    }

    fn parse_test_decl(&mut self, start: &Token) -> Option<TestDecl> {
        self.advance(); // test
        let t = self.cur().clone();
        let (name, name_span) = match &t.kind {
            Tok::Str(s) => {
                let span = self.span_tok(&t);
                let s = s.clone();
                self.advance();
                (s, span)
            }
            _ => {
                self.expected("test name string");
                self.synchronize_stmt();
                return None;
            }
        };
        if !self.at_punct("{") {
            self.expected("test body `{`");
            self.synchronize_stmt();
            return None;
        }
        let body = self.parse_block();
        let span = self.span_from(start);
        Some(TestDecl { name, name_span, body, span })
    }

    // -----------------------------------------------------------------------
    // Types
    // -----------------------------------------------------------------------

    fn parse_type(&mut self) -> Option<TypeExpr> {
        let first = self.parse_type_primary()?;
        if !self.at_punct("|") {
            return Some(first);
        }
        let start = first.span.clone();
        let mut parts = vec![first];
        while self.eat_punct("|") {
            if let Some(t) = self.parse_type_primary() {
                parts.push(t);
            } else {
                break;
            }
        }
        let end = self.prev_end(start.end);
        let span = Span::new(self.file, start.start, end);
        if parts.len() == 2 {
            if let TypeExprKind::Named(n) = &parts[1].kind {
                if n == "Null" && !matches!(parts[0].kind, TypeExprKind::Nullable(_)) {
                    return Some(TypeExpr { kind: TypeExprKind::Nullable(Box::new(parts.remove(0))), span });
                }
            }
        }
        Some(TypeExpr { kind: TypeExprKind::Union(parts), span })
    }

    fn parse_type_primary(&mut self) -> Option<TypeExpr> {
        let t = self.cur().clone();
        match &t.kind {
            Tok::Kw(Kw::Fn) if crate::v1::enabled() => self.parse_fn_type(&t),
            Tok::Punct(p) if p == "(" && crate::v1::enabled() => {
                let start = span_start(&t);
                self.advance();
                let inner = self.parse_type();
                let Some(mut inner) = inner else {
                    return None;
                };
                let end = if self.at_punct(")") {
                    let ct = self.cur().clone();
                    self.advance();
                    ct.end
                } else {
                    self.expected("`)`");
                    self.prev_end(start + 1)
                };
                inner.span = Span::new(self.file, start, end);
                Some(inner)
            }
            Tok::Ident(name) => {
                let name = name.clone();
                let span = self.span_tok(&t);
                self.advance();
                if name == "Map" && self.at_punct("<") {
                    self.advance();
                    let mut args = Vec::new();
                    if !self.at_punct(">") {
                        loop {
                            if let Some(a) = self.parse_type() {
                                args.push(a);
                            } else {
                                break;
                            }
                            if self.eat_punct(",") {
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(">", "`>`");
                    let end = self.prev_end(span.end);
                    return Some(TypeExpr { kind: TypeExprKind::Map(args), span: Span::new(self.file, span.start, end) });
                }
                if crate::v1::enabled() && self.at_punct("<") {
                    let (args, end) = self.parse_type_args_required();
                    return Some(TypeExpr {
                        kind: TypeExprKind::Generic { name, name_span: span.clone(), args },
                        span: Span::new(self.file, span.start, end),
                    });
                }
                Some(TypeExpr { kind: TypeExprKind::Named(name), span })
            }
            Tok::Punct(p) if p == "[" => {
                let start = span_start(&t);
                self.advance();
                let inner = self.parse_type();
                let Some(inner) = inner else {
                    return None;
                };
                self.expect_punct("]", "`]`");
                let end = self.prev_end(start + 1);
                Some(TypeExpr { kind: TypeExprKind::List(Box::new(inner)), span: Span::new(self.file, start, end) })
            }
            _ => {
                self.expected("type");
                None
            }
        }
    }

    /// v1 function type: `fn(T, ...) [-> type] [needs { caps }]`.
    fn parse_fn_type(&mut self, start: &Token) -> Option<TypeExpr> {
        self.advance(); // fn
        let mut params = Vec::new();
        if self.expect_punct("(", "`(`") {
            while !self.at_punct(")") && !self.at_eof() {
                let Some(p) = self.parse_type() else {
                    break;
                };
                params.push(p);
                if self.eat_punct(",") {
                    continue;
                }
                break;
            }
            self.expect_punct(")", "`)`");
        }
        let ret = if self.eat_punct("->") {
            self.parse_type().map(Box::new)
        } else {
            None
        };
        let needs = if self.at_kw(Kw::Needs) {
            Some(self.parse_needs())
        } else {
            None
        };
        let end = self.prev_end(start.end);
        Some(TypeExpr {
            kind: TypeExprKind::Fn { params, ret, needs },
            span: Span::new(self.file, start.start, end),
        })
    }

    // -----------------------------------------------------------------------
    // Statements
    // -----------------------------------------------------------------------

    fn parse_block(&mut self) -> Block {
        let lbrace_tok = self.cur().clone();
        let lbrace = self.span_tok(&lbrace_tok);
        self.advance(); // {
        let mut stmts = Vec::new();
        while !self.at_punct("}") && !self.at_eof() {
            let before = self.pos;
            if let Some(s) = self.parse_stmt() {
                stmts.push(s);
            }
            if self.pos == before && !self.at_eof() && !self.at_punct("}") {
                self.advance();
            }
        }
        let rbrace_tok = self.cur().clone();
        let rbrace = self.span_tok(&rbrace_tok);
        if !self.at_punct("}") {
            self.expected("`}`");
        } else {
            self.advance();
        }
        let span = Span::new(self.file, lbrace.start, rbrace.end);
        Block { stmts, span, lbrace, rbrace }
    }

    fn end_stmt(&mut self) {
        if self.at_eof() || self.at_punct("}") {
            return;
        }
        if self.cur().line <= self.last_line {
            // one statement per line
            self.expected("newline");
            self.synchronize_stmt();
        }
    }

    fn parse_stmt(&mut self) -> Option<Stmt> {
        let start = self.cur().clone();
        let stmt = match &self.cur().kind {
            Tok::Kw(Kw::Let) => self.parse_let(&start)?,
            Tok::Kw(Kw::If) => self.parse_if(&start)?,
            Tok::Kw(Kw::For) => self.parse_for(&start)?,
            Tok::Kw(Kw::While) => self.parse_while(&start)?,
            Tok::Kw(Kw::Break) => {
                self.advance();
                Stmt { kind: StmtKind::Break, span: self.span_from(&start) }
            }
            Tok::Kw(Kw::Continue) => {
                self.advance();
                Stmt { kind: StmtKind::Continue, span: self.span_from(&start) }
            }
            Tok::Kw(Kw::Return) => {
                self.advance();
                let val = if !self.at_punct("}") && !self.at_eof() && self.cur().line == self.last_line {
                    Some(self.parse_expr())
                } else {
                    None
                };
                Stmt { kind: StmtKind::Return(val), span: self.span_from(&start) }
            }
            Tok::Kw(Kw::Fail) => {
                self.advance();
                let e = self.parse_expr();
                Stmt { kind: StmtKind::Fail(e), span: self.span_from(&start) }
            }
            Tok::Kw(Kw::Match) => self.parse_match_stmt(&start)?,
            Tok::Ident(name) if name == "while" => {
                self.parse_while_stmt(&start);
                return None;
            }
            Tok::Kw(Kw::Expect) => {
                self.advance();
                let e = self.parse_expr();
                Stmt { kind: StmtKind::Expect { expr: e }, span: self.span_from(&start) }
            }
            Tok::Kw(Kw::ExpectFail) => {
                self.advance();
                let e = self.parse_expr();
                if !self.eat_punct(",") {
                    self.expected("`,`");
                }
                let msg = self.parse_expr();
                Stmt { kind: StmtKind::ExpectFail { expr: e, msg }, span: self.span_from(&start) }
            }
            _ => {
                let e = self.parse_expr();
                if self.at_punct("=") {
                    self.advance();
                    let v = self.parse_expr();
                    Stmt { kind: StmtKind::Assign { target: e, value: v }, span: self.span_from(&start) }
                } else {
                    Stmt { kind: StmtKind::Expr(e), span: self.span_from(&start) }
                }
            }
        };
        self.end_stmt();
        Some(stmt)
    }

    fn parse_let(&mut self, start: &Token) -> Option<Stmt> {
        self.advance(); // let
        let (name, name_span) = self.expect_name("variable name")?;
        let ty = if self.eat_punct(":") {
            self.parse_type()
        } else {
            None
        };
        if !self.eat_punct("=") {
            self.expected("`=`");
            self.synchronize_stmt();
            return None;
        }
        let init = self.parse_expr();
        Some(Stmt {
            kind: StmtKind::Let { name, name_span, binding: 0, ty, init },
            span: self.span_from(start),
        })
    }

    fn parse_if(&mut self, start: &Token) -> Option<Stmt> {
        self.advance(); // if
        let cond = self.parse_expr_no_struct();
        if !self.at_punct("{") {
            self.expected("`{`");
        }
        let then_block = self.parse_block();
        let else_branch = if self.at_kw(Kw::Else) {
            self.advance();
            if self.at_kw(Kw::If) {
                let s = self.cur().clone();
                Some(ElseBranch::If(Box::new(self.parse_if(&s)?)))
            } else {
                if !self.at_punct("{") {
                    self.expected("`{`");
                }
                Some(ElseBranch::Block(self.parse_block()))
            }
        } else {
            None
        };
        Some(Stmt {
            kind: StmtKind::If { cond, then_block, else_branch },
            span: self.span_from(start),
        })
    }

    fn parse_for(&mut self, start: &Token) -> Option<Stmt> {
        self.advance(); // for
        let var = match &self.cur().kind {
            Tok::Ident(name) if name == "_" => {
                self.advance();
                None
            }
            Tok::Ident(name) => {
                let name = name.clone();
                let span = self.span_tok(&self.cur().clone());
                self.advance();
                Some((name, span, 0u32))
            }
            Tok::Kw(Kw::From) if crate::v1::enabled() => {
                let span = self.span_tok(&self.cur().clone());
                self.advance();
                Some(("from".to_string(), span, 0u32))
            }
            _ => {
                self.expected("loop variable");
                None
            }
        };
        if !self.at_kw(Kw::In) {
            self.expected("`in`");
        } else {
            self.advance();
        }
        let first = self.parse_expr_no_struct();
        let iter = if self.at_punct("..") {
            let op = self.cur().clone();
            let op_span = self.span_tok(&op);
            self.advance();
            let end = self.parse_expr_no_struct();
            ForIter::Range { start: first, end, op_span }
        } else {
            ForIter::List(first)
        };
        if !self.at_punct("{") {
            self.expected("`{`");
        }
        let body = self.parse_block();
        Some(Stmt {
            kind: StmtKind::For { var, iter, body },
            span: self.span_from(start),
        })
    }

    fn parse_while(&mut self, start: &Token) -> Option<Stmt> {
        self.advance(); // while
        let cond = self.parse_expr_no_struct();
        if !self.at_punct("{") {
            self.expected("`{`");
        }
        let body = self.parse_block();
        Some(Stmt {
            kind: StmtKind::While { cond, body },
            span: self.span_from(start),
        })
    }

    fn parse_while_stmt(&mut self, start: &Token) {
        let span = self.span_tok(start);
        let found = self.tok_text(start);
        let needed = "for";
        let err = make_error(self.sources, "KRV-E344", &span, &found, needed, &[]);
        self.errors.push(err);
        self.advance(); // while
        let mut parens = 0usize;
        let mut brackets = 0usize;
        let mut prev_line = start.line;
        let mut prev_continues = true;
        loop {
            if self.at_eof() {
                break;
            }
            let at_top = parens == 0 && brackets == 0;
            if at_top && self.at_punct("{") {
                self.skip_balanced_block();
                break;
            }
            let t = self.cur().clone();
            if at_top && t.line > prev_line {
                if self.at_punct("}") {
                    break;
                }
                if !prev_continues && !self.continues_while_header(&t) {
                    break;
                }
            }
            match &t.kind {
                Tok::Punct(p) if p == "(" => parens += 1,
                Tok::Punct(p) if p == ")" => parens = parens.saturating_sub(1),
                Tok::Punct(p) if p == "[" => brackets += 1,
                Tok::Punct(p) if p == "]" => brackets = brackets.saturating_sub(1),
                _ => {}
            }
            prev_continues = self.continues_while_header(&t);
            prev_line = t.line;
            self.advance();
        }
        self.end_stmt();
    }

    fn continues_while_header(&self, t: &Token) -> bool {
        match &t.kind {
            Tok::Kw(Kw::And | Kw::Or | Kw::Not) => true,
            Tok::Punct(p) => matches!(
                p.as_str(),
                "==" | "!=" | "<" | "<=" | ">" | ">=" | "+" | "-" | "*" | "/" | "%" | "." | "," | "=" | "=>" | "(" | "["
            ),
            _ => false,
        }
    }

    fn skip_balanced_block(&mut self) {
        let mut depth = 0usize;
        while !self.at_eof() {
            if self.at_punct("{") {
                depth += 1;
            } else if self.at_punct("}") {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    self.advance();
                    return;
                }
            }
            self.advance();
        }
    }

    fn parse_match_stmt(&mut self, start: &Token) -> Option<Stmt> {
        self.advance(); // match
        let scrutinee = self.parse_expr_no_struct();
        if !self.eat_punct("{") {
            self.expected("`{`");
        }
        let arms = self.parse_match_arms(crate::v1::enabled());
        Some(Stmt { kind: StmtKind::Match { scrutinee, arms }, span: self.span_from(start) })
    }

    fn parse_match_arms(&mut self, in_stmt: bool) -> Vec<MatchArm> {
        let mut arms = Vec::new();
        while !self.at_punct("}") && !self.at_eof() {
            let arm_start = self.cur().clone();
            let pat = self.parse_pat();
            if !self.eat_punct("=>") {
                self.expected("`=>`");
                self.synchronize_stmt();
                if self.at_punct("}") || self.at_eof() {
                    break;
                }
                continue;
            }
            let body = self.parse_arm_body(in_stmt);
            let span = self.span_from(&arm_start);
            arms.push(MatchArm { pat, body, span });
            if self.eat_punct(",") {
                continue;
            }
            if self.at_punct("}") || self.at_eof() {
                break;
            }
            if self.cur().line > self.last_line {
                continue;
            }
            self.expected("`,`");
            break;
        }
        if arms.is_empty() {
            self.expected("match arm");
        }
        self.expect_punct("}", "`}`");
        arms
    }

    fn parse_arm_body(&mut self, in_stmt: bool) -> ArmBody {
        if in_stmt
            && crate::v1::enabled()
            && (self.at_kw(Kw::Return) || self.at_kw(Kw::Fail) || self.at_kw(Kw::If))
        {
            return self.parse_match_arm_stmt();
        }
        if self.at_punct("{") {
            // A map literal starts with '{' followed by a string and ':'; otherwise it is a block.
            let looks_map = matches!(self.peek(1).kind, Tok::Str(_)) && self.peek_punct(2, ":");
            if !looks_map {
                return ArmBody::Block(self.parse_block());
            }
        }
        ArmBody::Expr(self.parse_expr())
    }

    fn parse_match_arm_stmt(&mut self) -> ArmBody {
        let start = self.cur().clone();
        let stmt = match &start.kind {
            Tok::Kw(Kw::If) => self.parse_if(&start),
            Tok::Kw(Kw::Fail) => {
                self.advance();
                let e = self.parse_expr();
                Some(Stmt { kind: StmtKind::Fail(e), span: self.span_from(&start) })
            }
            _ => {
                self.advance(); // return
                let val = if !self.at_punct(",")
                    && !self.at_punct("}")
                    && !self.at_eof()
                    && self.cur().line == self.last_line
                {
                    Some(self.parse_expr())
                } else {
                    None
                };
                Some(Stmt { kind: StmtKind::Return(val), span: self.span_from(&start) })
            }
        };
        let span = match &stmt {
            Some(s) => s.span.clone(),
            None => self.span_from(&start),
        };
        ArmBody::Block(Block {
            stmts: stmt.into_iter().collect(),
            lbrace: Span::new(self.file, span.start, span.start),
            rbrace: Span::new(self.file, span.end, span.end),
            span,
        })
    }

    fn parse_pat(&mut self) -> Pat {
        let t = self.cur().clone();
        let span = self.span_tok(&t);
        match &t.kind {
            Tok::Ident(name) if name == "_" => {
                self.advance();
                Pat { kind: PatKind::Wildcard, span }
            }
            Tok::Ident(name) => {
                let name = name.clone();
                self.advance();
                if crate::v1::enabled() && self.at_punct("<") {
                    let lt = self.cur().clone();
                    let lspan = self.span_tok(&lt);
                    self.error(lspan, "<", "pattern type name without type arguments");
                    // Skip the written type arguments for recovery.
                    let mut depth = 0usize;
                    while !self.at_eof() {
                        if self.at_punct("<") {
                            depth += 1;
                        } else if self.at_punct(">") {
                            depth = depth.saturating_sub(1);
                            self.advance();
                            if depth == 0 {
                                break;
                            }
                            continue;
                        }
                        self.advance();
                    }
                }
                if self.at_punct(".") {
                    self.advance();
                    let (variant, variant_span) = match self.expect_ident("variant name") {
                        Some(v) => v,
                        None => return Pat { kind: PatKind::Wildcard, span },
                    };
                    let payload = if self.eat_punct("(") {
                        let mut pats = Vec::new();
                        if !self.at_punct(")") {
                            loop {
                                pats.push(self.parse_pat());
                                if self.eat_punct(",") {
                                    if self.at_punct(")") {
                                        break;
                                    }
                                    continue;
                                }
                                break;
                            }
                        }
                        self.expect_punct(")", "`)`");
                        PatPayload::Tuple(pats)
                    } else if self.eat_punct("{") {
                        let mut fields = Vec::new();
                        while !self.at_punct("}") && !self.at_eof() {
                            let Some((fname, fspan)) = self.expect_name("field name") else {
                                break;
                            };
                            if self.eat_punct(":") {
                                let p = self.parse_pat();
                                fields.push((fname, fspan, p));
                            } else {
                                let bind_span = fspan.clone();
                                fields.push((
                                    fname.clone(),
                                    fspan,
                                    Pat {
                                        kind: PatKind::Binding { name: fname, binding: 0 },
                                        span: bind_span,
                                    },
                                ));
                            }
                            if self.eat_punct(",") {
                                continue;
                            }
                            break;
                        }
                        self.expect_punct("}", "`}`");
                        PatPayload::Named(fields)
                    } else {
                        PatPayload::Unit
                    };
                    let end = self.prev_end(variant_span.end);
                    Pat {
                        kind: PatKind::Variant {
                            ty: name,
                            ty_span: span.clone(),
                            variant,
                            variant_span,
                            payload,
                            res: PatRes::default(),
                        },
                        span: Span::new(self.file, span.start, end),
                    }
                } else {
                    Pat { kind: PatKind::Binding { name, binding: 0 }, span }
                }
            }
            Tok::Int(n) => {
                let n = *n;
                self.advance();
                Pat { kind: PatKind::Int(n), span }
            }
            Tok::Float(x) if crate::v1::enabled() => {
                let x = *x;
                self.advance();
                Pat { kind: PatKind::Float(x), span }
            }
            Tok::FloatBad if crate::v1::enabled() => {
                self.advance();
                Pat { kind: PatKind::Wildcard, span }
            }
            Tok::Str(s) => {
                let s = s.clone();
                self.advance();
                Pat { kind: PatKind::Str(s), span }
            }
            Tok::Kw(Kw::True) => {
                self.advance();
                Pat { kind: PatKind::Bool(true), span }
            }
            Tok::Kw(Kw::False) => {
                self.advance();
                Pat { kind: PatKind::Bool(false), span }
            }
            Tok::Kw(Kw::Null) => {
                self.advance();
                Pat { kind: PatKind::Null, span }
            }
            Tok::Kw(Kw::From) if crate::v1::enabled() => {
                self.advance();
                Pat { kind: PatKind::Binding { name: "from".to_string(), binding: 0 }, span }
            }
            Tok::Punct(p) if p == "-" => {
                self.advance();
                if let Tok::Int(n) = self.cur().kind {
                    self.advance();
                    Pat { kind: PatKind::Int(-n), span: self.span_from(&t) }
                } else if let Tok::Float(x) = self.cur().kind {
                    if crate::v1::enabled() {
                        self.advance();
                        Pat { kind: PatKind::Float(-x), span: self.span_from(&t) }
                    } else {
                        self.expected("integer literal");
                        Pat { kind: PatKind::Wildcard, span }
                    }
                } else if self.cur().kind == Tok::FloatBad {
                    self.advance();
                    Pat { kind: PatKind::Wildcard, span: self.span_from(&t) }
                } else {
                    self.expected("integer literal");
                    Pat { kind: PatKind::Wildcard, span }
                }
            }
            _ => {
                self.expected("pattern");
                if !self.at_eof() && !self.at_punct("}") {
                    self.advance();
                }
                Pat { kind: PatKind::Wildcard, span }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Expressions
    // -----------------------------------------------------------------------

    fn parse_expr(&mut self) -> Expr {
        self.parse_bp(0, false)
    }

    fn parse_expr_no_struct(&mut self) -> Expr {
        self.parse_bp(0, true)
    }

    fn parse_bp(&mut self, min_bp: u8, no_struct: bool) -> Expr {
        let mut lhs = self.parse_unary(no_struct);
        loop {
            if self.at_punct("..") {
                // Ranges exist only in for headers; handled by parse_for.
                break;
            }
            if crate::v1::enabled() && self.at_punct("??") {
                // Right-associative, below `or`.
                let (l_bp, r_bp) = (2u8, 2u8);
                if l_bp < min_bp {
                    break;
                }
                self.advance();
                let rhs = self.parse_bp(r_bp, no_struct);
                let span = Span::new(self.file, lhs.span.start, rhs.span.end);
                lhs = self.new_expr(ExprKind::Coalesce { left: Box::new(lhs), right: Box::new(rhs) }, span);
                continue;
            }
            let Some((op, l_bp, r_bp)) = self.infix_op() else { break };
            if l_bp < min_bp {
                break;
            }
            self.advance();
            let rhs = self.parse_bp(r_bp, no_struct);
            let span = Span::new(self.file, lhs.span.start, rhs.span.end);
            lhs = self.new_expr(ExprKind::Binary { op, left: Box::new(lhs), right: Box::new(rhs) }, span);
        }
        if crate::v1::enabled() && min_bp == 0 && self.at_punct("?") {
            // `cond := coalesce ( "?" expr ":" cond )?`; the then branch is a
            // full expression and the else branch is a conditional.
            let q = self.cur().clone();
            self.advance();
            let then_expr = self.parse_bp(0, no_struct);
            let else_expr = if self.eat_punct(":") {
                self.parse_bp(0, no_struct)
            } else {
                self.expected("`:`");
                let s = self.prev_end(q.end);
                self.new_expr(ExprKind::Error, Span::new(self.file, s, s))
            };
            let end = else_expr.span.end.max(then_expr.span.end).max(q.end);
            let span = Span::new(self.file, lhs.span.start, end);
            lhs = self.new_expr(
                ExprKind::Cond {
                    cond: Box::new(lhs),
                    then_expr: Box::new(then_expr),
                    else_expr: Box::new(else_expr),
                },
                span,
            );
        }
        lhs
    }

    fn infix_op(&self) -> Option<(BinOp, u8, u8)> {
        let (op, prec) = match &self.cur().kind {
            Tok::Kw(Kw::Or) => (BinOp::Or, 2),
            Tok::Kw(Kw::And) => (BinOp::And, 3),
            Tok::Punct(p) if p == "==" => (BinOp::Eq, 4),
            Tok::Punct(p) if p == "!=" => (BinOp::Ne, 4),
            Tok::Punct(p) if p == "<" => (BinOp::Lt, 5),
            Tok::Punct(p) if p == "<=" => (BinOp::Le, 5),
            Tok::Punct(p) if p == ">" => (BinOp::Gt, 5),
            Tok::Punct(p) if p == ">=" => (BinOp::Ge, 5),
            Tok::Punct(p) if p == "+" => (BinOp::Add, 6),
            Tok::Punct(p) if p == "-" => (BinOp::Sub, 6),
            Tok::Punct(p) if p == "*" => (BinOp::Mul, 7),
            Tok::Punct(p) if p == "/" => (BinOp::Div, 7),
            Tok::Punct(p) if p == "%" => (BinOp::Mod, 7),
            _ => return None,
        };
        Some((op, prec * 2, prec * 2 + 1))
    }

    fn parse_unary(&mut self, no_struct: bool) -> Expr {
        let t = self.cur().clone();
        if self.at_punct("-") || self.at_punct("!") {
            // lone `!` is not a Kriv token; lexer already reported it.
            if self.at_punct("-") {
                self.advance();
                let e = self.parse_unary(no_struct);
                let span = Span::new(self.file, t.start, e.span.end);
                return self.new_expr(ExprKind::Unary { op: UnOp::Neg, expr: Box::new(e) }, span);
            }
        }
        if self.at_kw(Kw::Not) {
            self.advance();
            let e = self.parse_unary(no_struct);
            let span = Span::new(self.file, t.start, e.span.end);
            return self.new_expr(ExprKind::Unary { op: UnOp::Not, expr: Box::new(e) }, span);
        }
        if self.at_kw(Kw::Try) {
            let kw_span = self.span_tok(&t);
            self.advance();
            let e = self.parse_unary(no_struct);
            let span = Span::new(self.file, t.start, e.span.end);
            return self.new_expr(ExprKind::Try { kw_span, expr: Box::new(e) }, span);
        }
        self.parse_postfix(no_struct)
    }

    fn parse_postfix(&mut self, no_struct: bool) -> Expr {
        let mut e = self.parse_primary(no_struct);
        loop {
            if crate::v1::enabled() && self.at_punct("?.") {
                let q = self.cur().clone();
                self.advance();
                let member = match &self.cur().kind {
                    Tok::Ident(name) => Some(name.clone()),
                    Tok::Kw(Kw::From) if crate::v1::enabled() => Some("from".to_string()),
                    _ => None,
                };
                if let Some(name) = member {
                    let name_tok = self.cur().clone();
                    self.advance();
                    let member_span = Span::new(self.file, q.start + 1, name_tok.end);
                    if self.at_punct("(") {
                        self.advance();
                        let args = self.parse_args();
                        let end = self.prev_end(name_tok.end);
                        let span = Span::new(self.file, e.span.start, end);
                        e = self.new_expr(
                            ExprKind::SafeCall { base: Box::new(e), name, member_span, args },
                            span,
                        );
                    } else {
                        let span = Span::new(self.file, e.span.start, name_tok.end);
                        e = self.new_expr(
                            ExprKind::SafeField { base: Box::new(e), name, member_span },
                            span,
                        );
                    }
                } else if self.at_punct("[") {
                    self.advance();
                    let idx = self.parse_bp(0, false);
                    let close_span_end = if self.at_punct("]") {
                        let t = self.cur().clone();
                        self.advance();
                        t.end
                    } else {
                        self.expected("`]`");
                        self.prev_end(q.end)
                    };
                    let span = Span::new(self.file, e.span.start, close_span_end);
                    e = self.new_expr(
                        ExprKind::SafeIndex { base: Box::new(e), index: Box::new(idx) },
                        span,
                    );
                } else {
                    self.expected("member name or `[`");
                    break;
                }
            } else if self.at_punct(".") {
                let dot = self.cur().clone();
                self.advance();
                let Some((name, name_span)) = self.expect_name("member name") else {
                    break;
                };
                let member_span = Span::new(self.file, dot.start, name_span.end);
                let span = Span::new(self.file, e.span.start, name_span.end);
                e = self.new_expr(
                    ExprKind::Field { base: Box::new(e), name, member_span },
                    span,
                );
            } else if self.at_punct("(") {
                self.advance();
                let args = self.parse_args();
                let end = self.prev_end(e.span.end);
                let span = Span::new(self.file, e.span.start, end);
                e = self.new_expr(ExprKind::Call { callee: Box::new(e), args }, span);
            } else if self.at_punct("[") {
                self.advance();
                let idx = self.parse_bp(0, false);
                let close_span_end = if self.at_punct("]") {
                    let t = self.cur().clone();
                    self.advance();
                    t.end
                } else {
                    self.expected("`]`");
                    self.prev_end(e.span.end)
                };
                let span = Span::new(self.file, e.span.start, close_span_end);
                e = self.new_expr(ExprKind::Index { base: Box::new(e), index: Box::new(idx) }, span);
            } else {
                break;
            }
        }
        e
    }

    fn parse_args(&mut self) -> Vec<Expr> {
        let mut args = Vec::new();
        while !self.at_punct(")") && !self.at_eof() {
            let before = self.pos;
            args.push(self.parse_expr());
            if self.eat_punct(",") {
                continue;
            }
            if self.pos == before {
                self.advance();
            }
            break;
        }
        self.expect_punct(")", "`)`");
        args
    }

    fn parse_primary(&mut self, no_struct: bool) -> Expr {
        let t = self.cur().clone();
        let span = self.span_tok(&t);
        match &t.kind {
            Tok::Int(n) => {
                let n = *n;
                self.advance();
                self.new_expr(ExprKind::Int(n), span)
            }
            Tok::Float(x) if crate::v1::enabled() => {
                let x = *x;
                self.advance();
                self.new_expr(ExprKind::Float(x), span)
            }
            Tok::FloatBad if crate::v1::enabled() => {
                self.advance();
                self.new_expr(ExprKind::Error, span)
            }
            Tok::Str(s) => {
                let s = s.clone();
                self.advance();
                self.new_expr(ExprKind::Str(s), span)
            }
            Tok::Kw(Kw::True) => {
                self.advance();
                self.new_expr(ExprKind::Bool(true), span)
            }
            Tok::Kw(Kw::False) => {
                self.advance();
                self.new_expr(ExprKind::Bool(false), span)
            }
            Tok::Kw(Kw::Null) => {
                self.advance();
                self.new_expr(ExprKind::Null, span)
            }
            Tok::Ident(name) => {
                let name = name.clone();
                self.advance();
                // v1 generic type arguments: `<...>` starts type arguments only
                // when the complete list is followed by `{` or `.`.
                let mut type_args: Option<Vec<TypeExpr>> = None;
                let mut qualifier_end = span.end;
                if crate::v1::enabled() && self.at_punct("<") {
                    let save_pos = self.pos;
                    let save_errors = self.errors.len();
                    let save_line = self.last_line;
                    self.advance(); // <
                    let mut args = Vec::new();
                    let mut ok = true;
                    if self.at_punct(">") {
                        ok = false;
                    }
                    while ok {
                        match self.parse_type() {
                            Some(a) => args.push(a),
                            None => {
                                ok = false;
                                break;
                            }
                        }
                        if self.eat_punct(",") {
                            continue;
                        }
                        break;
                    }
                    if ok && !self.at_punct(">") {
                        ok = false;
                    }
                    if ok {
                        let gt = self.cur().clone();
                        self.advance();
                        qualifier_end = gt.end;
                    }
                    if ok && (self.at_punct("{") || self.at_punct(".")) && !args.is_empty() {
                        type_args = Some(args);
                    } else {
                        self.pos = save_pos;
                        self.errors.truncate(save_errors);
                        self.last_line = save_line;
                    }
                }
                if let Some(args) = type_args {
                    if !no_struct && self.at_punct("{") {
                        return self.parse_struct_lit_args(name, span, args);
                    }
                    if self.at_punct(".")
                        && matches!(self.peek(1).kind, Tok::Ident(_))
                        && self.peek_punct(2, "{")
                    {
                        self.advance(); // .
                        let vtok = self.cur().clone();
                        let variant = match &vtok.kind {
                            Tok::Ident(v) => v.clone(),
                            _ => String::new(),
                        };
                        let variant_span = self.span_tok(&vtok);
                        self.advance();
                        let (fields, order) = self.parse_variant_fields();
                        let end = self.prev_end(variant_span.end);
                        let payload = VariantLitPayload { kind: VariantLitKind::Named(fields), order };
                        return self.new_expr(
                            ExprKind::VariantLit {
                                ty: name,
                                ty_span: span.clone(),
                                type_args: args,
                                variant,
                                variant_span,
                                payload,
                            },
                            Span::new(self.file, span.start, end),
                        );
                    }
                    return self.new_expr(
                        ExprKind::GenericName { name, name_span: span.clone(), type_args: args },
                        Span::new(self.file, span.start, qualifier_end),
                    );
                }
                // Struct literal: Name { field: value, ... }
                if !no_struct && self.at_punct("{") {
                    return self.parse_struct_lit(name, span);
                }
                // Variant named literal: Type.Variant { field: value, ... }
                if !no_struct
                    && self.at_punct(".")
                    && matches!(self.peek(1).kind, Tok::Ident(_))
                    && self.peek_punct(2, "{")
                {
                    self.advance(); // .
                    let vtok = self.cur().clone();
                    let variant = match &vtok.kind {
                        Tok::Ident(v) => v.clone(),
                        _ => String::new(),
                    };
                    let variant_span = self.span_tok(&vtok);
                    self.advance();
                    let (fields, order) = self.parse_variant_fields();
                    let end = self.prev_end(variant_span.end);
                    let payload = VariantLitPayload { kind: VariantLitKind::Named(fields), order };
                    return self.new_expr(
                        ExprKind::VariantLit {
                            ty: name,
                            ty_span: span.clone(),
                            type_args: Vec::new(),
                            variant,
                            variant_span,
                            payload,
                        },
                        Span::new(self.file, span.start, end),
                    );
                }
                self.new_expr(ExprKind::Name(name), span)
            }
            Tok::Kw(Kw::From) if crate::v1::enabled() => {
                self.advance();
                self.new_expr(ExprKind::Name("from".to_string()), span)
            }
            Tok::Punct(p) if p == "(" => {
                self.advance();
                let inner = self.parse_bp(0, false);
                let end = if self.at_punct(")") {
                    let ct = self.cur().clone();
                    self.advance();
                    ct.end
                } else {
                    self.expected("`)`");
                    self.prev_end(span.end)
                };
                self.new_expr(ExprKind::Paren(Box::new(inner)), Span::new(self.file, span.start, end))
            }
            Tok::Punct(p) if p == "[" => {
                self.advance();
                let mut items = Vec::new();
                while !self.at_punct("]") && !self.at_eof() {
                    let before = self.pos;
                    items.push(self.parse_expr());
                    if self.eat_punct(",") {
                        continue;
                    }
                    if self.pos == before {
                        self.advance();
                    }
                    break;
                }
                let end = if self.at_punct("]") {
                    let ct = self.cur().clone();
                    self.advance();
                    ct.end
                } else {
                    self.expected("`]`");
                    self.prev_end(span.end)
                };
                self.new_expr(ExprKind::List(items), Span::new(self.file, span.start, end))
            }
            Tok::Punct(p) if p == "{" => {
                self.advance();
                let mut entries = Vec::new();
                while !self.at_punct("}") && !self.at_eof() {
                    let kt = self.cur().clone();
                    let key = match &kt.kind {
                        Tok::Str(s) => {
                            let s = s.clone();
                            self.advance();
                            s
                        }
                        _ => {
                            self.expected("string literal key");
                            self.advance();
                            continue;
                        }
                    };
                    let key_span = self.span_tok(&kt);
                    if !self.eat_punct(":") {
                        self.expected("`:`");
                        break;
                    }
                    let val = self.parse_expr();
                    entries.push((key, key_span, val));
                    if self.eat_punct(",") {
                        continue;
                    }
                    break;
                }
                let end = if self.at_punct("}") {
                    let ct = self.cur().clone();
                    self.advance();
                    ct.end
                } else {
                    self.expected("`}`");
                    self.prev_end(span.end)
                };
                self.new_expr(ExprKind::Map(entries), Span::new(self.file, span.start, end))
            }
            Tok::Kw(Kw::Match) => {
                self.advance();
                let scrutinee = self.parse_expr_no_struct();
                if !self.eat_punct("{") {
                    self.expected("`{`");
                }
                let arms = self.parse_match_arms(false);
                let end = self.prev_end(span.end);
                self.new_expr(
                    ExprKind::Match { scrutinee: Box::new(scrutinee), arms },
                    Span::new(self.file, span.start, end),
                )
            }
            Tok::Kw(Kw::Fn) if crate::v1::enabled() => {
                if self.peek_punct(1, "(") {
                    self.parse_lambda(&t)
                } else {
                    self.expected("anonymous function `fn(...)`");
                    self.advance();
                    self.new_expr(ExprKind::Error, span)
                }
            }
            _ => {
                self.expected("expression");
                if !self.at_eof() && !self.at_punct("}") && !self.at_punct(")") && !self.at_punct("]") && !self.at_punct(",") {
                    self.advance();
                }
                self.new_expr(ExprKind::Error, span)
            }
        }
    }

    /// v1 lambda: `fn(p: T, ...) [-> R] { body }`. A `needs` token after the
    /// signature is KRV-E007; the clause is parsed and dropped for recovery.
    fn parse_lambda(&mut self, start: &Token) -> Expr {
        self.advance(); // fn
        let mut params = Vec::new();
        if self.expect_punct("(", "`(`") {
            while !self.at_punct(")") && !self.at_eof() {
                let Some((name, name_span)) = self.expect_name("parameter name") else {
                    break;
                };
                if !self.eat_punct(":") {
                    self.expected("`:`");
                    while !self.at_punct(",") && !self.at_punct(")") && !self.at_punct("{") && !self.at_eof() {
                        self.advance();
                    }
                    if self.eat_punct(",") {
                        continue;
                    }
                    break;
                }
                let Some(ty) = self.parse_type() else {
                    break;
                };
                params.push(LambdaParam { name, name_span, ty, binding: 0 });
                if self.eat_punct(",") {
                    continue;
                }
                break;
            }
            self.expect_punct(")", "`)`");
        }
        let ret = if self.eat_punct("->") {
            self.parse_type()
        } else {
            None
        };
        if self.at_kw(Kw::Needs) {
            let nt = self.cur().clone();
            let nspan = self.span_tok(&nt);
            self.error(nspan, "needs", "`{`");
            let _ = self.parse_needs();
        }
        let body = if self.at_punct("{") {
            self.parse_block()
        } else {
            self.expected("function body `{`");
            let s = self.span_tok(&self.cur().clone());
            Block {
                stmts: Vec::new(),
                span: s.clone(),
                lbrace: Span::new(self.file, s.start, s.start),
                rbrace: Span::new(self.file, s.end, s.end),
            }
        };
        let end = self.prev_end(start.end);
        self.new_expr(
            ExprKind::Lambda(LambdaExpr { params, ret, body }),
            Span::new(self.file, start.start, end),
        )
    }

    fn parse_struct_lit(&mut self, name: String, name_span: Span) -> Expr {
        self.parse_struct_lit_args(name, name_span, Vec::new())
    }

    fn parse_struct_lit_args(&mut self, name: String, name_span: Span, type_args: Vec<TypeExpr>) -> Expr {
        self.advance(); // {
        let mut fields = Vec::new();
        if self.at_punct("}") {
            self.expected("field");
        }
        while !self.at_punct("}") && !self.at_eof() {
            let Some((fname, fspan)) = self.expect_name("field name") else {
                break;
            };
            if !self.eat_punct(":") {
                self.expected("`:`");
                break;
            }
            let val = self.parse_expr();
            fields.push((fname, fspan, val));
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        let end = if self.at_punct("}") {
            let ct = self.cur().clone();
            self.advance();
            ct.end
        } else {
            self.expected("`}`");
            self.prev_end(name_span.end)
        };
        self.new_expr(
            ExprKind::StructLit { name, name_span: name_span.clone(), type_args, fields },
            Span::new(self.file, name_span.start, end),
        )
    }

    fn parse_variant_fields(&mut self) -> (Vec<(String, Span, Expr)>, Vec<usize>) {
        self.advance(); // {
        let mut fields = Vec::new();
        if self.at_punct("}") {
            self.expected("field");
        }
        while !self.at_punct("}") && !self.at_eof() {
            let Some((fname, fspan)) = self.expect_name("field name") else {
                break;
            };
            if !self.eat_punct(":") {
                self.expected("`:`");
                break;
            }
            let val = self.parse_expr();
            fields.push((fname, fspan, val));
            if self.eat_punct(",") {
                continue;
            }
            break;
        }
        self.expect_punct("}", "`}`");
        let order = (0..fields.len()).collect();
        (fields, order)
    }
}

fn span_start(t: &Token) -> usize {
    t.start
}
