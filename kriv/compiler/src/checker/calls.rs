use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::context::Checker;
use super::is_namespace;
use super::model::*;
use super::types::{emit_e103, is_nullable, type_id_of};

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
    fn check_args_against(&mut self, fn_path: &str, args: &mut Vec<Expr>, params: &[Type], call_span: &Span) -> bool {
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

    pub(super) fn check_call_expr(&mut self, e: &mut Expr, callee: &mut Expr, args: &mut Vec<Expr>) -> Type {
        match &mut callee.kind {
            ExprKind::Name(name) => {
                let name_c = name.clone();
                self.check_call_name(e, &name_c, &callee.span, args)
            }
            ExprKind::Field { base, name, member_span } => {
                let name_c = name.clone();
                let member_span = member_span.clone();
                if let ExprKind::Name(bname) = &base.kind {
                    let bname_c = bname.clone();
                    if self.lookup_local(&bname_c).is_none() {
                        if let Some(t) = self.type_lookup(&bname_c) {
                            return self.check_variant_ctor(e, &bname_c, &mut t.clone(), &name_c, &member_span, args, &base.span);
                        }
                        if is_namespace(&bname_c) {
                            base.ty = Type::Error;
                            base.res = Res::Namespace(bname_c.clone());
                            if bname_c == "fake" {
                                return self.check_fake_call(e, &name_c, &member_span, args);
                            }
                            return self.check_stdlib_call(e, &bname_c, &name_c, &member_span, args);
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
                self.check_method_call(e, &bt, &name_c, &member_span, args)
            }
            _ => {
                self.check_expr(callee, None);
                for a in args.iter_mut() {
                    self.check_expr(a, None);
                }
                let src = self.src(&callee.span);
                let err = make_error(self.sources, "KRV-E330", &callee.span, &src, "function name or constructor", &[("found", &src)]);
                self.errors.push(err);
                e.res = Res::Error;
                Type::Error
            }
        }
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
        self.fn_calls.push((sig.module, sig.name.clone()));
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
            self.direct_caps.push(DirectCap { cap: cap.to_string(), callee: path.clone(), span: e.span.clone() });
        }
        e.res = if log_fix { Res::Error } else { Res::Stdlib(path) };
        ret
    }

    pub(super) fn check_method_call(&mut self, e: &mut Expr, bt: &Type, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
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
            self.direct_caps.push(DirectCap { cap: cap.to_string(), callee: path.clone(), span: e.span.clone() });
        }
        e.res = if mapped.is_some() { Res::Error } else { Res::Method(path) };
        ret
    }
}
