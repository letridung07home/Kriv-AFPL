//! Canonical Kriv formatter: one layout, no wrapping, no column alignment.

use crate::ast::*;
use crate::lexer::Comment;

pub fn format_program(program: &Program, comments: &[Comment], sources: &Sources) -> String {
    let mut f = Formatter {
        comments: comments.to_vec(),
        emitted: vec![false; comments.len()],
        sources,
    };
    let mut out = String::new();
    for (i, item) in program.items.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let line = f.start_line(item_span(item));
        f.emit_comments_before(line, 0, &mut out);
        f.fmt_item(item, &mut out);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    // Remaining standalone comments at end of file.
    let remaining: Vec<Comment> = f
        .comments
        .iter()
        .enumerate()
        .filter(|(i, _)| !f.emitted[*i])
        .map(|(_, c)| c.clone())
        .collect();
    if !remaining.is_empty() {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        for c in remaining {
            out.push_str(c.text.trim_end());
            out.push('\n');
        }
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

struct Formatter<'a> {
    comments: Vec<Comment>,
    emitted: Vec<bool>,
    sources: &'a Sources,
}

fn indent_str(level: usize) -> String {
    "  ".repeat(level)
}

fn item_span(item: &Item) -> &Span {
    match item {
        Item::Import(i) => &i.span,
        Item::Type(t) => &t.span,
        Item::Interface(i) => &i.span,
        Item::Fn(f) => &f.span,
        Item::Test(t) => &t.span,
    }
}

impl<'a> Formatter<'a> {
    fn start_line(&self, span: &Span) -> u32 {
        if span.file < self.sources.files.len() {
            self.sources.pos(span).0
        } else {
            0
        }
    }

    fn end_line(&self, span: &Span) -> u32 {
        if span.file < self.sources.files.len() {
            self.sources.files[span.file].pos(span.end).0
        } else {
            0
        }
    }

    /// Append any trailing comment from the given source line after the current output line.
    fn append_trailing(&mut self, line: u32, out: &mut String) {
        if line == 0 {
            return;
        }
        for i in 0..self.comments.len() {
            if !self.emitted[i] && self.comments[i].trailing && self.comments[i].line == line {
                self.emitted[i] = true;
                out.push_str("  ");
                out.push_str(self.comments[i].text.trim_end());
            }
        }
    }

    fn finish_stmt(&mut self, span: &Span, out: &mut String) {
        let line = self.end_line(span);
        self.append_trailing(line, out);
        out.push('\n');
    }

    fn emit_comments_before(&mut self, line: u32, level: usize, out: &mut String) {
        let pad = indent_str(level);
        for i in 0..self.comments.len() {
            if !self.emitted[i] && self.comments[i].line < line {
                self.emitted[i] = true;
                out.push_str(&pad);
                out.push_str(self.comments[i].text.trim_end());
                out.push('\n');
            }
        }
    }

    fn fmt_item(&mut self, item: &Item, out: &mut String) {
        match item {
            Item::Import(imp) => {
                let mut names: Vec<String> = imp.names.iter().map(|n| n.name.clone()).collect();
                names.sort();
                names.dedup();
                out.push_str(&format!("import {{ {} }} from {}", names.join(", "), imp.path_raw));
            }
            Item::Type(td) => self.fmt_type_decl(td, out),
            Item::Interface(id) => self.fmt_interface(id, out),
            Item::Fn(fd) => self.fmt_fn(fd, out),
            Item::Test(td) => {
                out.push_str(&format!("test {} {{", quote_string(&td.name)));
                self.fmt_block_lines(&td.body, 1, out);
                out.push('}');
            }
        }
    }

    fn fmt_type_params(&self, tps: &[TypeParamDecl]) -> String {
        if tps.is_empty() {
            return String::new();
        }
        let parts: Vec<String> = tps
            .iter()
            .map(|tp| match &tp.bound {
                Some(b) => {
                    let args = if b.args.is_empty() {
                        String::new()
                    } else {
                        let ps: Vec<String> = b.args.iter().map(|a| self.type_str(a)).collect();
                        format!("<{}>", ps.join(", "))
                    };
                    format!("{}: {}{}", tp.name, b.name, args)
                }
                None => tp.name.clone(),
            })
            .collect();
        format!("<{}>", parts.join(", "))
    }

    fn fmt_interface(&self, id: &InterfaceDecl, out: &mut String) {
        out.push_str("interface ");
        out.push_str(&id.name);
        out.push_str(&self.fmt_type_params(&id.type_params));
        out.push_str(" { ");
        let parts: Vec<String> = id
            .fields
            .iter()
            .map(|f| format!("{}: {}", f.name, self.type_str(&f.ty)))
            .collect();
        out.push_str(&parts.join(", "));
        out.push_str(" }");
    }

    fn fmt_type_decl(&self, td: &TypeDecl, out: &mut String) {
        out.push_str("type ");
        out.push_str(&td.name);
        out.push_str(&self.fmt_type_params(&td.type_params));
        out.push_str(" = ");
        match &td.kind {
            TypeDeclKind::Struct(fields) => {
                out.push_str("{ ");
                let parts: Vec<String> = fields
                    .iter()
                    .map(|f| format!("{}: {}", f.name, self.type_str(&f.ty)))
                    .collect();
                out.push_str(&parts.join(", "));
                out.push_str(" }");
            }
            TypeDeclKind::Union(variants) => {
                let parts: Vec<String> = variants
                    .iter()
                    .map(|v| match &v.payload {
                        PayloadDecl::Unit => v.name.clone(),
                        PayloadDecl::Tuple(tys) => {
                            let ps: Vec<String> = tys.iter().map(|t| self.type_str(t)).collect();
                            format!("{}({})", v.name, ps.join(", "))
                        }
                        PayloadDecl::Named(fs) => {
                            let ps: Vec<String> = fs
                                .iter()
                                .map(|f| format!("{}: {}", f.name, self.type_str(&f.ty)))
                                .collect();
                            format!("{} {{ {} }}", v.name, ps.join(", "))
                        }
                    })
                    .collect();
                out.push_str(&parts.join(" | "));
            }
            TypeDeclKind::Alias(te) => {
                out.push_str(&self.type_str(te));
            }
        }
    }

    fn fmt_needs(&self, needs: &NeedsClause, out: &mut String) {
        let caps: Vec<String> = needs.caps.iter().map(|c| c.name.clone()).collect();
        out.push_str(&format!(" needs {{ {} }}", caps.join(", ")));
    }

    fn fmt_fn(&mut self, fd: &FnDecl, out: &mut String) {
        out.push_str("fn ");
        out.push_str(&fd.name);
        out.push_str(&self.fmt_type_params(&fd.type_params));
        out.push('(');
        let params: Vec<String> = fd
            .params
            .iter()
            .map(|p| format!("{}: {}", p.name, self.type_str(&p.ty)))
            .collect();
        out.push_str(&params.join(", "));
        out.push(')');
        if let Some(ret) = &fd.ret {
            out.push_str(" -> ");
            out.push_str(&self.type_str(ret));
        }
        if let Some(needs) = &fd.needs {
            self.fmt_needs(needs, out);
        }
        out.push_str(" {");
        self.append_trailing(self.start_line(&fd.span), out);
        self.fmt_block_lines(&fd.body, 1, out);
        out.push('}');
    }

    fn fmt_block_lines(&mut self, block: &Block, level: usize, out: &mut String) {
        out.push('\n');
        for stmt in &block.stmts {
            let line = if stmt.span.file < self.sources.files.len() {
                self.sources.pos(&stmt.span).0
            } else {
                0
            };
            self.emit_comments_before(line, level, out);
            self.fmt_stmt(stmt, level, out);
        }
        out.push_str(&indent_str(level - 1));
    }

    fn fmt_stmt(&mut self, stmt: &Stmt, level: usize, out: &mut String) {
        let pad = indent_str(level);
        match &stmt.kind {
            StmtKind::Let { name, ty, init, .. } => {
                out.push_str(&pad);
                out.push_str("let ");
                out.push_str(name);
                if let Some(t) = ty {
                    out.push_str(": ");
                    out.push_str(&self.type_str(t));
                }
                out.push_str(" = ");
                self.fmt_expr(init, level, out);
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::Assign { target, value } => {
                out.push_str(&pad);
                self.fmt_expr(target, level, out);
                out.push_str(" = ");
                self.fmt_expr(value, level, out);
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::Expr(e) => {
                out.push_str(&pad);
                self.fmt_expr(e, level, out);
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::If { cond, then_block, else_branch } => {
                out.push_str(&pad);
                out.push_str("if ");
                self.fmt_expr(cond, level, out);
                out.push_str(" {");
                self.append_trailing(self.start_line(&stmt.span), out);
                self.fmt_block_lines(then_block, level + 1, out);
                let mut cur = else_branch;
                loop {
                    match cur {
                        None => break,
                        Some(ElseBranch::Block(b)) => {
                            out.push_str("} else {");
                            self.fmt_block_lines(b, level + 1, out);
                            break;
                        }
                        Some(ElseBranch::If(inner)) => {
                            if let StmtKind::If { cond: c2, then_block: tb, else_branch: eb } = &inner.kind {
                                out.push_str("} else if ");
                                self.fmt_expr(c2, level, out);
                                out.push_str(" {");
                                self.append_trailing(self.start_line(&inner.span), out);
                                self.fmt_block_lines(tb, level + 1, out);
                                cur = eb;
                            } else {
                                break;
                            }
                        }
                    }
                }
                out.push_str("}\n");
            }
            StmtKind::For { var, iter, body } => {
                out.push_str(&pad);
                out.push_str("for ");
                out.push_str(match var {
                    Some((n, _, _)) => n.as_str(),
                    None => "_",
                });
                out.push_str(" in ");
                match iter {
                    ForIter::Range { start, end, .. } => {
                        self.fmt_expr(start, level, out);
                        out.push_str("..");
                        self.fmt_expr(end, level, out);
                    }
                    ForIter::List(e) => self.fmt_expr(e, level, out),
                }
                out.push_str(" {");
                self.append_trailing(self.start_line(&stmt.span), out);
                self.fmt_block_lines(body, level + 1, out);
                out.push_str("}\n");
            }
            StmtKind::While { cond, body } => {
                out.push_str(&pad);
                out.push_str("while ");
                self.fmt_expr(cond, level, out);
                out.push_str(" {");
                self.append_trailing(self.start_line(&stmt.span), out);
                self.fmt_block_lines(body, level + 1, out);
                out.push_str("}\n");
            }
            StmtKind::Break => {
                out.push_str(&pad);
                out.push_str("break");
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::Continue => {
                out.push_str(&pad);
                out.push_str("continue");
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::Return(v) => {
                out.push_str(&pad);
                out.push_str("return");
                if let Some(e) = v {
                    out.push(' ');
                    self.fmt_expr(e, level, out);
                }
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::Fail(e) => {
                out.push_str(&pad);
                out.push_str("fail ");
                self.fmt_expr(e, level, out);
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::Match { scrutinee, arms } => {
                out.push_str(&pad);
                out.push_str("match ");
                self.fmt_expr(scrutinee, level, out);
                out.push_str(" {");
                self.append_trailing(self.start_line(&stmt.span), out);
                out.push('\n');
                self.fmt_match_arms(arms, level + 1, out);
                out.push_str(&pad);
                out.push_str("}\n");
            }
            StmtKind::Expect { expr } => {
                out.push_str(&pad);
                out.push_str("expect ");
                self.fmt_expr(expr, level, out);
                self.finish_stmt(&stmt.span, out);
            }
            StmtKind::ExpectFail { expr, msg } => {
                out.push_str(&pad);
                out.push_str("expect_fail ");
                self.fmt_expr(expr, level, out);
                out.push_str(", ");
                self.fmt_expr(msg, level, out);
                self.finish_stmt(&stmt.span, out);
            }
        }
    }

    fn fmt_match_arms(&mut self, arms: &[MatchArm], level: usize, out: &mut String) {
        let pad = indent_str(level);
        for arm in arms {
            out.push_str(&pad);
            self.fmt_pat(&arm.pat, out);
            out.push_str(" => ");
            match &arm.body {
                ArmBody::Expr(e) => {
                    self.fmt_expr(e, level, out);
                    out.push_str(",\n");
                }
                ArmBody::Block(b) => {
                    if crate::v1::enabled() {
                        out.push_str("{");
                        if b.lbrace.start != b.lbrace.end {
                            let line = self.start_line(&arm.span);
                            self.append_trailing(line, out);
                        }
                        self.fmt_block_lines(b, level + 1, out);
                        out.push_str("},\n");
                    } else {
                        out.push_str("{\n");
                        self.fmt_block_lines(b, level + 1, out);
                        out.push_str("},\n");
                    }
                }
            }
        }
    }

    fn fmt_pat(&self, pat: &Pat, out: &mut String) {
        match &pat.kind {
            PatKind::Wildcard => out.push('_'),
            PatKind::Binding { name, .. } => out.push_str(name),
            PatKind::Int(n) => out.push_str(&n.to_string()),
            PatKind::Float(x) => out.push_str(&crate::float_fmt::format_float(*x)),
            PatKind::Str(s) => out.push_str(&quote_string(s)),
            PatKind::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            PatKind::Null => out.push_str("null"),
            PatKind::Variant { ty, variant, payload, .. } => {
                out.push_str(ty);
                out.push('.');
                out.push_str(variant);
                match payload {
                    PatPayload::Unit => {}
                    PatPayload::Tuple(ps) => {
                        out.push('(');
                        for (i, p) in ps.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            self.fmt_pat(p, out);
                        }
                        out.push(')');
                    }
                    PatPayload::Named(fs) => {
                        out.push_str(" { ");
                        for (i, (fname, _, p)) in fs.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            match &p.kind {
                                PatKind::Binding { name, .. } if name == fname => out.push_str(fname),
                                _ => {
                                    out.push_str(fname);
                                    out.push_str(": ");
                                    self.fmt_pat(p, out);
                                }
                            }
                        }
                        out.push_str(" }");
                    }
                }
            }
        }
    }

    fn type_str(&self, t: &TypeExpr) -> String {
        match &t.kind {
            TypeExprKind::Named(n) => n.clone(),
            TypeExprKind::Generic { name, args, .. } => {
                let ps: Vec<String> = args.iter().map(|a| self.type_str(a)).collect();
                format!("{}<{}>", name, ps.join(", "))
            }
            TypeExprKind::List(inner) => format!("[{}]", self.type_str(inner)),
            TypeExprKind::Map(args) => {
                let ps: Vec<String> = args.iter().map(|a| self.type_str(a)).collect();
                format!("Map<{}>", ps.join(", "))
            }
            TypeExprKind::Nullable(inner) => match &inner.kind {
                TypeExprKind::Fn { ret: Some(_), .. } => format!("({}) | Null", self.type_str(inner)),
                _ => format!("{} | Null", self.type_str(inner)),
            },
            TypeExprKind::Fn { params, ret, needs } => {
                let ps: Vec<String> = params.iter().map(|p| self.type_str(p)).collect();
                let mut s = format!("fn({})", ps.join(", "));
                let has_needs = needs.as_ref().map(|n| !n.caps.is_empty()).unwrap_or(false);
                if let Some(r) = ret {
                    let rs = match &r.kind {
                        TypeExprKind::Fn { .. } if has_needs => format!("({})", self.type_str(r)),
                        _ => self.type_str(r),
                    };
                    s.push_str(" -> ");
                    s.push_str(&rs);
                }
                if let Some(n) = needs {
                    let mut caps: Vec<String> = n.caps.iter().map(|c| c.name.clone()).collect();
                    caps.sort_by(|a, b| crate::checker::cap_rank(a).cmp(&crate::checker::cap_rank(b)));
                    if caps.is_empty() {
                        s.push_str(" needs { }");
                    } else {
                        s.push_str(&format!(" needs {{ {} }}", caps.join(", ")));
                    }
                }
                s
            }
            TypeExprKind::Union(parts) => {
                let ps: Vec<String> = parts.iter().map(|a| self.type_str(a)).collect();
                ps.join(" | ")
            }
            TypeExprKind::Error => "?".to_string(),
        }
    }

    fn fmt_safe_base(&mut self, base: &Expr, level: usize, out: &mut String) {
        let wrap = matches!(base.kind, ExprKind::Coalesce { .. } | ExprKind::Cond { .. } | ExprKind::Try { .. });
        if wrap {
            out.push('(');
        }
        self.fmt_expr(base, level, out);
        if wrap {
            out.push(')');
        }
    }

    fn fmt_postfix_base(&mut self, base: &Expr, level: usize, out: &mut String) {
        let wrap = matches!(base.kind, ExprKind::Try { .. });
        if wrap {
            out.push('(');
        }
        self.fmt_expr(base, level, out);
        if wrap {
            out.push(')');
        }
    }

    fn fmt_expr(&mut self, e: &Expr, level: usize, out: &mut String) {
        match &e.kind {
            ExprKind::Int(n) => out.push_str(&n.to_string()),
            ExprKind::IntBad => out.push('0'),
            ExprKind::Float(x) => out.push_str(&crate::float_fmt::format_float(*x)),
            ExprKind::Str(s) => out.push_str(&quote_string(s)),
            ExprKind::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            ExprKind::Null => out.push_str("null"),
            ExprKind::Error => out.push_str("_"),
            ExprKind::Paren(inner) => {
                out.push('(');
                self.fmt_expr(inner, level, out);
                out.push(')');
            }
            ExprKind::Name(n) => out.push_str(n),
            ExprKind::GenericName { name, type_args, .. } => {
                out.push_str(name);
                let ps: Vec<String> = type_args.iter().map(|a| self.type_str(a)).collect();
                out.push_str(&format!("<{}>", ps.join(", ")));
            }
            ExprKind::List(items) => {
                out.push('[');
                for (i, it) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    self.fmt_expr(it, level, out);
                }
                out.push(']');
            }
            ExprKind::Map(entries) => {
                if entries.is_empty() {
                    out.push_str("{}");
                } else {
                    out.push_str("{ ");
                    for (i, (k, _, v)) in entries.iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        out.push_str(&quote_string(k));
                        out.push_str(": ");
                        self.fmt_expr(v, level, out);
                    }
                    out.push_str(" }");
                }
            }
            ExprKind::Unary { op, expr } => {
                match op {
                    UnOp::Neg => out.push('-'),
                    UnOp::Not => out.push_str("not "),
                }
                self.fmt_expr(expr, level, out);
            }
            ExprKind::Try { expr, .. } => {
                out.push_str("try ");
                let wrap = matches!(
                    expr.kind,
                    ExprKind::Binary { .. } | ExprKind::Coalesce { .. } | ExprKind::Cond { .. }
                );
                if wrap {
                    out.push('(');
                }
                self.fmt_expr(expr, level, out);
                if wrap {
                    out.push(')');
                }
            }
            ExprKind::Binary { op, left, right } => {
                self.fmt_expr(left, level, out);
                out.push(' ');
                out.push_str(op.text());
                out.push(' ');
                self.fmt_expr(right, level, out);
            }
            ExprKind::Call { callee, args } => {
                self.fmt_postfix_base(callee, level, out);
                out.push('(');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    self.fmt_expr(a, level, out);
                }
                out.push(')');
            }
            ExprKind::Index { base, index } => {
                self.fmt_postfix_base(base, level, out);
                out.push('[');
                self.fmt_expr(index, level, out);
                out.push(']');
            }
            ExprKind::Field { base, name, .. } => {
                self.fmt_postfix_base(base, level, out);
                out.push('.');
                out.push_str(name);
            }
            ExprKind::SafeField { base, name, .. } => {
                self.fmt_safe_base(base, level, out);
                out.push_str("?.");
                out.push_str(name);
            }
            ExprKind::SafeIndex { base, index } => {
                self.fmt_safe_base(base, level, out);
                out.push_str("?.[");
                self.fmt_expr(index, level, out);
                out.push(']');
            }
            ExprKind::SafeCall { base, name, args, .. } => {
                self.fmt_safe_base(base, level, out);
                out.push_str("?.");
                out.push_str(name);
                out.push('(');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    self.fmt_expr(a, level, out);
                }
                out.push(')');
            }
            ExprKind::Coalesce { left, right } => {
                let wrap_left = matches!(left.kind, ExprKind::Coalesce { .. } | ExprKind::Cond { .. });
                if wrap_left {
                    out.push('(');
                }
                self.fmt_expr(left, level, out);
                if wrap_left {
                    out.push(')');
                }
                out.push_str(" ?? ");
                let wrap_right = matches!(right.kind, ExprKind::Cond { .. });
                if wrap_right {
                    out.push('(');
                }
                self.fmt_expr(right, level, out);
                if wrap_right {
                    out.push(')');
                }
            }
            ExprKind::Cond { cond, then_expr, else_expr } => {
                let wrap_cond = matches!(cond.kind, ExprKind::Cond { .. });
                if wrap_cond {
                    out.push('(');
                }
                self.fmt_expr(cond, level, out);
                if wrap_cond {
                    out.push(')');
                }
                out.push_str(" ? ");
                let wrap_then = matches!(then_expr.kind, ExprKind::Cond { .. });
                if wrap_then {
                    out.push('(');
                }
                self.fmt_expr(then_expr, level, out);
                if wrap_then {
                    out.push(')');
                }
                out.push_str(" : ");
                self.fmt_expr(else_expr, level, out);
            }
            ExprKind::StructLit { name, type_args, fields, .. } => {
                out.push_str(name);
                if !type_args.is_empty() {
                    let ps: Vec<String> = type_args.iter().map(|a| self.type_str(a)).collect();
                    out.push_str(&format!("<{}>", ps.join(", ")));
                }
                out.push_str(" { ");
                for (i, (fname, _, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(fname);
                    out.push_str(": ");
                    self.fmt_expr(v, level, out);
                }
                out.push_str(" }");
            }
            ExprKind::VariantLit { ty, type_args, variant, payload, .. } => {
                out.push_str(ty);
                if !type_args.is_empty() {
                    let ps: Vec<String> = type_args.iter().map(|a| self.type_str(a)).collect();
                    out.push_str(&format!("<{}>", ps.join(", ")));
                }
                out.push('.');
                out.push_str(variant);
                match &payload.kind {
                    VariantLitKind::Unit => {}
                    VariantLitKind::Tuple(es) => {
                        out.push('(');
                        for (i, a) in es.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            self.fmt_expr(a, level, out);
                        }
                        out.push(')');
                    }
                    VariantLitKind::Named(fs) => {
                        out.push_str(" { ");
                        for (i, (fname, _, v)) in fs.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            out.push_str(fname);
                            out.push_str(": ");
                            self.fmt_expr(v, level, out);
                        }
                        out.push_str(" }");
                    }
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                out.push_str("match ");
                self.fmt_expr(scrutinee, level, out);
                out.push_str(" {\n");
                self.fmt_match_arms(arms, level + 1, out);
                out.push_str(&indent_str(level));
                out.push('}');
            }
            ExprKind::Lambda(l) => {
                out.push_str("fn(");
                for (i, p) in l.params.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&p.name);
                    out.push_str(": ");
                    out.push_str(&self.type_str(&p.ty));
                }
                out.push(')');
                if let Some(r) = &l.ret {
                    out.push_str(" -> ");
                    out.push_str(&self.type_str(r));
                }
                out.push_str(" {");
                self.fmt_block_lines(&l.body, level + 1, out);
                out.push('}');
            }
        }
    }
}

pub fn quote_string(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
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
