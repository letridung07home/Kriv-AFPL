use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::context::Checker;
use super::is_namespace;
use super::model::*;
use super::types::{contains_any_param, emit_e103, fits, is_nullable, type_id_of};
use std::collections::HashMap;

/// TypeScript member names that map to one exact Kriv member name.
fn ts_member_target(bt: &Type, name: &str) -> Option<&'static str> {
    match bt {
        Type::String => match name {
            "toUpperCase" => Some(".to_upper"),
            "toLowerCase" => Some(".to_lower"),
            "startsWith" => Some(".starts_with"),
            "endsWith" => Some(".ends_with"),
            "indexOf" => Some(".index_of"),
            "includes" => Some(".contains"),
            _ => None,
        },
        Type::Map(_) => match name {
            "delete" => Some(".remove"),
            _ => None,
        },
        _ => None,
    }
}

impl<'a> Checker<'a> {
    pub(super) fn check_args_against(&mut self, fn_path: &str, args: &mut Vec<Expr>, params: &[Type], call_span: &Span) -> bool {
        if args.len() != params.len() {
            let needed = params.len().to_string();
            let found = args.len().to_string();
            // With no arguments to point at, report the call itself.
            let span = args.first().map_or_else(|| call_span.clone(), |a| a.span.clone());
            let err = make_error(
                self.sources,
                "KRV-E322",
                &span,
                &found,
                &needed,
                &[("fn", fn_path), ("needed", &needed), ("found", &found)],
            );
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            return false;
        }
        for (i, (a, p)) in args.iter_mut().zip(params.iter()).enumerate() {
            let t = self.check_expr(a, Some(p));
            self.check_expected_arg(a, &t, p, fn_path, i + 1);
        }
        true
    }

    pub(super) fn callee_text(&self, callee: &Expr) -> String {
        let mut c = callee;
        while let ExprKind::Paren(inner) = &c.kind {
            c = inner;
        }
        if matches!(c.kind, ExprKind::Lambda(_)) {
            return "function".to_string();
        }
        self.src(&callee.span)
    }

    /// Check a call through a function value of type `ty`: argument checks,
    /// capability requirements at the call site, and the `KRV-E353` error for a
    /// non-function value.
    fn check_value_call(&mut self, e: &mut Expr, callee: &Expr, ty: &Type, args: &mut Vec<Expr>) -> Type {
        match ty {
            Type::Fn(f) => {
                let text = self.callee_text(callee);
                if crate::v1::enabled() {
                    self.record_fn_type_needs(&f.needs, &text, &e.span);
                }
                let params = f.params.clone();
                self.check_args_against(&text, args, &params, &e.span);
                e.res = Res::FnCall;
                f.ret.as_ref().map(|r| (**r).clone()).unwrap_or(Type::Null)
            }
            Type::Error => {
                for a in args.iter_mut() {
                    self.check_expr(a, None);
                }
                e.res = Res::Error;
                Type::Error
            }
            other => {
                let found = self.type_name(other);
                let err = make_error(self.sources, "KRV-E353", &callee.span, &found, "fn(...)", &[("found", &found)]);
                self.errors.push(err);
                for a in args.iter_mut() {
                    self.check_expr(a, None);
                }
                e.res = Res::Error;
                Type::Error
            }
        }
    }

    pub(super) fn check_call_expr(&mut self, e: &mut Expr, callee: &mut Expr, args: &mut Vec<Expr>) -> Type {
        if let ExprKind::Name(name) = &callee.kind {
            let name_c = name.clone();
            if crate::v1::enabled() {
                if let Some((b, ty)) = self.lookup_local(&name_c) {
                    callee.res = Res::Local(b);
                    callee.ty = ty.clone();
                    self.record_capture(b);
                    return self.check_value_call(e, callee, &ty, args);
                }
            }
            return self.check_call_name(e, &name_c, &callee.span, args);
        }
        if matches!(callee.kind, ExprKind::Field { .. }) {
            let kind = std::mem::replace(&mut callee.kind, ExprKind::Error);
            if let ExprKind::Field { mut base, name, member_span } = kind {
                let ty = self.check_field_call_expr(e, callee, &mut base, &name, &member_span, args);
                callee.kind = ExprKind::Field { base, name, member_span };
                return ty;
            }
        }
        let t = self.check_expr(callee, None);
        if t.is_error() {
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        if crate::v1::enabled() {
            return self.check_value_call(e, callee, &t, args);
        }
        for a in args.iter_mut() {
            self.check_expr(a, None);
        }
        let src = self.src(&callee.span);
        let err = make_error(self.sources, "KRV-E330", &callee.span, &src, "function name or constructor", &[("found", &src)]);
        self.errors.push(err);
        e.res = Res::Error;
        Type::Error
    }

    fn check_field_call_expr(&mut self, e: &mut Expr, callee: &mut Expr, base: &mut Expr, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
        if let ExprKind::GenericName { name: gname, name_span, type_args } = &base.kind {
            let (gname_c, gspan, args_c) = (gname.clone(), name_span.clone(), type_args.clone());
            let t = self.resolve_literal_type(&gname_c, &gspan, &args_c, &base.span);
            if t.is_error() {
                for a in args.iter_mut() {
                    self.check_expr(a, None);
                }
                e.res = Res::Error;
                return Type::Error;
            }
            base.ty = t.clone();
            let mut tt = t;
            return self.check_variant_ctor(e, &gname_c, &mut tt, name, member_span, args, &base.span);
        }
        if let ExprKind::Name(bname) = &base.kind {
            let bname_c = bname.clone();
            if self.lookup_local(&bname_c).is_none() {
                if crate::v1::enabled() {
                    if self.known_type_name(&bname_c) {
                        let t = self.resolve_literal_type(&bname_c, &base.span, &[], &base.span);
                        if t.is_error() {
                            for a in args.iter_mut() {
                                self.check_expr(a, None);
                            }
                            e.res = Res::Error;
                            return Type::Error;
                        }
                        base.ty = t.clone();
                        let mut tt = t;
                        return self.check_variant_ctor(e, &bname_c, &mut tt, name, member_span, args, &base.span);
                    }
                } else if let Some(t) = self.type_lookup(&bname_c) {
                    let mut tt = t.clone();
                    return self.check_variant_ctor(e, &bname_c, &mut tt, name, member_span, args, &base.span);
                }
                if is_namespace(&bname_c) {
                    base.ty = Type::Error;
                    base.res = Res::Namespace(bname_c.clone());
                    if bname_c == "fake" {
                        return self.check_fake_call(e, name, member_span, args);
                    }
                    return self.check_stdlib_call(e, &bname_c, name, member_span, args);
                }
            }
        }
        let bt = self.check_expr(base, None);
        if bt.is_error() {
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        if let Type::Nullable(inner) = &bt {
            let found_src = self.src(&base.span);
            let needed = self.type_name(inner);
            let err = make_error(self.sources, "KRV-E324", &base.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        if crate::v1::enabled() {
            if let Type::Param(p) = &bt {
                if let Some((_bound, fty)) = self.bound_field(*p, name) {
                    callee.ty = fty.clone();
                    callee.res = Res::BoundField(name.to_string());
                    if matches!(&fty, Type::Fn(_)) {
                        return self.check_value_call(e, callee, &fty, args);
                    }
                    let found = self.type_name(&fty);
                    let err = make_error(self.sources, "KRV-E353", &callee.span, &found, "fn(...)", &[("found", &found)]);
                    self.errors.push(err);
                    for a in args.iter_mut() {
                        self.check_expr(a, None);
                    }
                    e.res = Res::Error;
                    return Type::Error;
                }
                let td = self.type_name(&bt);
                let found = format!(".{}", name);
                let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
                self.errors.push(err);
                for a in args.iter_mut() {
                    self.check_expr(a, None);
                }
                e.res = Res::Error;
                return Type::Error;
            }
            if let Some(id) = type_id_of(&bt) {
                let def = self.env.type_defs[id as usize].clone();
                if def.kind == TypeKind::Struct {
                    if let Some(idx) = def.fields.iter().position(|(f, _)| f == name) {
                        let fty = def.fields[idx].1.clone();
                        callee.ty = fty.clone();
                        callee.res = Res::FieldGet(idx as i32, false);
                        return self.check_value_call(e, callee, &fty, args);
                    }
                }
            }
        }
        self.check_method_call(e, &bt, name, member_span, args)
    }

    fn check_call_name(&mut self, e: &mut Expr, name: &str, callee_span: &Span, args: &mut Vec<Expr>) -> Type {
        if self.lookup_local(name).is_some() {
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            let err = make_error(self.sources, "KRV-E330", callee_span, name, "function name or constructor", &[("found", name)]);
            self.errors.push(err);
            e.res = Res::Error;
            return Type::Error;
        }
        if matches!(name, "min" | "max") {
            let params = [Type::Int, Type::Int];
            self.check_args_against(name, args, &params, &e.span);
            e.res = Res::BuiltinFn(name.to_string());
            return Type::Int;
        }
        let item = {
            let info = &self.env.infos[self.module];
            info.top
                .get(name)
                .cloned()
                .or_else(|| info.import_scope.get(name).map(|(_, i)| i.clone()))
        };
        if let Some(item) = item {
            match item {
                TopItem::Fn(sig_idx) => {
                    let is_generic = self.env.fn_sigs[sig_idx].is_generic();
                    if crate::v1::enabled() && is_generic {
                        return self.check_generic_call(e, name, callee_span, sig_idx, args);
                    }
                    return self.check_project_call(e, name, sig_idx, args);
                }
                TopItem::Type(_) | TopItem::GenericType(_) | TopItem::Alias(_) | TopItem::Interface(_) => {
                    for a in args.iter_mut() {
                        self.check_expr(a, None);
                    }
                    let err = make_error(self.sources, "KRV-E330", callee_span, name, "function name or constructor", &[("found", name)]);
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
            }
        }
        for a in args.iter_mut() {
            self.check_expr(a, None);
        }
        if let Some(imp) = self.find_import_with_item(name, false).or_else(|| self.find_import_with_item(name, true)) {
            let info = self.env.infos[self.module].clone();
            emit_e103(self.sources, &info, imp, name, self.errors);
        } else {
            self.err_e101(callee_span, name);
        }
        e.res = Res::Error;
        Type::Error
    }

    fn check_project_call(&mut self, e: &mut Expr, name: &str, sig_idx: usize, args: &mut Vec<Expr>) -> Type {
        let sig = self.env.fn_sigs[sig_idx].clone();
        let params: Vec<Type> = sig.params.iter().map(|(_, t)| t.clone()).collect();
        self.check_args_against(name, args, &params, &e.span);
        let declared = declared_caps(&sig.needs);
        self.record_named_call(sig.module, &sig.name.clone(), &declared);
        e.res = Res::FnRef(sig.module, sig.name.clone());
        sig.ret.clone().unwrap_or(Type::Null)
    }

    fn check_variant_ctor(&mut self, e: &mut Expr, ty_name: &str, found_ty: &mut Type, variant: &str, member_span: &Span, args: &mut Vec<Expr>, ty_span: &Span) -> Type {
        let tname = ty_name.to_string();
        let Some(id) = type_id_of(found_ty).filter(|id| self.env.type_defs[*id as usize].kind == TypeKind::Union) else {
            let nt = if self.type_lookup(&tname).is_none() { tname.clone() } else { tname.clone() };
            let _ = ty_span;
            let err = make_error(self.sources, "KRV-E312", member_span, variant, "declared variant with the right payload form", &[("variant", variant), ("type", &nt)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        };
        let def = self.env.type_defs[id as usize].clone();
        let Some((vidx, vi)) = def.variant(variant) else {
            let err = make_error(self.sources, "KRV-E312", member_span, variant, "declared variant with the right payload form", &[("variant", variant), ("type", &def.name)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        };
        let vi = vi.clone();
        if vi.payload != 1 {
            let err = make_error(self.sources, "KRV-E312", member_span, variant, "declared variant with the right payload form", &[("variant", variant), ("type", &def.name)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return found_ty.clone();
        }
        let fn_path = format!("{}.{}", def.name, vi.name);
        let params: Vec<Type> = vi.fields.iter().map(|(_, t)| t.clone()).collect();
        self.check_args_against(&fn_path, args, &params, &e.span);
        e.res = Res::VariantCall(id, vidx as i32, "tuple".to_string());
        found_ty.clone()
    }

    fn is_bare_generic_fn(&self, a: &Expr) -> bool {
        let mut cur = a;
        while let ExprKind::Paren(inner) = &cur.kind {
            cur = inner;
        }
        let ExprKind::Name(name) = &cur.kind else { return false; };
        if self.lookup_local(name).is_some() {
            return false;
        }
        let info = &self.env.infos[self.module];
        let item = info
            .top
            .get(name)
            .cloned()
            .or_else(|| info.import_scope.get(name).map(|(_, i)| i.clone()));
        if let Some(TopItem::Fn(sig_idx)) = item {
            return self.env.fn_sigs[sig_idx].is_generic();
        }
        false
    }

    /// Match a declared parameter type pattern against an argument type,
    /// binding unbound type parameters of `sig` left to right.
    fn match_pattern(
        &self,
        pat: &Type,
        arg: &Type,
        sig: &FnSig,
        pidx: &HashMap<u32, usize>,
        bindings: &mut Vec<Option<Type>>,
    ) -> bool {
        if pat.is_error() || arg.is_error() {
            return true;
        }
        match pat {
            Type::Param(id) => {
                if let Some(i) = pidx.get(id) {
                    if bindings[*i].is_none() {
                        bindings[*i] = Some(arg.clone());
                        true
                    } else {
                        fits(arg, bindings[*i].as_ref().unwrap())
                    }
                } else {
                    fits(arg, pat)
                }
            }
            Type::Nullable(inner) => match arg {
                Type::Null => true,
                Type::Nullable(a_inner) => self.match_pattern(inner, a_inner, sig, pidx, bindings),
                other => self.match_pattern(inner, other, sig, pidx, bindings),
            },
            Type::List(pi) => match arg {
                Type::List(ai) => self.match_pattern(pi, ai, sig, pidx, bindings),
                _ => false,
            },
            Type::Map(pi) => match arg {
                Type::Map(ai) => self.match_pattern(pi, ai, sig, pidx, bindings),
                _ => false,
            },
            Type::Fn(pf) => match arg {
                Type::Fn(af) => {
                    if pf.params.len() != af.params.len() {
                        return false;
                    }
                    if !af.needs.iter().all(|c| pf.needs.contains(c)) {
                        return false;
                    }
                    for (p, a) in pf.params.iter().zip(af.params.iter()) {
                        if !self.match_pattern(p, a, sig, pidx, bindings) {
                            return false;
                        }
                    }
                    match (&pf.ret, &af.ret) {
                        (Some(pr), Some(ar)) => self.match_pattern(pr, ar, sig, pidx, bindings),
                        (None, None) => true,
                        _ => false,
                    }
                }
                _ => false,
            },
            Type::Struct(pid) | Type::Union(pid) => {
                let is_struct = matches!(pat, Type::Struct(_));
                if let Some(def) = self.env.type_defs.get(*pid as usize) {
                    if def.decl_idx >= 0 {
                        let aid = match (is_struct, arg) {
                            (true, Type::Struct(aid)) => *aid,
                            (false, Type::Union(aid)) => *aid,
                            _ => return false,
                        };
                        let Some(adef) = self.env.type_defs.get(aid as usize) else { return false; };
                        if adef.decl_idx != def.decl_idx || adef.type_args.len() != def.type_args.len() {
                            return false;
                        }
                        let n = def.type_args.len();
                        for i in 0..n {
                            if !self.match_pattern(&def.type_args[i], &adef.type_args[i], sig, pidx, bindings) {
                                return false;
                            }
                        }
                        return true;
                    }
                }
                fits(arg, pat)
            }
            _ => fits(arg, pat),
        }
    }

    fn check_generic_call(&mut self, e: &mut Expr, name: &str, callee_span: &Span, sig_idx: usize, args: &mut Vec<Expr>) -> Type {
        let sig = self.env.fn_sigs[sig_idx].clone();
        if args.len() != sig.params.len() {
            let needed = sig.params.len().to_string();
            let found = args.len().to_string();
            let span = args.first().map_or_else(|| e.span.clone(), |a| a.span.clone());
            let err = make_error(
                self.sources,
                "KRV-E322",
                &span,
                &found,
                &needed,
                &[("fn", name), ("needed", &needed), ("found", &found)],
            );
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        let pidx: HashMap<u32, usize> = sig
            .type_params
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id, i))
            .collect();
        let mut bindings: Vec<Option<Type>> = vec![None; sig.type_params.len()];
        for i in 0..args.len() {
            let pattern = sig.params[i].1.clone();
            let map: Vec<(u32, Type)> = sig
                .type_params
                .iter()
                .enumerate()
                .filter_map(|(j, p)| bindings[j].clone().map(|t| (p.id, t)))
                .collect();
            let partial = self.subst_type(&pattern, &map, Some(&e.span));
            let unbound_ids: Vec<u32> = sig
                .type_params
                .iter()
                .enumerate()
                .filter(|(j, _)| bindings[*j].is_none())
                .map(|(_, p)| p.id)
                .collect();
            let has_unbound = !unbound_ids.is_empty()
                && contains_any_param(&partial, &unbound_ids, &self.env.type_defs);
            if !has_unbound {
                let expected = partial.clone();
                let a = &mut args[i];
                let t = self.check_expr(a, Some(&expected));
                self.check_expected_arg(a, &t, &expected, name, i + 1);
            } else if self.is_bare_generic_fn(&args[i]) {
                let pname = sig
                    .type_params
                    .iter()
                    .enumerate()
                    .find(|(j, p)| {
                        bindings[*j].is_none()
                            && contains_any_param(&partial, &[p.id], &self.env.type_defs)
                    })
                    .map(|(_, p)| p.name.clone())
                    .or_else(|| {
                        sig.type_params
                            .iter()
                            .enumerate()
                            .find(|(j, _)| bindings[*j].is_none())
                            .map(|(_, p)| p.name.clone())
                    })
                    .unwrap_or_default();
                let err = make_error(
                    self.sources,
                    "KRV-E359",
                    &args[i].span,
                    &pname,
                    "a typed argument or expected function type",
                    &[("name", &pname)],
                );
                self.errors.push(err);
                args[i].ty = Type::Error;
                args[i].res = Res::Error;
            } else {
                let a = &mut args[i];
                let t = self.check_expr(a, None);
                if !t.is_error() {
                    let ok = self.match_pattern(&partial, &t, &sig, &pidx, &mut bindings);
                    if !ok {
                        let fd = self.type_name(&t);
                        let nd = self.type_name(&partial);
                        let n = (i + 1).to_string();
                        let err = make_error(
                            self.sources,
                            "KRV-E323",
                            &a.span,
                            &fd,
                            &nd,
                            &[("n", &n), ("fn", name), ("needed", &nd), ("found", &fd)],
                        );
                        self.errors.push(err);
                    }
                }
            }
        }
        let unbound: Vec<usize> = sig
            .type_params
            .iter()
            .enumerate()
            .filter(|(j, _)| bindings[*j].is_none())
            .map(|(j, _)| j)
            .collect();
        if !unbound.is_empty() {
            for j in unbound {
                let pname = sig.type_params[j].name.clone();
                let err = make_error(
                    self.sources,
                    "KRV-E359",
                    &e.span,
                    &pname,
                    "a typed argument or expected function type",
                    &[("name", &pname)],
                );
                self.errors.push(err);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        let type_args: Vec<Type> = bindings.into_iter().map(|b| b.unwrap_or(Type::Error)).collect();
        self.check_generic_bounds(sig_idx, &type_args, callee_span);
        self.instantiate_fn_use(sig_idx, &type_args, callee_span);
        let declared = declared_caps(&sig.needs);
        self.record_named_call(sig.module, &sig.name.clone(), &declared);
        e.res = Res::GenericCall { sig_idx, type_args: type_args.clone() };
        let map: Vec<(u32, Type)> = sig
            .type_params
            .iter()
            .map(|p| p.id)
            .zip(type_args.into_iter())
            .collect();
        match &sig.ret {
            Some(r) => self.subst_type(r, &map, Some(&e.span)),
            None => Type::Null,
        }
    }

    pub(super) fn check_generic_fn_value(&mut self, e: &mut Expr, sig_idx: usize, expected: Option<&Type>) -> Type {
        let sig = self.env.fn_sigs[sig_idx].clone();
        let pidx: HashMap<u32, usize> = sig
            .type_params
            .iter()
            .enumerate()
            .map(|(i, p)| (p.id, i))
            .collect();
        let mut bindings: Vec<Option<Type>> = vec![None; sig.type_params.len()];
        let exp_fn = match expected {
            Some(Type::Fn(f)) => Some(f.clone()),
            Some(Type::Nullable(inner)) => match inner.as_ref() {
                Type::Fn(f) => Some(f.clone()),
                _ => None,
            },
            _ => None,
        };
        if let Some(expf) = exp_fn {
            for ((_, pt), et) in sig.params.iter().zip(expf.params.iter()) {
                self.match_pattern(pt, et, &sig, &pidx, &mut bindings);
            }
            if let (Some(sr), Some(er)) = (&sig.ret, &expf.ret) {
                self.match_pattern(sr, er, &sig, &pidx, &mut bindings);
            }
        }
        let unbound: Vec<usize> = sig
            .type_params
            .iter()
            .enumerate()
            .filter(|(j, _)| bindings[*j].is_none())
            .map(|(j, _)| j)
            .collect();
        if !unbound.is_empty() {
            for j in unbound {
                let pname = sig.type_params[j].name.clone();
                let err = make_error(
                    self.sources,
                    "KRV-E359",
                    &e.span,
                    &pname,
                    "a typed argument or expected function type",
                    &[("name", &pname)],
                );
                self.errors.push(err);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        let type_args: Vec<Type> = bindings.into_iter().map(|b| b.unwrap_or(Type::Error)).collect();
        self.check_generic_bounds(sig_idx, &type_args, &e.span);
        self.instantiate_fn_use(sig_idx, &type_args, &e.span);
        e.res = Res::GenericFnRef { sig_idx, type_args: type_args.clone() };
        let map: Vec<(u32, Type)> = sig
            .type_params
            .iter()
            .map(|p| p.id)
            .zip(type_args.into_iter())
            .collect();
        let params: Vec<Type> = sig.params.iter().map(|(_, t)| self.subst_type(t, &map, Some(&e.span))).collect();
        let ret = sig.ret.as_ref().map(|r| Box::new(self.subst_type(r, &map, Some(&e.span))));
        Type::Fn(FnType { params, ret, needs: declared_caps(&sig.needs) })
    }

    fn check_fake_call(&mut self, e: &mut Expr, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
        if !self.in_test {
            let src = self.src(&e.span);
            let err = make_error(self.sources, "KRV-E402", &e.span, &src, "move into `test` or use the real namespace", &[("fn", name)]);
            self.errors.push(err);
        }
        let table: Option<(&str, Vec<Type>, Type)> = match name {
            "clock" | "seed" => Some((name, vec![Type::Int], Type::Null)),
            "file" => Some((name, vec![Type::String, Type::String], Type::Null)),
            "missing_file" => Some((name, vec![Type::String], Type::Null)),
            "http" => Some((name, vec![Type::String, Type::String, Type::Int, Type::String], Type::Null)),
            "output" => Some((name, vec![], Type::List(Box::new(Type::String)))),
            "requests" => Some((name, vec![], Type::List(Box::new(Type::HttpRequest)))),
            "sleeps" => Some((name, vec![], Type::List(Box::new(Type::Int)))),
            "random" => Some((name, vec![Type::List(Box::new(Type::Int))], Type::Null)),
            "random_calls" => Some((name, vec![], Type::List(Box::new(Type::Int)))),
            _ => None,
        };
        let Some((_, params, ret)) = table else {
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", "fake"), ("name", name)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        };
        let fn_path = format!("fake.{}", name);
        self.check_args_against(&fn_path, args, &params, &e.span);
        e.res = Res::Fake(name.to_string());
        ret
    }

    fn check_stdlib_call(&mut self, e: &mut Expr, ns: &str, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
        // `console.log` is a TypeScript spelling of `console.print`: report a
        // fix, then treat the call as `console.print` for needs and arguments.
        let log_fix = ns == "console" && name == "log";
        if log_fix {
            self.member_fix(member_span, member_span, "console", ".log", ".print");
        }
        let name = if log_fix { "print" } else { name };
        let spec: Option<(Vec<Type>, Type, Option<&str>)> = match (ns, name) {
            ("console", "print") => Some((vec![Type::String], Type::Null, Some("console"))),
            ("fs", "read_text") => Some((vec![Type::String], Type::Nullable(Box::new(Type::String)), Some("fs"))),
            ("fs", "write_text") => Some((vec![Type::String, Type::String], Type::Null, Some("fs"))),
            ("fs", "exists") => Some((vec![Type::String], Type::Bool, Some("fs"))),
            ("fs", "list") => Some((vec![Type::String], Type::List(Box::new(Type::String)), Some("fs"))),
            ("http", "request") => Some((vec![Type::HttpRequest], Type::HttpResponse, Some("http"))),
            ("time", "now_ms") => Some((vec![], Type::Int, Some("time"))),
            ("time", "sleep") => Some((vec![Type::Int], Type::Null, Some("time"))),
            ("random", "int") => Some((vec![Type::Int], Type::Int, Some("random"))),
            ("net", "connect") => Some((vec![Type::String, Type::Int], Type::Tcp, Some("net"))),
            ("json", "parse") => Some((vec![Type::String], Type::Nullable(Box::new(Type::Json)), None)),
            ("json", "stringify") => Some((vec![Type::Json, Type::Int], Type::String, None)),
            ("str", "from_int") => Some((vec![Type::Int], Type::String, None)),
            ("str", "parse_int") => Some((vec![Type::String], Type::Nullable(Box::new(Type::Int)), None)),
            ("str", "from_float") if crate::v1::enabled() => Some((vec![Type::Float], Type::String, None)),
            ("str", "parse_float") if crate::v1::enabled() => Some((vec![Type::String], Type::Nullable(Box::new(Type::Float)), None)),
            ("str", "from_code_point") if crate::v1::enabled() => Some((vec![Type::Int], Type::String, None)),
            ("math", "abs") if crate::v1::enabled() => Some((vec![Type::Float], Type::Float, None)),
            ("math", "floor") if crate::v1::enabled() => Some((vec![Type::Float], Type::Float, None)),
            ("math", "ceil") if crate::v1::enabled() => Some((vec![Type::Float], Type::Float, None)),
            ("math", "round") if crate::v1::enabled() => Some((vec![Type::Float], Type::Float, None)),
            ("math", "sqrt") if crate::v1::enabled() => Some((vec![Type::Float], Type::Float, None)),
            ("math", "pow") if crate::v1::enabled() => Some((vec![Type::Float, Type::Float], Type::Float, None)),
            ("math", "min") if crate::v1::enabled() => Some((vec![Type::Float, Type::Float], Type::Float, None)),
            ("math", "max") if crate::v1::enabled() => Some((vec![Type::Float, Type::Float], Type::Float, None)),
            ("math", "to_float") if crate::v1::enabled() => Some((vec![Type::Int], Type::Float, None)),
            ("math", "to_int") if crate::v1::enabled() => Some((vec![Type::Float], Type::Int, None)),
            _ => None,
        };
        let Some((params, ret, cap)) = spec else {
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", ns), ("name", name)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        };
        let path = format!("{}.{}", ns, name);
        self.check_args_against(&path, args, &params, &e.span);
        if let Some(cap) = cap {
            self.record_direct_cap(cap, &path.clone(), &e.span.clone());
        }
        e.res = if log_fix { Res::Error } else { Res::Stdlib(path) };
        ret
    }

    fn check_list_map(&mut self, e: &mut Expr, elem: &Type, args: &mut Vec<Expr>) -> Type {
        if args.len() != 1 {
            let needed = "1";
            let found = args.len().to_string();
            let span = args.first().map_or_else(|| e.span.clone(), |a| a.span.clone());
            let err = make_error(self.sources, "KRV-E322", &span, &found, needed, &[("fn", "List.map"), ("needed", needed), ("found", &found)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        let t = self.check_expr(&mut args[0], None);
        if t.is_error() {
            e.res = Res::Error;
            return Type::List(Box::new(Type::Error));
        }
        if let Type::Fn(f) = &t {
            if f.params.len() == 1 && f.params[0] == *elem && f.ret.is_some() && f.needs.is_empty() {
                let ret = (**f.ret.as_ref().unwrap()).clone();
                e.res = Res::Method("List.map".to_string());
                return Type::List(Box::new(ret));
            }
        }
        let needed = format!("fn({}) -> U", self.type_name(elem));
        let found = self.type_name(&t);
        let err = make_error(self.sources, "KRV-E323", &args[0].span, &found, &needed, &[("n", "1"), ("fn", "List.map"), ("needed", &needed), ("found", &found)]);
        self.errors.push(err);
        e.res = Res::Error;
        Type::List(Box::new(Type::Error))
    }

    fn check_list_fold(&mut self, e: &mut Expr, elem: &Type, args: &mut Vec<Expr>) -> Type {
        if args.len() != 2 {
            let needed = "2";
            let found = args.len().to_string();
            let span = args.first().map_or_else(|| e.span.clone(), |a| a.span.clone());
            let err = make_error(self.sources, "KRV-E322", &span, &found, needed, &[("fn", "List.fold"), ("needed", needed), ("found", &found)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        let init_ty = self.check_expr(&mut args[0], None);
        if init_ty.is_error() {
            self.check_expr(&mut args[1], None);
            e.res = Res::Error;
            return Type::Error;
        }
        let cb = Type::Fn(FnType {
            params: vec![init_ty.clone(), elem.clone()],
            ret: Some(Box::new(init_ty.clone())),
            needs: Vec::new(),
        });
        let ft = self.check_expr(&mut args[1], Some(&cb));
        self.check_expected_arg(&args[1], &ft, &cb, "List.fold", 2);
        if fits(&ft, &cb) {
            e.res = Res::Method("List.fold".to_string());
            return init_ty;
        }
        e.res = Res::Error;
        init_ty
    }

    pub(super) fn check_method_call(&mut self, e: &mut Expr, bt: &Type, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
        if crate::v1::enabled() {
            if let Type::List(elem) = bt {
                let elem_ty = (**elem).clone();
                match name {
                    "sort_by" => {
                        let cb = Type::Fn(FnType {
                            params: vec![elem_ty.clone(), elem_ty.clone()],
                            ret: Some(Box::new(Type::Int)),
                            needs: Vec::new(),
                        });
                        self.check_args_against("List.sort_by", args, &[cb], &e.span);
                        e.res = Res::Method("List.sort_by".to_string());
                        return Type::Null;
                    }
                    "map" => return self.check_list_map(e, &elem_ty, args),
                    "filter" => {
                        let cb = Type::Fn(FnType {
                            params: vec![elem_ty.clone()],
                            ret: Some(Box::new(Type::Bool)),
                            needs: Vec::new(),
                        });
                        self.check_args_against("List.filter", args, &[cb], &e.span);
                        e.res = Res::Method("List.filter".to_string());
                        return Type::List(Box::new(elem_ty));
                    }
                    "fold" => return self.check_list_fold(e, &elem_ty, args),
                    _ => {}
                }
            }
        }
        let mut len_like = false;
        // A TypeScript member name resolves to the Kriv member it is renamed to,
        // so the call keeps that member's argument and capability checks.
        let mapped = ts_member_target(bt, name);
        let lookup = mapped.map_or(name, |m| &m[1..]);
        let spec: Option<(String, Vec<Type>, Type, Option<&str>)> = match bt {
            Type::String => {
                len_like = true;
                match lookup {
                    "contains" | "starts_with" | "ends_with" => Some((lookup.to_string(), vec![Type::String], Type::Bool, None)),
                    "index_of" => Some((lookup.to_string(), vec![Type::String], Type::Int, None)),
                    "slice" => Some((lookup.to_string(), vec![Type::Int, Type::Int], Type::String, None)),
                    "split" => Some((lookup.to_string(), vec![Type::String], Type::List(Box::new(Type::String)), None)),
                    "trim" | "to_lower" | "to_upper" => Some((lookup.to_string(), vec![], Type::String, None)),
                    "is_digit" | "is_alpha" | "is_alphanumeric" | "is_space" | "is_upper" | "is_lower"
                        if crate::v1::enabled() => {
                            Some((lookup.to_string(), vec![], Type::Bool, None))
                        }
                    "code_point" if crate::v1::enabled() => {
                        Some((lookup.to_string(), vec![Type::Int], Type::Int, None))
                    }
                    _ => None,
                }
            }
            Type::List(elem) => {
                len_like = true;
                let elem_ty = (**elem).clone();
                match lookup {
                    "push" => Some((lookup.to_string(), vec![elem_ty], Type::Null, None)),
                    "pop" => Some((lookup.to_string(), vec![], elem_ty, None)),
                    "insert" => Some((lookup.to_string(), vec![Type::Int, elem_ty], Type::Null, None)),
                    "remove" => Some((lookup.to_string(), vec![Type::Int], elem_ty, None)),
                    "sort" => {
                        let sortable = matches!(elem_ty, Type::Int | Type::String)
                            || (crate::v1::enabled() && matches!(elem_ty, Type::Float));
                        if sortable {
                            Some((lookup.to_string(), vec![], Type::Null, None))
                        } else {
                            let td = self.type_name(bt);
                            let sort_needed = if crate::v1::enabled() {
                                "`[Int]`, `[Float]`, or `[String]`"
                            } else {
                                "`[Int]` or `[String]`"
                            };
                            let err = make_error(self.sources, "KRV-E332", member_span, &format!(".{}", name), sort_needed, &[("member", "sort"), ("found", &td)]);
                            self.errors.push(err);
                            for a in args.iter_mut() {
                                self.check_expr(a, None);
                            }
                            e.res = Res::Error;
                            return Type::Error;
                        }
                    }
                    "join" => {
                        if matches!(elem_ty, Type::String) {
                            Some((lookup.to_string(), vec![Type::String], Type::String, None))
                        } else {
                            let td = self.type_name(bt);
                            let err = make_error(self.sources, "KRV-E332", member_span, &format!(".{}", name), "`[String]`", &[("member", "join"), ("found", &td)]);
                            self.errors.push(err);
                            for a in args.iter_mut() {
                                self.check_expr(a, None);
                            }
                            e.res = Res::Error;
                            return Type::Error;
                        }
                    }
                    _ => None,
                }
            }
            Type::Map(val) => {
                len_like = true;
                let v = (**val).clone();
                let get_ret = if is_nullable(&v) { v.clone() } else { Type::Nullable(Box::new(v.clone())) };
                match lookup {
                    "get" => Some((lookup.to_string(), vec![Type::String], get_ret, None)),
                    "set" => Some((lookup.to_string(), vec![Type::String, v], Type::Null, None)),
                    "has" => Some((lookup.to_string(), vec![Type::String], Type::Bool, None)),
                    "remove" => Some((lookup.to_string(), vec![Type::String], Type::Bool, None)),
                    "keys" => Some((lookup.to_string(), vec![], Type::List(Box::new(Type::String)), None)),
                    _ => None,
                }
            }
            Type::Tcp => {
                match lookup {
                    "send" => Some((lookup.to_string(), vec![Type::String], Type::Null, Some("net"))),
                    "recv_line" => Some((lookup.to_string(), vec![], Type::Nullable(Box::new(Type::String)), Some("net"))),
                    "close" => Some((lookup.to_string(), vec![], Type::Null, Some("net"))),
                    _ => None,
                }
            }
            _ => None,
        };
        if name == "length" {
            if len_like {
                if args.is_empty() {
                    let err = make_error(self.sources, "KRV-E308", member_span, ".length", ".len", &[]);
                    let edit = make_edit(self.sources, member_span.file, member_span.start, e.span.end, ".len");
                    self.errors.push(with_fix(err, vec![edit]));
                    e.res = Res::Error;
                    return Type::Int;
                }
            }
            let td = self.type_name(bt);
            let err = make_error(self.sources, "KRV-E307", member_span, ".length", "existing field or method", &[("type", &td), ("name", "length")]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        }
        if name == "len" && len_like && args.is_empty() {
            let span = Span::new(member_span.file, member_span.start, e.span.end);
            let found = self.src(&span);
            let err = make_error(self.sources, "KRV-E338", &span, &found, ".len", &[]);
            let edit = make_edit(self.sources, member_span.file, member_span.start, e.span.end, ".len");
            self.errors.push(with_fix(err, vec![edit]));
            e.res = Res::Error;
            return Type::Int;
        }
        if name == "size" && matches!(bt, Type::Map(_)) && args.is_empty() {
            let td = self.type_name(bt);
            let whole = Span::new(member_span.file, member_span.start, e.span.end);
            self.member_fix(member_span, &whole, &td, ".size", ".len");
            e.res = Res::Error;
            return Type::Int;
        }
        let td = self.type_name(bt);
        let Some((mname, params, ret, cap)) = spec else {
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
            self.errors.push(err);
            for a in args.iter_mut() {
                self.check_expr(a, None);
            }
            e.res = Res::Error;
            return Type::Error;
        };
        let ns = match bt {
            Type::String => "String",
            Type::List(_) => "List",
            Type::Map(_) => "Map",
            Type::Tcp => "Tcp",
            _ => "?",
        };
        let path = format!("{}.{}", ns, mname);
        if let Some(needed_member) = mapped {
            let found_member = format!(".{}", name);
            self.member_fix(member_span, member_span, &td, &found_member, needed_member);
        }
        self.check_args_against(&path, args, &params, &e.span);
        if let Some(cap) = cap {
            self.record_direct_cap(cap, &path.clone(), &e.span.clone());
        }
        e.res = if mapped.is_some() { Res::Error } else { Res::Method(path) };
        ret
    }
}
