use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::context::Checker;
use super::is_namespace;
use super::model::*;
use super::types::{emit_e103, fits, is_nullable, type_id_of};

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
        if let ExprKind::Name(bname) = &base.kind {
            let bname_c = bname.clone();
            if self.lookup_local(&bname_c).is_none() {
                if let Some(t) = self.type_lookup(&bname_c) {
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
            if let Some(id) = type_id_of(&bt) {
                let def = self.type_defs[id as usize].clone();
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
        let info = &self.infos[self.module];
        if let Some(item) = info.top.get(name).cloned() {
            match item {
                TopItem::Fn(sig_idx) => return self.check_project_call(e, name, sig_idx, args),
                TopItem::Type(_) => {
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
        if let Some((_, item)) = info.import_scope.get(name).cloned() {
            match item {
                TopItem::Fn(sig_idx) => return self.check_project_call(e, name, sig_idx, args),
                TopItem::Type(_) => {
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
            emit_e103(self.sources, &self.infos[self.module], imp, name, self.errors);
        } else {
            self.err_e101(callee_span, name);
        }
        e.res = Res::Error;
        Type::Error
    }

    fn check_project_call(&mut self, e: &mut Expr, name: &str, sig_idx: usize, args: &mut Vec<Expr>) -> Type {
        let sig = self.fn_sigs[sig_idx].clone();
        let params: Vec<Type> = sig.params.iter().map(|(_, t)| t.clone()).collect();
        self.check_args_against(name, args, &params, &e.span);
        let declared = declared_caps(&sig.needs);
        self.record_named_call(sig.module, &sig.name.clone(), &declared);
        e.res = Res::FnRef(sig.module, sig.name.clone());
        sig.ret.clone().unwrap_or(Type::Null)
    }

    fn check_variant_ctor(&mut self, e: &mut Expr, ty_name: &str, found_ty: &mut Type, variant: &str, member_span: &Span, args: &mut Vec<Expr>, ty_span: &Span) -> Type {
        let tname = ty_name.to_string();
        let Some(id) = type_id_of(found_ty).filter(|id| self.type_defs[*id as usize].kind == TypeKind::Union) else {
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
        let def = self.type_defs[id as usize].clone();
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
                        if matches!(elem_ty, Type::Int | Type::String) {
                            Some((lookup.to_string(), vec![], Type::Null, None))
                        } else {
                            let td = self.type_name(bt);
                            let err = make_error(self.sources, "KRV-E332", member_span, &format!(".{}", name), "`[Int]` or `[String]`", &[("member", "sort"), ("found", &td)]);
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
