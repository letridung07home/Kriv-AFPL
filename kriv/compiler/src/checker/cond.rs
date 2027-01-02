use std::collections::HashSet;

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::context::{Checker, CondInfo, Local};
use super::model::*;
use super::types::{emit_e103, fits, is_nullable};
fn unwrap_parens(mut e: &Expr) -> &Expr {
    while let ExprKind::Paren(inner) = &e.kind {
        e = inner;
    }
    e
}

impl<'a> Checker<'a> {
    pub(super) fn check_cond_expr(&mut self, e: &mut Expr) -> CondInfo {
        // Handle and/or without taking a second mutable borrow of e.
        if let ExprKind::Binary { op, left, right } = &mut e.kind {
            match op {
                BinOp::And => {
                    let li = self.check_cond_expr(left);
                    let saved = self.narrow.clone();
                    self.apply_narrow(&li.then_narrow);
                    let ri = self.check_cond_expr(right);
                    self.narrow = saved;
                    e.ty = Type::Bool;
                    let mut then = li.then_narrow.clone();
                    then.extend(ri.then_narrow);
                    return CondInfo { then_narrow: then, else_narrow: Vec::new() };
                }
                BinOp::Or => {
                    let li = self.check_cond_expr(left);
                    let saved = self.narrow.clone();
                    self.apply_narrow(&li.else_narrow);
                    let ri = self.check_cond_expr(right);
                    self.narrow = saved;
                    e.ty = Type::Bool;
                    let mut els = li.else_narrow.clone();
                    els.extend(ri.else_narrow);
                    return CondInfo { then_narrow: Vec::new(), else_narrow: els };
                }
                _ => {}
            }
        }
        match &mut e.kind {
            ExprKind::Paren(inner) => {
                let info = self.check_cond_expr(inner);
                e.ty = Type::Bool;
                info
            }
            ExprKind::Unary { op: UnOp::Not, expr } => {
                let inner_info = self.check_not_operand(expr);
                e.ty = Type::Bool;
                CondInfo { then_narrow: inner_info.else_narrow, else_narrow: inner_info.then_narrow }
            }
            ExprKind::Binary { op: BinOp::Eq, .. } | ExprKind::Binary { op: BinOp::Ne, .. } => {
                self.check_expr(e, Some(&Type::Bool));
                self.cond_narrow_from_eq(e)
            }
            _ => {
                let t = self.check_expr(e, Some(&Type::Bool));
                if let Type::Nullable(inner) = t.clone() {
                    let found_src = self.src(&e.span);
                    let needed = format!("{} != null", found_src);
                    let err = make_error(self.sources, "KRV-E306", &e.span, &found_src, &needed, &[]);
                    let edit = make_edit(self.sources, e.span.file, e.span.start, e.span.end, &needed);
                    self.errors.push(with_fix(err, vec![edit]));
                    e.ty = Type::Bool;
                    let mut then_narrow = Vec::new();
                    if let ExprKind::Name(name) = &e.kind {
                        if let Some((b, raw)) = self.lookup_local_raw(name) {
                            if is_nullable(&raw) {
                                then_narrow.push((b, (*inner).clone()));
                            }
                        }
                    }
                    CondInfo { then_narrow, else_narrow: Vec::new() }
                } else if !matches!(t, Type::Bool | Type::Error) {
                    let fd = self.type_name(&t);
                    let err = make_error(self.sources, "KRV-E305", &e.span, &fd, "Bool expression", &[("found", &fd)]);
                    self.errors.push(err);
                    e.ty = Type::Bool;
                    CondInfo::default()
                } else {
                    CondInfo::default()
                }
            }
        }
    }

    pub(super) fn check_not_operand(&mut self, inner: &mut Expr) -> CondInfo {
        let t = self.check_expr(inner, Some(&Type::Bool));
        if !matches!(t, Type::Bool | Type::Error) {
            let fd = self.type_name(&t);
            let err = make_error(self.sources, "KRV-E305", &inner.span, &fd, "Bool expression", &[("found", &fd)]);
            self.errors.push(err);
            return CondInfo::default();
        }
        let target = unwrap_parens(inner);
        if matches!(target.kind, ExprKind::Binary { op: BinOp::Eq, .. } | ExprKind::Binary { op: BinOp::Ne, .. }) {
            return self.cond_narrow_from_eq(target);
        }
        CondInfo::default()
    }

    fn cond_narrow_from_eq(&self, e: &Expr) -> CondInfo {
        if let ExprKind::Binary { op, left, right } = &e.kind {
            let (is_ne, l, r) = (matches!(op, BinOp::Ne), unwrap_parens(left), unwrap_parens(right));
            let mut pair: Option<(u32, Type)> = None;
            if let (ExprKind::Name(name), ExprKind::Null) = (&l.kind, &r.kind) {
                if let Some((b, raw)) = self.lookup_local_raw(name) {
                    if let Type::Nullable(inner) = raw {
                        pair = Some((b, *inner));
                    }
                }
            } else if let (ExprKind::Null, ExprKind::Name(name)) = (&l.kind, &r.kind) {
                if let Some((b, raw)) = self.lookup_local_raw(name) {
                    if let Type::Nullable(inner) = raw {
                        pair = Some((b, *inner));
                    }
                }
            }
            if let Some(p) = pair {
                if is_ne {
                    return CondInfo { then_narrow: vec![p], else_narrow: Vec::new() };
                } else {
                    return CondInfo { then_narrow: Vec::new(), else_narrow: vec![p] };
                }
            }
        }
        CondInfo::default()
    }

    pub(super) fn check_match(&mut self, span: &Span, scrutinee: &mut Expr, arms: &mut Vec<MatchArm>, is_value: bool, expected: Option<&Type>) -> Type {
        let st = self.check_expr(scrutinee, None);
        let union_id = match &st {
            Type::Union(id) => Some(*id),
            Type::Json => Some(JSON_TYPE_ID),
            _ => None,
        };
        let mut covered: HashSet<i32> = HashSet::new();
        let mut catch_all = false;
        let mut common: Option<Type> = None;
        for arm in arms.iter_mut() {
            self.push_scope();
            let mut bindings: Vec<(String, Span)> = Vec::new();
            self.check_pattern(&mut arm.pat, &st, union_id, true, &mut bindings, &mut covered, &mut catch_all);
            match &mut arm.body {
                ArmBody::Block(b) => {
                    if is_value {
                        let src = self.src(&b.span);
                        let err = make_error(self.sources, "KRV-E316", &arm.span, &src, "expression arm", &[]);
                        self.errors.push(err);
                    }
                    self.check_block(b, 1);
                }
                ArmBody::Expr(e) => {
                    let exp = if is_value {
                        if let Some(c) = &common {
                            Some(c.clone())
                        } else {
                            expected.cloned()
                        }
                    } else {
                        None
                    };
                    let t = self.check_expr(e, exp.as_ref());
                    if is_value {
                        match &common {
                            None => {
                                if !t.is_error() {
                                    common = Some(t.clone());
                                }
                            }
                            Some(c) => {
                                if !t.is_error() && !fits(&t, c) {
                                    let fd = self.type_name(&t);
                                    let nd = self.type_name(c);
                                    let err = make_error(self.sources, "KRV-E314", &e.span, &fd, &nd, &[("found", &fd), ("needed", &nd)]);
                                    self.errors.push(err);
                                }
                            }
                        }
                    }
                }
            }
            self.pop_scope();
        }
        if let Some(id) = union_id {
            if !catch_all {
                let def = &self.env.type_defs[id as usize];
                let missing: Vec<String> = def
                    .variants
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !covered.contains(&(*i as i32)))
                    .map(|(_, v)| v.name.clone())
                    .collect();
                if !missing.is_empty() {
                    let m = missing.join(", ");
                    let err = make_error(
                        self.sources,
                        "KRV-E313",
                        span,
                        &format!("missing {}", m),
                        "arms covering all variants",
                        &[("variants", &m)],
                    );
                    self.errors.push(err);
                }
            }
        } else if !catch_all && !st.is_error() {
            let err = make_error(
                self.sources,
                "KRV-E313",
                span,
                "match without `_`",
                "a catch-all arm `_`",
                &[("variants", "`_`")],
            );
            self.errors.push(err);
        }
        if is_value {
            common.unwrap_or(Type::Error)
        } else {
            Type::Error
        }
    }

    fn pat_binding(&mut self, name: &str, span: &Span, ty: Type, bindings: &mut Vec<(String, Span)>, out: &mut u32) {
        if bindings.iter().any(|(n, _)| n == name) {
            let err = make_error(
                self.sources,
                "KRV-E335",
                span,
                name,
                "distinct names",
                &[("name", name)],
            );
            self.errors.push(err);
        } else {
            bindings.push((name.to_string(), span.clone()));
        }
        let b = self.fresh_binding();
        self.note_local(b);
        *out = b;
        if let Some(scope) = self.scopes.last_mut() {
            scope.push(Local { name: name.to_string(), binding: b, ty });
        }
    }

    fn bind_payload_errors(&mut self, payload: &mut PatPayload, bindings: &mut Vec<(String, Span)>) {
        match payload {
            PatPayload::Unit => {}
            PatPayload::Tuple(pats) => {
                for p in pats.iter_mut() {
                    self.bind_pat_error(p, bindings);
                }
            }
            PatPayload::Named(fs) => {
                for (_, _, p) in fs.iter_mut() {
                    self.bind_pat_error(p, bindings);
                }
            }
        }
    }

    fn bind_pat_error(&mut self, pat: &mut Pat, bindings: &mut Vec<(String, Span)>) {
        let span = pat.span.clone();
        match &mut pat.kind {
            PatKind::Binding { name, binding } => {
                let name_c = name.clone();
                let mut out = *binding;
                self.pat_binding(&name_c, &span, Type::Error, bindings, &mut out);
                *binding = out;
            }
            PatKind::Variant { payload, .. } => {
                self.bind_payload_errors(payload, bindings);
            }
            _ => {}
        }
    }

    fn pat_mismatch(&mut self, span: &Span, needed: &Type) {
        let nd = self.type_name(needed);
        let found = self.src(span);
        let err = make_error(self.sources, "KRV-E315", span, &found, &nd, &[("needed", &nd)]);
        self.errors.push(err);
    }

    fn check_pattern(
        &mut self,
        pat: &mut Pat,
        st: &Type,
        union_id: Option<i32>,
        top: bool,
        bindings: &mut Vec<(String, Span)>,
        covered: &mut HashSet<i32>,
        catch_all: &mut bool,
    ) {
        let pspan = pat.span.clone();
        match &mut pat.kind {
            PatKind::Wildcard => {
                if top {
                    *catch_all = true;
                }
            }
            PatKind::Binding { name, binding } => {
                if top {
                    *catch_all = true;
                }
                let ty = st.clone();
                let b = *binding;
                let mut out = b;
                let name_c = name.clone();
                self.pat_binding(&name_c, &pat.span, ty, bindings, &mut out);
                *binding = out;
            }
            PatKind::Int(_) => {
                let ok = matches!(st, Type::Int | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::Int | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Float(_) => {
                let ok = matches!(st, Type::Float | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::Float | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Str(_) => {
                let ok = matches!(st, Type::String | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::String | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Bool(_) => {
                let ok = matches!(st, Type::Bool | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::Bool | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Null => {
                let ok = matches!(st, Type::Null | Type::Nullable(_) | Type::Error);
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Variant { ty, ty_span, variant, payload, res, .. } => {
                let union_id = union_id.or_else(|| match st {
                    Type::Union(id) => Some(*id),
                    _ => None,
                });
                let Some(uid) = union_id else {
                    if !st.is_error() {
                        self.pat_mismatch(&pspan, st);
                    }
                    return;
                };
                let def_uid = self.env.type_defs[uid as usize].clone();
                let mut matched = false;
                let mut err_reported = false;
                if *ty == "Json" {
                    matched = uid == JSON_TYPE_ID;
                } else if crate::v1::enabled() && ty == "Result" {
                    matched = self
                        .env
                        .result_idx
                        .map(|r| def_uid.decl_idx >= 0 && def_uid.decl_idx as usize == r)
                        .unwrap_or(false);
                } else {
                    let info = &self.env.infos[self.module];
                    let looked = info
                        .top
                        .get(ty)
                        .cloned()
                        .or_else(|| info.import_scope.get(ty).map(|(_, i)| i.clone()));
                    match looked {
                        Some(TopItem::Type(tid)) => {
                            let pdef = self.env.type_defs.get(tid as usize).cloned();
                            matched = tid == uid
                                || (def_uid.decl_idx >= 0
                                    && pdef.map(|d| d.decl_idx == def_uid.decl_idx).unwrap_or(false));
                        }
                        Some(TopItem::GenericType(didx)) => {
                            matched = def_uid.decl_idx >= 0 && def_uid.decl_idx as usize == didx;
                        }
                        Some(TopItem::Alias(aidx)) => {
                            let cyclic = self.env.aliases[aidx].cyclic;
                            let resolved = self.env.aliases[aidx].resolved.clone();
                            if cyclic {
                                err_reported = true;
                            } else {
                                match resolved {
                                    Some(Type::Union(pid)) => {
                                        matched = pid == uid
                                            || (def_uid.decl_idx >= 0
                                                && self.env.type_defs.get(pid as usize).map(|d| d.decl_idx == def_uid.decl_idx).unwrap_or(false));
                                    }
                                    Some(Type::Json) => matched = uid == JSON_TYPE_ID,
                                    Some(Type::Error) | None => err_reported = true,
                                    _ => matched = false,
                                }
                            }
                        }
                        Some(TopItem::Interface(_)) => {
                            let tyc = ty.clone();
                            let err = make_error(self.sources, "KRV-E356", ty_span, &tyc, "a type", &[("found", &tyc)]);
                            self.errors.push(err);
                            err_reported = true;
                        }
                        Some(TopItem::Fn(_)) | None => {
                            let builtin = matches!(
                                ty.as_str(),
                                "Int" | "Bool" | "String" | "Null" | "Json" | "HttpRequest" | "HttpResponse" | "Tcp" | "Map"
                            ) || (crate::v1::enabled() && ty == "Result");
                            if builtin {
                                matched = false;
                            } else {
                                let info = self.env.infos[self.module].clone();
                                let mut imp_found = None;
                                for (i, imp) in info.imports.iter().enumerate() {
                                    if imp.module < self.env.infos.len() {
                                        if let Some(item) = self.env.infos[imp.module].top.get(ty) {
                                            if item.is_type_like() {
                                                imp_found = Some(i);
                                                break;
                                            }
                                        }
                                    }
                                }
                                if let Some(imp) = imp_found {
                                    emit_e103(self.sources, &info, imp, ty, self.errors);
                                } else {
                                    let tyc = ty.clone();
                                    let err = make_error(self.sources, "KRV-E110", ty_span, &tyc, "declared type", &[("type", &tyc)]);
                                    self.errors.push(err);
                                }
                                err_reported = true;
                            }
                        }
                    }
                }
                if !matched {
                    if err_reported {
                        if top {
                            *catch_all = true;
                        }
                        self.bind_payload_errors(payload, bindings);
                    } else {
                        self.pat_mismatch(&pspan, st);
                    }
                    return;
                }
                let Some((vidx, vi)) = def_uid.variant(variant) else {
                    self.pat_mismatch(&pspan, st);
                    return;
                };
                let vi_name = vi.name.clone();
                let vi_payload = vi.payload;
                let vi_fields = vi.fields.clone();
                let _ = vi_name;
                let mut order: Vec<usize> = Vec::new();
                match (&mut *payload, vi_payload) {
                    (PatPayload::Unit, 0) => {}
                    (PatPayload::Tuple(pats), 1) => {
                        if pats.len() != vi_fields.len() {
                            self.pat_mismatch(&pspan, st);
                        }
                        for (i, p) in pats.iter_mut().enumerate() {
                            let fty = vi_fields.get(i).map(|(_, t)| t.clone()).unwrap_or(Type::Error);
                            self.check_pattern(p, &fty, None, false, bindings, covered, catch_all);
                        }
                    }
                    (PatPayload::Named(pfields), 2) => {
                        let mut seen_fields: HashSet<String> = HashSet::new();
                        order = vec![usize::MAX; vi_fields.len()];
                        for (pidx, (fname, _, p)) in pfields.iter_mut().enumerate() {
                            if let Some(pos) = vi_fields.iter().position(|(n, _)| n == fname) {
                                if seen_fields.insert(fname.clone()) {
                                    order[pos] = pidx;
                                } else {
                                    self.pat_mismatch(&pspan, st);
                                }
                                let fty = vi_fields[pos].1.clone();
                                self.check_pattern(p, &fty, None, false, bindings, covered, catch_all);
                            } else {
                                self.pat_mismatch(&pspan, st);
                            }
                        }
                        if seen_fields.len() != vi_fields.len() {
                            self.pat_mismatch(&pspan, st);
                        }
                    }
                    _ => {
                        self.pat_mismatch(&pspan, st);
                    }
                }
                res.type_id = uid;
                res.variant = vidx as i32;
                res.field_order = order;
                res.named = vi_payload == 2;
                if top {
                    covered.insert(vidx as i32);
                }
            }
        }
    }
}
