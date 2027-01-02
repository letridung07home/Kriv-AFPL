use std::collections::HashSet;

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::context::{block_always_exits, Checker, LambdaCtx, Local, RetCtx};
use super::model::*;
use super::types::{contains_fn, contains_param, emit_e103, fits, is_nullable, type_id_of};
pub(super) struct AddCandidate {
    span: Span,
    found: String,
    needed: String,
}

fn distinct_types(tys: &[Type]) -> Vec<Type> {
    let mut out: Vec<Type> = Vec::new();
    for t in tys {
        if t.is_error() {
            continue;
        }
        if !out.contains(t) {
            out.push(t.clone());
        }
    }
    out
}

fn eq_compatible(a: &Type, b: &Type) -> bool {
    if a == b {
        return true;
    }
    matches!((a, b), (Type::Null, Type::Nullable(_)) | (Type::Nullable(_), Type::Null))
}

fn unwrap_expected(t: &Type) -> &Type {
    match t {
        Type::Nullable(inner) => inner,
        other => other,
    }
}

pub fn is_namespace(name: &str) -> bool {
    matches!(name, "console" | "fs" | "http" | "json" | "net" | "random" | "str" | "time" | "fake")
        || (crate::v1::enabled() && name == "math")
}

/// Put `field: value` into a closed literal: after the last field value when
/// the literal has fields, so a trailing comma stays before the new field and
/// comments and line breaks stay as written, or inside `{}` when it is empty.
/// Returns `None` when the literal is not closed or its last field value lies
/// outside the braces.
fn add_lit_field(src: &str, lit_start: usize, last_end: Option<usize>, field: &str, value: &str) -> Option<String> {
    let close = src.trim_end().strip_suffix('}')?.len();
    let entry = format!("{}: {}", field, value);
    let Some(end) = last_end else {
        let brace = src.find('{')?;
        return Some(format!("{} {} {}", &src[..=brace], entry, &src[brace + 1..]));
    };
    let rel = end.checked_sub(lit_start)?;
    if rel > close || !src.is_char_boundary(rel) {
        return None;
    }
    let bytes = src.as_bytes();
    let mut cut = rel;
    while cut < close && matches!(bytes[cut], b' ' | b'\t') {
        cut += 1;
    }
    if cut < close && bytes[cut] == b',' {
        Some(format!("{} {}{}", &src[..cut + 1], entry, &src[cut + 1..]))
    } else {
        Some(format!("{}, {}{}", &src[..rel], entry, &src[rel..]))
    }
}

impl<'a> Checker<'a> {
    pub(super) fn check_expr(&mut self, e: &mut Expr, expected: Option<&Type>) -> Type {
        let ty = self.check_expr_inner(e, expected);
        e.ty = ty.clone();
        ty
    }

    fn check_expr_inner(&mut self, e: &mut Expr, expected: Option<&Type>) -> Type {
        let span = e.span.clone();
        if matches!(e.kind, ExprKind::Field { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::Field { mut base, name, member_span } = kind {
                let ty = self.check_field_expr(e, &mut base, &name, &member_span);
                e.kind = ExprKind::Field { base, name, member_span };
                return ty;
            }
        }
        if matches!(e.kind, ExprKind::Call { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::Call { mut callee, mut args } = kind {
                let ty = self.check_call_expr(e, &mut callee, &mut args);
                e.kind = ExprKind::Call { callee, args };
                return ty;
            }
        }
        if matches!(e.kind, ExprKind::SafeField { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::SafeField { mut base, name, member_span } = kind {
                let ty = self.check_safe_field(e, &mut base, &name, &member_span);
                e.kind = ExprKind::SafeField { base, name, member_span };
                return ty;
            }
        }
        if matches!(e.kind, ExprKind::SafeIndex { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::SafeIndex { mut base, mut index } = kind {
                let ty = self.check_safe_index(e, &mut base, &mut index);
                e.kind = ExprKind::SafeIndex { base, index };
                return ty;
            }
        }
        if matches!(e.kind, ExprKind::SafeCall { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::SafeCall { mut base, name, member_span, mut args } = kind {
                let ty = self.check_safe_call(e, &mut base, &name, &member_span, &mut args);
                e.kind = ExprKind::SafeCall { base, name, member_span, args };
                return ty;
            }
        }
        let ty = match &mut e.kind {
            ExprKind::Error => Type::Error,
            ExprKind::Int(_) => Type::Int,
            ExprKind::IntBad => Type::Error,
            ExprKind::Float(_) => Type::Float,
            ExprKind::Str(_) => Type::String,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::Null => Type::Null,
            ExprKind::Paren(inner) => self.check_expr(inner, expected),
            ExprKind::List(items) => {
                let exp_elem: Option<Type> = match expected.map(unwrap_expected) {
                    Some(Type::List(t)) => Some((**t).clone()),
                    _ => None,
                };
                if items.is_empty() {
                    if matches!(expected, Some(t) if t.is_error()) {
                        return Type::List(Box::new(Type::Error));
                    }
                    if let Some(t) = exp_elem {
                        return Type::List(Box::new(t));
                    }
                    let err = make_error(
                        self.sources,
                        "KRV-E328",
                        &span,
                        "[]",
                        "type annotation on this binding",
                        &[],
                    );
                    self.errors.push(err);
                    return Type::List(Box::new(Type::Error));
                }
                let mut tys = Vec::new();
                for it in items.iter_mut() {
                    let t = self.check_expr(it, exp_elem.as_ref());
                    tys.push(t);
                }
                if let Some(t) = &exp_elem {
                    if tys.iter().all(|x| fits(x, t)) {
                        return Type::List(Box::new(t.clone()));
                    }
                    let distinct = distinct_types(&tys);
                    if distinct.len() >= 2 {
                        let first = self.type_name(&distinct[0]);
                        let second = self.type_name(&distinct[1]);
                        let src = self.src(&span);
                        let err = make_error(
                            self.sources,
                            "KRV-E336",
                            &span,
                            &src,
                            "elements of one type",
                            &[("kind", "list"), ("first", &first), ("second", &second)],
                        );
                        self.errors.push(err);
                        return Type::List(Box::new(t.clone()));
                    }
                    return Type::List(Box::new(tys.into_iter().next().unwrap_or(Type::Error)));
                }
                let distinct = distinct_types(&tys);
                if distinct.len() >= 2 {
                    let first = self.type_name(&distinct[0]);
                    let second = self.type_name(&distinct[1]);
                    let src = self.src(&span);
                    let err = make_error(
                        self.sources,
                        "KRV-E336",
                        &span,
                        &src,
                        "elements of one type",
                        &[("kind", "list"), ("first", &first), ("second", &second)],
                    );
                    self.errors.push(err);
                }
                Type::List(Box::new(distinct.into_iter().next().unwrap_or(Type::Error)))
            }
            ExprKind::Map(entries) => {
                let exp_val: Option<Type> = match expected.map(unwrap_expected) {
                    Some(Type::Map(v)) => Some((**v).clone()),
                    _ => None,
                };
                let mut seen: HashSet<String> = HashSet::new();
                for (k, kspan, _) in entries.iter() {
                    if !seen.insert(k.clone()) {
                        let err = make_error(
                            self.sources,
                            "KRV-E329",
                            kspan,
                            k,
                            "unique keys",
                            &[("key", k)],
                        );
                        self.errors.push(err);
                    }
                }
                if entries.is_empty() {
                    if matches!(expected, Some(t) if t.is_error()) {
                        return Type::Map(Box::new(Type::Error));
                    }
                    if let Some(t) = exp_val {
                        return Type::Map(Box::new(t));
                    }
                    let err = make_error(
                        self.sources,
                        "KRV-E328",
                        &span,
                        "{}",
                        "type annotation on this binding",
                        &[],
                    );
                    self.errors.push(err);
                    return Type::Map(Box::new(Type::Error));
                }
                let mut tys = Vec::new();
                for (_, _, val) in entries.iter_mut() {
                    let t = self.check_expr(val, exp_val.as_ref());
                    tys.push(t);
                }
                if let Some(t) = &exp_val {
                    if tys.iter().all(|x| fits(x, t)) {
                        return Type::Map(Box::new(t.clone()));
                    }
                    let distinct = distinct_types(&tys);
                    if distinct.len() >= 2 {
                        let first = self.type_name(&distinct[0]);
                        let second = self.type_name(&distinct[1]);
                        let src = self.src(&span);
                        let err = make_error(
                            self.sources,
                            "KRV-E336",
                            &span,
                            &src,
                            "values of one type",
                            &[("kind", "map"), ("first", &first), ("second", &second)],
                        );
                        self.errors.push(err);
                        return Type::Map(Box::new(t.clone()));
                    }
                    return Type::Map(Box::new(tys.into_iter().next().unwrap_or(Type::Error)));
                }
                let distinct = distinct_types(&tys);
                if distinct.len() >= 2 {
                    let first = self.type_name(&distinct[0]);
                    let second = self.type_name(&distinct[1]);
                    let src = self.src(&span);
                    let err = make_error(
                        self.sources,
                        "KRV-E336",
                        &span,
                        &src,
                        "values of one type",
                        &[("kind", "map"), ("first", &first), ("second", &second)],
                    );
                    self.errors.push(err);
                }
                Type::Map(Box::new(distinct.into_iter().next().unwrap_or(Type::Error)))
            }
            ExprKind::Name(name) => {
                if let Some((b, ty)) = self.lookup_local(name) {
                    e.res = Res::Local(b);
                    self.record_capture(b);
                    return ty;
                }
                let name_c = name.clone();
                let item = {
                    let info = &self.env.infos[self.module];
                    info.top
                        .get(&name_c)
                        .cloned()
                        .or_else(|| info.import_scope.get(&name_c).map(|(_, i)| i.clone()))
                };
                if let Some(item) = item {
                    match item {
                        TopItem::Type(_) => {
                            e.res = Res::TypeName(name_c.clone());
                            let src = self.src(&span);
                            let err = make_error(self.sources, "KRV-E330", &span, &src, "function name or constructor", &[("found", &src)]);
                            self.errors.push(err);
                            return Type::Error;
                        }
                        TopItem::GenericType(_) | TopItem::Alias(_) | TopItem::Interface(_) => {
                            e.res = Res::Error;
                            let src = self.src(&span);
                            let err = make_error(self.sources, "KRV-E330", &span, &src, "function name or constructor", &[("found", &src)]);
                            self.errors.push(err);
                            return Type::Error;
                        }
                        TopItem::Fn(sig_idx) if crate::v1::enabled() => {
                            let sig = self.env.fn_sigs[sig_idx].clone();
                            if sig.is_generic() {
                                return self.check_generic_fn_value(e, sig_idx, expected);
                            }
                            e.res = Res::FnRef(sig.module, sig.name.clone());
                            return self.fn_type_of_sig(sig_idx);
                        }
                        TopItem::Fn(_) => {
                            e.res = Res::Error;
                            let err = make_error(self.sources, "KRV-E330", &span, &name_c, "function name or constructor", &[("found", &name_c)]);
                            self.errors.push(err);
                            return Type::Error;
                        }
                    }
                }
                if matches!(name_c.as_str(), "min" | "max") || is_namespace(&name_c) {
                    e.res = Res::Namespace(name_c.clone());
                    let err = make_error(self.sources, "KRV-E330", &span, &name_c, "function name or constructor", &[("found", &name_c)]);
                    self.errors.push(err);
                    return Type::Error;
                }
                if let Some(imp) = self.find_import_with_item(&name_c, false).or_else(|| self.find_import_with_item(&name_c, true)) {
                    let info = self.env.infos[self.module].clone();
                    emit_e103(self.sources, &info, imp, &name_c, self.errors);
                } else {
                    self.err_e101(&span, &name_c);
                }
                e.res = Res::Error;
                Type::Error
            }
            ExprKind::GenericName { name, name_span, type_args } => {
                let (name_c, name_span_c, args_c) = (name.clone(), name_span.clone(), type_args.clone());
                let t = self.resolve_literal_type(&name_c, &name_span_c, &args_c, &span);
                if !t.is_error() {
                    let src = self.src(&span);
                    let err = make_error(self.sources, "KRV-E330", &span, &src, "function name or constructor", &[("found", &src)]);
                    self.errors.push(err);
                }
                e.res = Res::Error;
                Type::Error
            }
            ExprKind::Try { kw_span, expr } => {
                let kw_span = kw_span.clone();
                let t = self.check_expr(expr, None);
                if t.is_error() {
                    e.res = Res::Error;
                    return Type::Error;
                }
                let Some((t_ty, e_ty, _)) = self.result_parts(&t) else {
                    let found = self.type_name(&t);
                    let err = make_error(
                        self.sources,
                        "KRV-E363",
                        &expr.span,
                        &found,
                        "Result<T, E>",
                        &[("found", &found)],
                    );
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                };
                let mut boundary: Option<(Type, i32)> = None;
                let mut e364_found: Option<String> = None;
                match &self.ret {
                    RetCtx::Test | RetCtx::Fn(None) => {
                        e364_found = Some("no result".to_string());
                    }
                    RetCtx::Fn(Some(r)) => {
                        if r.is_error() {
                            e.res = Res::Error;
                            return Type::Error;
                        }
                        if let Some((_, f_ty, id)) = self.result_parts(r) {
                            boundary = Some((f_ty, id));
                        } else {
                            e364_found = Some(self.type_name(r));
                        }
                    }
                }
                if let Some(found) = e364_found {
                    let err = make_error(
                        self.sources,
                        "KRV-E364",
                        &kw_span,
                        &found,
                        "a function returning Result",
                        &[("found", &found)],
                    );
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
                let (f_ty, result_id) = boundary.expect("try boundary");
                if !fits(&e_ty, &f_ty) {
                    let found = self.type_name(&e_ty);
                    let needed = self.type_name(&f_ty);
                    let err = make_error(
                        self.sources,
                        "KRV-E365",
                        &kw_span,
                        &found,
                        &needed,
                        &[("found", &found), ("needed", &needed)],
                    );
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
                e.res = Res::Try(result_id);
                return t_ty;
            }
            ExprKind::Unary { op, expr } => {
                match op {
                    UnOp::Neg => {
                        let t = self.check_expr(expr, Some(&Type::Int));
                        if t.is_error() {
                            return Type::Int;
                        }
                        if is_nullable(&t) {
                            let found_src = self.src(&expr.span);
                            let needed = if crate::v1::enabled() {
                                self.type_name(unwrap_expected(&t))
                            } else {
                                "Int".to_string()
                            };
                            let err = make_error(self.sources, "KRV-E324", &expr.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                            self.errors.push(err);
                            if crate::v1::enabled() {
                                return unwrap_expected(&t).clone();
                            }
                            return Type::Int;
                        }
                        if crate::v1::enabled() {
                            if matches!(t, Type::Float) {
                                return Type::Float;
                            }
                            if !matches!(t, Type::Int) {
                                let fd = self.type_name(&t);
                                let err = make_error(self.sources, "KRV-E317", &span, &fd, "Int or Float", &[("op", "-"), ("found", &fd)]);
                                self.errors.push(err);
                            }
                            return Type::Int;
                        }
                        if !matches!(t, Type::Int) {
                            let fd = self.type_name(&t);
                            let err = make_error(self.sources, "KRV-E317", &span, &fd, "Int", &[("op", "-"), ("found", &fd)]);
                            self.errors.push(err);
                        }
                        Type::Int
                    }
                    UnOp::Not => {
                        self.check_not_operand(expr);
                        Type::Bool
                    }
                }
            }
            ExprKind::Binary { op, .. } => {
                match op {
                    BinOp::And | BinOp::Or => {
                        self.check_cond_expr(e);
                        return Type::Bool;
                    }
                    BinOp::Add => {
                        let (t, cand) = self.check_add_node(e);
                        if let Some(c) = cand {
                            let err = make_error(self.sources, "KRV-E318", &c.span, &c.found, &c.needed, &[]);
                            let edit = make_edit(self.sources, c.span.file, c.span.start, c.span.end, &c.needed);
                            self.errors.push(with_fix(err, vec![edit]));
                        }
                        return t;
                    }
                    _ => {
                        return self.check_binary_other(e);
                    }
                }
            }
            ExprKind::Index { base, index } => {
                let bt = self.check_expr(base, None);
                let it = self.check_expr(index, Some(&Type::Int));
                if !matches!(it, Type::Int | Type::Error) {
                    let fd = self.type_name(&it);
                    let err = make_error(self.sources, "KRV-E320", &index.span, &fd, "Int", &[("found", &fd)]);
                    self.errors.push(err);
                }
                if bt.is_error() {
                    e.res = Res::Error;
                    return Type::Error;
                }
                if let Type::Nullable(inner) = &bt {
                    let found_src = self.src(&base.span);
                    let needed = self.type_name(inner);
                    let err = make_error(self.sources, "KRV-E324", &base.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
                match bt {
                    Type::List(elem) => {
                        e.res = Res::ListGet;
                        return (*elem).clone();
                    }
                    Type::String => {
                        e.res = Res::StrIndex;
                        return Type::String;
                    }
                    other => {
                        let fd = self.type_name(&other);
                        let err = make_error(self.sources, "KRV-E321", &base.span, &fd, "[T] or String", &[("found", &fd)]);
                        self.errors.push(err);
                        e.res = Res::Error;
                        return Type::Error;
                    }
                }
            }
            ExprKind::Field { .. } => Type::Error,
            ExprKind::Call { .. } => Type::Error,
            ExprKind::SafeField { .. } | ExprKind::SafeIndex { .. } | ExprKind::SafeCall { .. } => Type::Error,
            ExprKind::Coalesce { left, right } => {
                let lt = self.check_expr(left, None);
                if lt.is_error() {
                    self.check_expr(right, None);
                    return Type::Error;
                }
                match lt.clone() {
                    Type::Null => {
                        let rt = self.check_expr(right, None);
                        if rt.is_error() {
                            return Type::Error;
                        }
                        rt
                    }
                    Type::Nullable(t) => {
                        let expected = Type::Nullable(t.clone());
                        let rt = self.check_expr(right, Some(&expected));
                        if rt.is_error() {
                            return Type::Error;
                        }
                        if !fits(&rt, &expected) {
                            let found = self.type_name(&rt);
                            let needed = self.type_name(&expected);
                            let err = make_error(
                                self.sources,
                                "KRV-E351",
                                &right.span,
                                &found,
                                &needed,
                                &[("found", &found), ("needed", &needed)],
                            );
                            self.errors.push(err);
                            return Type::Error;
                        }
                        if matches!(rt, Type::Null) || is_nullable(&rt) {
                            expected
                        } else {
                            (*t).clone()
                        }
                    }
                    other => {
                        let found = self.type_name(&other);
                        let needed = "T | Null or Null";
                        let err = make_error(
                            self.sources,
                            "KRV-E350",
                            &left.span,
                            &found,
                            needed,
                            &[("found", &found)],
                        );
                        self.errors.push(err);
                        self.check_expr(right, None);
                        Type::Error
                    }
                }
            }
            ExprKind::Cond { cond, then_expr, else_expr } => {
                // The locked delta narrows only in boolean expressions and
                // if/else blocks, not in `?:` branches.
                let _ = self.check_cond_expr(cond);
                let tt = self.check_expr(then_expr, expected);
                let et = self.check_expr(else_expr, expected);
                if let Some(exp) = expected {
                    let needed = self.type_name(exp);
                    if !tt.is_error() && !fits(&tt, exp) {
                        let found = self.type_name(&tt);
                        let err = make_error(
                            self.sources,
                            "KRV-E352",
                            &then_expr.span,
                            &found,
                            &needed,
                            &[("found", &found), ("needed", &needed)],
                        );
                        self.errors.push(err);
                    }
                    if !et.is_error() && !fits(&et, exp) {
                        let found = self.type_name(&et);
                        let err = make_error(
                            self.sources,
                            "KRV-E352",
                            &else_expr.span,
                            &found,
                            &needed,
                            &[("found", &found), ("needed", &needed)],
                        );
                        self.errors.push(err);
                    }
                    if tt.is_error() && et.is_error() {
                        return Type::Error;
                    }
                    return exp.clone();
                }
                if tt.is_error() && et.is_error() {
                    return Type::Error;
                }
                if tt.is_error() {
                    return et;
                }
                if et.is_error() {
                    return tt;
                }
                if tt == et {
                    return tt;
                }
                if matches!(tt, Type::Null) {
                    return match &et {
                        Type::Nullable(inner) => Type::Nullable(inner.clone()),
                        _ => Type::Nullable(Box::new(et)),
                    };
                }
                if matches!(et, Type::Null) {
                    return match &tt {
                        Type::Nullable(inner) => Type::Nullable(inner.clone()),
                        _ => Type::Nullable(Box::new(tt)),
                    };
                }
                let (tb, tn) = match &tt {
                    Type::Nullable(inner) => ((**inner).clone(), true),
                    other => (other.clone(), false),
                };
                let (eb, en) = match &et {
                    Type::Nullable(inner) => ((**inner).clone(), true),
                    other => (other.clone(), false),
                };
                if tb == eb && (tn || en) {
                    return Type::Nullable(Box::new(tb));
                }
                let found = self.type_name(&et);
                let needed = self.type_name(&tt);
                let err = make_error(
                    self.sources,
                    "KRV-E352",
                    &else_expr.span,
                    &found,
                    &needed,
                    &[("found", &found), ("needed", &needed)],
                );
                self.errors.push(err);
                Type::Error
            }
            ExprKind::StructLit { name, name_span, type_args, fields } => {
                let name_c = name.clone();
                let found_ty = if crate::v1::enabled() {
                    let t = self.resolve_literal_type(&name_c, name_span, type_args, &span);
                    if t.is_error() {
                        for (_, _, v) in fields.iter_mut() {
                            self.check_expr(v, None);
                        }
                        e.res = Res::Error;
                        return Type::Error;
                    }
                    t
                } else {
                    let found_ty = self.type_lookup(&name_c);
                    let Some(found_ty) = found_ty else {
                        if let Some(imp) = self.find_import_with_item(&name_c, true) {
                            let info = self.env.infos[self.module].clone();
                            emit_e103(self.sources, &info, imp, &name_c, self.errors);
                        } else {
                            let err = make_error(self.sources, "KRV-E110", name_span, &name_c, "declared type", &[("type", &name_c)]);
                            self.errors.push(err);
                        }
                        for (_, _, v) in fields.iter_mut() {
                            self.check_expr(v, None);
                        }
                        e.res = Res::Error;
                        return Type::Error;
                    };
                    found_ty
                };
                let tid = match &found_ty {
                    Type::Struct(id) => Some(*id),
                    Type::HttpRequest => Some(HTTP_REQUEST_ID),
                    Type::HttpResponse => Some(HTTP_RESPONSE_ID),
                    _ => None,
                };
                let Some(tid) = tid else {
                    let err = make_error(self.sources, "KRV-E334", name_span, &name_c, "struct type", &[("name", &name_c)]);
                    self.errors.push(err);
                    for (_, _, v) in fields.iter_mut() {
                        self.check_expr(v, None);
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let def = self.env.type_defs[tid as usize].clone();
                let declared = def.fields;
                let tname = def.name;
                let order = self.check_lit_fields(&tname, &declared, fields, &span);
                e.res = Res::StructLit { type_id: tid, order };
                return found_ty;
            }
            ExprKind::VariantLit { ty, ty_span, type_args, variant, variant_span, payload } => {
                let ty_c = ty.clone();
                let variant_c = variant.clone();
                let found_ty = if crate::v1::enabled() {
                    let t = self.resolve_literal_type(&ty_c, ty_span, type_args, &span);
                    if t.is_error() {
                        if let VariantLitKind::Named(fs) = &mut payload.kind {
                            for (_, _, v) in fs.iter_mut() {
                                self.check_expr(v, None);
                            }
                        } else if let VariantLitKind::Tuple(es) = &mut payload.kind {
                            for v in es.iter_mut() {
                                self.check_expr(v, None);
                            }
                        }
                        e.res = Res::Error;
                        return Type::Error;
                    }
                    t
                } else {
                    let found_ty = self.type_lookup(&ty_c);
                    let Some(found_ty) = found_ty else {
                        if let Some(imp) = self.find_import_with_item(&ty_c, true) {
                            let info = self.env.infos[self.module].clone();
                            emit_e103(self.sources, &info, imp, &ty_c, self.errors);
                        } else {
                            let err = make_error(self.sources, "KRV-E110", ty_span, &ty_c, "declared type", &[("type", &ty_c)]);
                            self.errors.push(err);
                        }
                        if let VariantLitKind::Named(fs) = &mut payload.kind {
                            for (_, _, v) in fs.iter_mut() {
                                self.check_expr(v, None);
                            }
                        } else if let VariantLitKind::Tuple(es) = &mut payload.kind {
                            for v in es.iter_mut() {
                                self.check_expr(v, None);
                            }
                        }
                        e.res = Res::Error;
                        return Type::Error;
                    };
                    found_ty
                };
                let tid = match &found_ty {
                    Type::Union(id) => Some(*id),
                    Type::Json => Some(JSON_TYPE_ID),
                    _ => None,
                };
                let Some(tid) = tid else {
                    let err = make_error(self.sources, "KRV-E312", variant_span, &variant_c, "declared variant with the right payload form", &[("variant", &variant_c), ("type", &ty_c)]);
                    self.errors.push(err);
                    if let VariantLitKind::Named(fs) = &mut payload.kind {
                        for (_, _, v) in fs.iter_mut() {
                            self.check_expr(v, None);
                        }
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let def = self.env.type_defs[tid as usize].clone();
                let Some((vidx, vi)) = def.variant(&variant_c) else {
                    let err = make_error(self.sources, "KRV-E312", variant_span, &variant_c, "declared variant with the right payload form", &[("variant", &variant_c), ("type", &def.name)]);
                    self.errors.push(err);
                    if let VariantLitKind::Named(fs) = &mut payload.kind {
                        for (_, _, v) in fs.iter_mut() {
                            self.check_expr(v, None);
                        }
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let vi = vi.clone();
                if vi.payload != 2 {
                    let err = make_error(self.sources, "KRV-E312", variant_span, &variant_c, "declared variant with the right payload form", &[("variant", &variant_c), ("type", &def.name)]);
                    self.errors.push(err);
                }
                let tname = format!("{}.{}", def.name, vi.name);
                let order = match &mut payload.kind {
                    VariantLitKind::Named(fs) => self.check_lit_fields(&tname, &vi.fields, fs, &span),
                    VariantLitKind::Tuple(es) => {
                        for v in es.iter_mut() {
                            self.check_expr(v, None);
                        }
                        Vec::new()
                    }
                    VariantLitKind::Unit => Vec::new(),
                };
                e.res = Res::VariantLit { type_id: tid, variant: vidx as i32, order };
                return found_ty;
            }
            ExprKind::Match { scrutinee, arms } => {
                return self.check_match(&span, scrutinee, arms, true, expected);
            }
            ExprKind::Lambda(l) => {
                let id = e.id;
                return self.check_lambda(id, l);
            }
        };
        ty
    }

    /// For a built-in `Result<T, E>` union value, returns `(T, E, type id)`.
    fn result_parts(&self, t: &Type) -> Option<(Type, Type, i32)> {
        let Type::Union(id) = t else { return None };
        let ridx = self.env.result_idx?;
        let def = self.env.type_defs.get(*id as usize)?;
        if def.decl_idx < 0 || def.decl_idx as usize != ridx || def.type_args.len() != 2 {
            return None;
        }
        Some((def.type_args[0].clone(), def.type_args[1].clone(), *id))
    }

    fn check_lambda(&mut self, e_id: u32, l: &mut LambdaExpr) -> Type {
        let mut param_types: Vec<Type> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for p in l.params.iter() {
            let ty = self.resolve_type(&p.ty);
            param_types.push(ty);
            if !seen.insert(p.name.clone()) {
                let err = make_error(self.sources, "KRV-E108", &p.name_span, &p.name, "other name", &[("name", &p.name)]);
                self.errors.push(err);
            }
        }
        let ret_ty: Option<Type> = l.ret.as_ref().map(|t| self.resolve_type(t));
        let saved_narrow = std::mem::take(&mut self.narrow);
        let saved_ret = self.ret.clone();
        let saved_loop = self.in_loop;
        let saved_depth = self.test_depth;
        self.ret = RetCtx::Fn(ret_ty.clone());
        self.in_loop = 0;
        self.test_depth += 1;
        self.lambdas.push(LambdaCtx { id: e_id, reqs: HashSet::new() });
        self.push_scope();
        for (i, p) in l.params.iter_mut().enumerate() {
            let b = self.fresh_binding();
            p.binding = b;
            self.note_local(b);
            let ty = param_types.get(i).cloned().unwrap_or(Type::Error);
            if let Some(scope) = self.scopes.last_mut() {
                scope.push(Local { name: p.name.clone(), binding: b, ty });
            }
        }
        self.check_block(&mut l.body, 0);
        if let Some(r) = &ret_ty {
            if !r.is_error() && !block_always_exits(&l.body) {
                let rdisp = self.type_name(r);
                let err = make_error(
                    self.sources,
                    "KRV-E303",
                    &l.body.rbrace,
                    "end of function",
                    &format!("return {}", rdisp),
                    &[("type", &rdisp)],
                );
                self.errors.push(err);
            }
        }
        self.pop_scope();
        let ctx = self.lambdas.pop().expect("lambda context");
        let mut needs: Vec<String> = ctx.reqs.into_iter().filter(|c| CAPS.contains(&c.as_str())).collect();
        needs.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
        self.narrow = saved_narrow;
        self.ret = saved_ret;
        self.in_loop = saved_loop;
        self.test_depth = saved_depth;
        Type::Fn(FnType { params: param_types, ret: ret_ty.map(Box::new), needs })
    }

    fn check_lit_fields(
        &mut self,
        tname: &str,
        declared: &[(String, Type)],
        fields: &mut Vec<(String, Span, Expr)>,
        lit_span: &Span,
    ) -> Vec<usize> {
        let mut order: Vec<Option<usize>> = vec![None; declared.len()];
        let mut seen: HashSet<String> = HashSet::new();
        for (i, (fname, fspan, val)) in fields.iter_mut().enumerate() {
            if let Some(pos) = declared.iter().position(|(n, _)| n == fname) {
                if !seen.insert(fname.clone()) {
                    let err = make_error(self.sources, "KRV-E311", fspan, fname, "one field", &[("field", fname.as_str()), ("type", tname)]);
                    self.errors.push(err);
                } else {
                    order[pos] = Some(i);
                }
                let fty = declared[pos].1.clone();
                let vt = self.check_expr(val, Some(&fty));
                if !fits(&vt, &fty) && !vt.is_error() && !fty.is_error() {
                    if is_nullable(&vt) && !is_nullable(&fty) {
                        let found_src = self.src(&val.span);
                        let nd = self.type_name(&fty);
                        let err = make_error(self.sources, "KRV-E324", &val.span, &found_src, &nd, &[("found", &found_src), ("needed", &nd)]);
                        self.errors.push(err);
                    } else {
                        let fd = self.type_name(&vt);
                        let nd = self.type_name(&fty);
                        let err = make_error(self.sources, "KRV-E301", &val.span, &fd, &nd, &[("name", fname.as_str()), ("needed", &nd), ("found", &fd)]);
                        self.errors.push(err);
                    }
                }
            } else {
                let err = make_error(self.sources, "KRV-E309", fspan, fname, "existing field", &[("type", tname), ("field", fname)]);
                self.errors.push(err);
                self.check_expr(val, None);
            }
        }
        let src = self.src(lit_span);
        let last_end = fields.last().map(|(_, _, v)| v.span.end);
        for (pos, (fname, fty)) in declared.iter().enumerate() {
            if order[pos].is_some() {
                continue;
            }
            let nullable = is_nullable(fty);
            let value = if nullable { "null" } else { "value" };
            let built = add_lit_field(&src, lit_span.start, last_end, fname, value);
            // E340 needs a field value to anchor the insertion.
            let fixable = nullable && last_end.is_some() && built.is_some();
            let needed = built.unwrap_or_else(|| format!("{}, {}: {}", src.trim_end(), fname, value));
            if fixable {
                let err = make_error(self.sources, "KRV-E340", lit_span, &src, &needed, &[("field", fname.as_str()), ("type", tname)]);
                let edit = make_edit(self.sources, lit_span.file, lit_span.start, lit_span.end, &needed);
                self.errors.push(with_fix(err, vec![edit]));
            } else {
                let err = make_error(self.sources, "KRV-E310", lit_span, &src, &needed, &[("field", fname.as_str()), ("type", tname)]);
                self.errors.push(err);
            }
        }
        order.into_iter().map(|o| o.unwrap_or(0)).collect()
    }

    fn check_add_node(&mut self, e: &mut Expr) -> (Type, Option<AddCandidate>) {
        let (t, c) = self.check_add_node_inner(e);
        e.ty = t.clone();
        (t, c)
    }

    fn check_add_node_inner(&mut self, e: &mut Expr) -> (Type, Option<AddCandidate>) {
        let (op, left, right) = match &mut e.kind {
            ExprKind::Binary { op, left, right } => (*op, left, right),
            _ => return (Type::Error, None),
        };
        let _ = op;
        let (lt, lcand) = if matches!(left.kind, ExprKind::Binary { op: BinOp::Add, .. }) {
            self.check_add_node(left)
        } else {
            let t = self.check_expr(left, None);
            (t, None)
        };
        let rt = self.check_expr(right, None);
        if lt.is_error() || rt.is_error() {
            let res = if matches!(lt, Type::String) || matches!(rt, Type::String) {
                Type::String
            } else if crate::v1::enabled() && (matches!(lt, Type::Float) || matches!(rt, Type::Float)) {
                Type::Float
            } else {
                Type::Int
            };
            return (res, lcand);
        }
        if is_nullable(&lt) || is_nullable(&rt) {
            let (bad, badty) = if is_nullable(&lt) { (&left.span, &lt) } else { (&right.span, &rt) };
            let inner = unwrap_nullable(badty).unwrap();
            let found_src = self.src(bad);
            let needed = self.type_name(inner);
            let err = make_error(self.sources, "KRV-E324", bad, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
            self.errors.push(err);
            let _ = &lt;
            return (Type::Error, lcand);
        }
        match (&lt, &rt) {
            (Type::Int, Type::Int) => (Type::Int, lcand),
            (Type::Float, Type::Float) if crate::v1::enabled() => (Type::Float, lcand),
            (Type::String, Type::String) => (Type::String, lcand),
            (Type::String, Type::Int) | (Type::Int, Type::String) => {
                let ltext = self.src(&left.span);
                let rtext = self.src(&right.span);
                let found = self.src(&e.span);
                let needed = if matches!(lt, Type::String) {
                    format!("{} + str.from_int({})", ltext, rtext)
                } else {
                    format!("str.from_int({}) + {}", ltext, rtext)
                };
                (Type::String, Some(AddCandidate { span: e.span.clone(), found, needed }))
            }
            (a, b) => {
                let is_num_or_str = |t: &Type| {
                    matches!(t, Type::Int | Type::String)
                        || (crate::v1::enabled() && matches!(t, Type::Float))
                };
                let found = if is_num_or_str(a) { self.type_name(b) } else { self.type_name(a) };
                let needed = if crate::v1::enabled() {
                    "two Ints, two Floats, or two Strings"
                } else {
                    "two Ints or two Strings"
                };
                let err = make_error(self.sources, "KRV-E317", &e.span, &found, needed, &[("op", "+"), ("found", &found)]);
                self.errors.push(err);
                (Type::Error, lcand)
            }
        }
    }

    fn check_binary_other(&mut self, e: &mut Expr) -> Type {
        let span = e.span.clone();
        let (op, left, right) = match &mut e.kind {
            ExprKind::Binary { op, left, right } => (*op, left, right),
            _ => return Type::Error,
        };
        let lt = self.check_expr(left, None);
        let rt = self.check_expr(right, None);
        match op {
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                let is_mod = matches!(op, BinOp::Mod);
                let float_ok = crate::v1::enabled() && !is_mod;
                for (operand, t) in [(&*left, &lt), (&*right, &rt)] {
                    if t.is_error() {
                        continue;
                    }
                    if is_nullable(t) {
                        let inner = unwrap_nullable(t).unwrap();
                        let found_src = self.src(&operand.span);
                        let needed = self.type_name(inner);
                        let err = make_error(self.sources, "KRV-E324", &operand.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                        self.errors.push(err);
                    } else {
                        let ok = matches!(t, Type::Int) || (float_ok && matches!(t, Type::Float));
                        if !ok {
                            let fd = self.type_name(t);
                            let needed = if float_ok { "two Ints or two Floats" } else { "two Ints" };
                            let err = make_error(self.sources, "KRV-E317", &span, &fd, needed, &[("op", op.text()), ("found", &fd)]);
                            self.errors.push(err);
                        }
                    }
                }
                if float_ok
                    && !lt.is_error()
                    && !rt.is_error()
                    && !is_nullable(&lt)
                    && !is_nullable(&rt)
                    && matches!((&lt, &rt), (Type::Float, Type::Int) | (Type::Int, Type::Float))
                {
                    let bad = if matches!(lt, Type::Int | Type::Float | Type::String) { &rt } else { &lt };
                    let fd = self.type_name(bad);
                    let err = make_error(self.sources, "KRV-E317", &span, &fd, "two Ints or two Floats", &[("op", op.text()), ("found", &fd)]);
                    self.errors.push(err);
                }
                if float_ok && matches!((&lt, &rt), (Type::Float, Type::Float)) {
                    Type::Float
                } else {
                    Type::Int
                }
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if lt.is_error() || rt.is_error() {
                    return Type::Bool;
                }
                if is_nullable(&lt) {
                    let inner = unwrap_nullable(&lt).unwrap();
                    let found_src = self.src(&left.span);
                    let needed = self.type_name(inner);
                    let err = make_error(self.sources, "KRV-E324", &left.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                    self.errors.push(err);
                    return Type::Bool;
                }
                if is_nullable(&rt) {
                    let inner = unwrap_nullable(&rt).unwrap();
                    let found_src = self.src(&right.span);
                    let needed = self.type_name(inner);
                    let err = make_error(self.sources, "KRV-E324", &right.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                    self.errors.push(err);
                    return Type::Bool;
                }
                let ok = matches!((&lt, &rt), (Type::Int, Type::Int) | (Type::String, Type::String))
                    || (crate::v1::enabled() && matches!((&lt, &rt), (Type::Float, Type::Float)));
                if !ok {
                    let is_num_or_str = |t: &Type| {
                        matches!(t, Type::Int | Type::String)
                            || (crate::v1::enabled() && matches!(t, Type::Float))
                    };
                    let bad = if is_num_or_str(&lt) { &rt } else { &lt };
                    let fd = self.type_name(bad);
                    let needed = if crate::v1::enabled() {
                        "two Ints, two Floats, or two Strings"
                    } else {
                        "two Ints or two Strings"
                    };
                    let err = make_error(self.sources, "KRV-E317", &span, &fd, needed, &[("op", op.text()), ("found", &fd)]);
                    self.errors.push(err);
                }
                Type::Bool
            }
            BinOp::Eq | BinOp::Ne => {
                if !lt.is_error() && !rt.is_error() {
                    if !eq_compatible(&lt, &rt) {
                        let ld = self.type_name(&lt);
                        let rd = self.type_name(&rt);
                        let err = make_error(self.sources, "KRV-E319", &span, &ld, &rd, &[("left", &ld), ("right", &rd)]);
                        self.errors.push(err);
                    } else if crate::v1::enabled() {
                        let null_check = matches!((&lt, &rt), (Type::Null, Type::Nullable(_)) | (Type::Nullable(_), Type::Null));
                        if !null_check {
                            let (param_bad, fn_bad) = {
                                let defs = &self.env.type_defs;
                                (
                                    contains_param(&lt, defs) || contains_param(&rt, defs),
                                    contains_fn(&lt, defs) || contains_fn(&rt, defs),
                                )
                            };
                            if param_bad {
                                let bad = if contains_param(&lt, &self.env.type_defs) { &lt } else { &rt };
                                let found = self.type_name(bad);
                                let needed = "a type without type parameters";
                                let err = make_error(self.sources, "KRV-E355", &span, &found, needed, &[("found", &found)]);
                                self.errors.push(err);
                            } else if fn_bad {
                                let bad = if contains_fn(&lt, &self.env.type_defs) {
                                    Some(&lt)
                                } else if contains_fn(&rt, &self.env.type_defs) {
                                    Some(&rt)
                                } else {
                                    None
                                };
                                if let Some(t) = bad {
                                    let found = self.type_name(t);
                                    let needed = "a type without function values";
                                    let err = make_error(self.sources, "KRV-E354", &span, &found, needed, &[("found", &found)]);
                                    self.errors.push(err);
                                }
                            }
                        }
                    }
                }
                Type::Bool
            }
            _ => Type::Error,
        }
    }

    fn check_field_expr(&mut self, e: &mut Expr, base: &mut Expr, name: &str, member_span: &Span) -> Type {
        let span = e.span.clone();
        let mut resolved_base: Option<(String, Type)> = None;
        match &base.kind {
            ExprKind::GenericName { name: gname, name_span, type_args } => {
                let (gname_c, gspan, args_c) = (gname.clone(), name_span.clone(), type_args.clone());
                let t = self.resolve_literal_type(&gname_c, &gspan, &args_c, &base.span);
                if t.is_error() {
                    e.res = Res::Error;
                    return Type::Error;
                }
                resolved_base = Some((gname_c, t));
            }
            ExprKind::Name(bname) => {
                let bname_c = bname.clone();
                if self.lookup_local(&bname_c).is_none() {
                    let known = if crate::v1::enabled() {
                        self.known_type_name(&bname_c)
                    } else {
                        self.type_lookup(&bname_c).is_some()
                    };
                    if known {
                        let t = if crate::v1::enabled() {
                            self.resolve_literal_type(&bname_c, &base.span, &[], &base.span)
                        } else {
                            self.type_lookup(&bname_c).unwrap_or(Type::Error)
                        };
                        if t.is_error() {
                            if crate::v1::enabled() {
                                e.res = Res::Error;
                                return Type::Error;
                            }
                        } else {
                            resolved_base = Some((bname_c.clone(), t));
                        }
                    } else if is_namespace(&bname_c) {
                        let src = self.src(&span);
                        let err = make_error(self.sources, "KRV-E330", &span, &src, "function name or constructor", &[("found", &src)]);
                        self.errors.push(err);
                        e.res = Res::Error;
                        return Type::Error;
                    }
                }
            }
            _ => {}
        }
        if let Some((bname_c, t)) = resolved_base {
            if let Some(id) = type_id_of(&t) {
                let def = self.env.type_defs.get(id as usize).cloned();
                if let Some(def) = def {
                    if def.kind == TypeKind::Union {
                        if let Some((vidx, vi)) = def.variant(name) {
                            if vi.payload == 0 {
                                e.res = Res::VariantUnit(id, vidx as i32);
                                return t;
                            }
                        }
                        let nc = name.to_string();
                        let err = make_error(self.sources, "KRV-E312", member_span, &nc, "declared variant with the right payload form", &[("variant", &nc), ("type", &bname_c)]);
                        self.errors.push(err);
                        e.res = Res::Error;
                        return Type::Error;
                    }
                }
            }
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &bname_c), ("name", name)]);
            self.errors.push(err);
            e.res = Res::Error;
            return Type::Error;
        }
        let bt = self.check_expr(base, None);
        if bt.is_error() {
            e.res = Res::Error;
            return Type::Error;
        }
        if let Type::Nullable(inner) = &bt {
            let found_src = self.src(&base.span);
            let needed = self.type_name(inner);
            let err = make_error(self.sources, "KRV-E324", &base.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
            self.errors.push(err);
            e.res = Res::Error;
            return Type::Error;
        }
        let (res, ty) = self.field_on_type(&bt, name, member_span);
        e.res = res;
        ty
    }

    fn nullable_result(t: Type) -> Type {
        match t {
            Type::Error | Type::Null | Type::Nullable(_) => t,
            other => Type::Nullable(Box::new(other)),
        }
    }

    fn e349(&mut self, span: &Span, base_ty: &Type) -> Type {
        let found = self.type_name(base_ty);
        let needed = match base_ty {
            Type::Null => "`T | Null` (where `T` is a value type)".to_string(),
            other => format!("{} | Null", self.type_name(other)),
        };
        let err = make_error(self.sources, "KRV-E349", span, &found, &needed, &[("found", &found)]);
        self.errors.push(err);
        Type::Error
    }

    /// Resolve a field or built-in property on the underlying value type of a
    /// safe field access (`?.`). Reuses the member diagnostics of plain access.
    fn field_on_type(&mut self, inner: &Type, name: &str, member_span: &Span) -> (Res, Type) {
        if let Type::Param(p) = inner {
            if let Some((_bound, fty)) = self.bound_field(*p, name) {
                return (Res::BoundField(name.to_string()), fty);
            }
            let td = self.type_name(inner);
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
            self.errors.push(err);
            return (Res::Error, Type::Error);
        }
        if matches!(inner, Type::String | Type::List(_) | Type::Map(_)) {
            if name == "len" {
                return (Res::Method("len".to_string()), Type::Int);
            }
            if name == "length" {
                let err = make_error(self.sources, "KRV-E308", member_span, ".length", ".len", &[]);
                let edit = make_edit(self.sources, member_span.file, member_span.start, member_span.end, ".len");
                self.errors.push(with_fix(err, vec![edit]));
                return (Res::Error, Type::Int);
            }
            if matches!(inner, Type::Map(_)) && name == "size" {
                let td = self.type_name(inner);
                self.member_fix(member_span, member_span, &td, ".size", ".len");
                return (Res::Error, Type::Int);
            }
            let td = self.type_name(inner);
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
            self.errors.push(err);
            return (Res::Error, Type::Error);
        }
        if let Some(id) = type_id_of(inner) {
            let def = self.env.type_defs[id as usize].clone();
            if def.kind == TypeKind::Struct {
                if let Some(idx) = def.fields.iter().position(|(f, _)| f == name) {
                    return (Res::FieldGet(idx as i32, false), def.fields[idx].1.clone());
                }
            }
            let td = self.type_name(inner);
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
            self.errors.push(err);
            return (Res::Error, Type::Error);
        }
        let td = self.type_name(inner);
        let found = format!(".{}", name);
        let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
        self.errors.push(err);
        (Res::Error, Type::Error)
    }

    fn check_safe_field(&mut self, e: &mut Expr, base: &mut Expr, name: &str, member_span: &Span) -> Type {
        let bt = self.check_expr(base, None);
        if bt.is_error() {
            e.res = Res::Error;
            return Type::Error;
        }
        let inner = match &bt {
            Type::Nullable(inner) => (**inner).clone(),
            other => {
                let other = other.clone();
                self.e349(&base.span, &other);
                e.res = Res::Error;
                return Type::Error;
            }
        };
        let (res, ty) = self.field_on_type(&inner, name, member_span);
        e.res = res;
        if ty.is_error() {
            Type::Error
        } else {
            Self::nullable_result(ty)
        }
    }

    fn check_safe_index(&mut self, e: &mut Expr, base: &mut Expr, index: &mut Expr) -> Type {
        let bt = self.check_expr(base, None);
        let it = self.check_expr(index, Some(&Type::Int));
        if !matches!(it, Type::Int | Type::Error) {
            let fd = self.type_name(&it);
            let err = make_error(self.sources, "KRV-E320", &index.span, &fd, "Int", &[("found", &fd)]);
            self.errors.push(err);
        }
        if bt.is_error() {
            e.res = Res::Error;
            return Type::Error;
        }
        let inner = match &bt {
            Type::Nullable(inner) => (**inner).clone(),
            other => {
                let other = other.clone();
                self.e349(&base.span, &other);
                e.res = Res::Error;
                return Type::Error;
            }
        };
        match inner {
            Type::List(elem) => {
                e.res = Res::ListGet;
                Self::nullable_result((*elem).clone())
            }
            Type::String => {
                e.res = Res::StrIndex;
                Self::nullable_result(Type::String)
            }
            other => {
                let fd = self.type_name(&other);
                let err = make_error(self.sources, "KRV-E321", &base.span, &fd, "[T] or String", &[("found", &fd)]);
                self.errors.push(err);
                e.res = Res::Error;
                Type::Error
            }
        }
    }

    fn check_safe_call(&mut self, e: &mut Expr, base: &mut Expr, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
        let bt = self.check_expr(base, None);
        if bt.is_error() {
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        let inner = match &bt {
            Type::Nullable(inner) => (**inner).clone(),
            other => {
                let other = other.clone();
                self.e349(&base.span, &other);
                for a in args.iter_mut() {
                    self.check_expr(a, None);
                }
                e.res = Res::Error;
                return Type::Error;
            }
        };
        if crate::v1::enabled() {
            if let Some(id) = type_id_of(&inner) {
                let def = self.env.type_defs[id as usize].clone();
                if def.kind == TypeKind::Struct {
                    if let Some(idx) = def.fields.iter().position(|(f, _)| f == name) {
                        let fty = def.fields[idx].1.clone();
                        if let Type::Fn(f) = &fty {
                            let text = format!("{}?.{}", self.src(&base.span), name);
                            self.record_fn_type_needs(&f.needs, &text, &e.span);
                            let params = f.params.clone();
                            self.check_args_against(&text, args, &params, &e.span);
                            e.res = Res::SafeFieldFnCall(idx as i32);
                            let ret = f.ret.as_ref().map(|r| (**r).clone()).unwrap_or(Type::Null);
                            return Self::nullable_result(ret);
                        } else {
                            let found = self.type_name(&fty);
                            let err = make_error(self.sources, "KRV-E353", member_span, &found, "fn(...)", &[("found", &found)]);
                            self.errors.push(err);
                            for a in args.iter_mut() {
                                self.check_expr(a, None);
                            }
                            e.res = Res::Error;
                            return Type::Error;
                        }
                    }
                }
            }
        }
        let ty = self.check_method_call(e, &inner, name, member_span, args);
        if ty.is_error() {
            Type::Error
        } else {
            Self::nullable_result(ty)
        }
    }
}
