use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::context::{block_always_exits, stmt_always_exits, Checker, Local, RetCtx};
use super::model::*;
use super::types::{emit_e103, fits, is_nullable, type_id_of};
impl<'a> Checker<'a> {
    pub(super) fn check_block(&mut self, block: &mut Block, extra_depth: u32) {
        self.push_scope();
        self.test_depth += extra_depth;
        for stmt in block.stmts.iter_mut() {
            self.check_stmt(stmt);
        }
        self.test_depth -= extra_depth;
        self.pop_scope();
    }

    fn check_stmt(&mut self, stmt: &mut Stmt) {
        let span = stmt.span.clone();
        match &mut stmt.kind {
            StmtKind::Let { name, name_span, binding, ty, init } => {
                let annotated = ty.as_ref().map(|t| self.resolve_type(t));
                let init_ty = if let Some(at) = &annotated {
                    let t = self.check_expr(init, Some(at));
                    if !fits(&t, at) && !t.is_error() {
                        if is_nullable(&t) && !is_nullable(at) {
                            let found_src = self.src(&init.span);
                            let needed = self.type_name(at);
                            let e = make_error(
                                self.sources,
                                "KRV-E324",
                                &init.span,
                                &found_src,
                                &needed,
                                &[("found", &found_src), ("needed", &needed)],
                            );
                            self.errors.push(e);
                        } else {
                            let fd = self.type_name(&t);
                            let nd = self.type_name(at);
                            let e = make_error(
                                self.sources,
                                "KRV-E301",
                                &init.span,
                                &fd,
                                &nd,
                                &[("name", name), ("needed", &nd), ("found", &fd)],
                            );
                            self.errors.push(e);
                        }
                    }
                    at.clone()
                } else {
                    self.check_expr(init, None)
                };
                let final_ty = if annotated.is_some() { annotated.unwrap() } else { init_ty.clone() };
                let _ = name_span;
                let b = self.fresh_binding();
                *binding = b;
                self.note_local(b);
                if let Some(scope) = self.scopes.last_mut() {
                    scope.push(Local { name: name.clone(), binding: b, ty: final_ty });
                }
            }
            StmtKind::Assign { target, value } => {
                let target_ty = self.check_lvalue(target, false);
                let root_binding = if let ExprKind::Name(_) = &target.kind {
                    if let Res::Local(b) = target.res {
                        Some(b)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(tt) = target_ty {
                    let vt = self.check_expr(value, Some(&tt));
                    if !fits(&vt, &tt) && !tt.is_error() && !vt.is_error() {
                        if is_nullable(&vt) && !is_nullable(&tt) {
                            let found_src = self.src(&value.span);
                            let needed = self.type_name(&tt);
                            let e = make_error(
                                self.sources,
                                "KRV-E324",
                                &value.span,
                                &found_src,
                                &needed,
                                &[("found", &found_src), ("needed", &needed)],
                            );
                            self.errors.push(e);
                        } else {
                            let tsrc = self.src(&target.span);
                            let fd = self.type_name(&vt);
                            let nd = self.type_name(&tt);
                            let e = make_error(
                                self.sources,
                                "KRV-E325",
                                &value.span,
                                &fd,
                                &nd,
                                &[("name", &tsrc), ("needed", &nd), ("found", &fd)],
                            );
                            self.errors.push(e);
                        }
                    }
                } else {
                    self.check_expr(value, None);
                }
                if let Some(b) = root_binding {
                    self.narrow.remove(&b);
                }
            }
            StmtKind::Expr(e) => {
                self.check_expr(e, None);
            }
            StmtKind::If { cond, then_block, else_branch } => {
                let info = self.check_cond_expr(cond);
                let saved = self.narrow.clone();
                self.apply_narrow(&info.then_narrow);
                self.check_block(then_block, 1);
                let then_exits = block_always_exits(then_block);
                self.narrow = saved.clone();
                let mut else_exits = false;
                self.apply_narrow(&info.else_narrow);
                if let Some(eb) = else_branch {
                    match eb {
                        ElseBranch::Block(b) => {
                            self.check_block(b, 1);
                            else_exits = block_always_exits(b);
                        }
                        ElseBranch::If(s) => {
                            self.check_stmt(s);
                            else_exits = stmt_always_exits(s);
                        }
                    }
                }
                self.narrow = saved;
                if then_exits {
                    self.apply_narrow(&info.else_narrow);
                }
                if else_branch.is_some() && else_exits {
                    self.apply_narrow(&info.then_narrow);
                }
            }
            StmtKind::For { var, iter, body } => {
                let elem_ty = match iter {
                    ForIter::Range { start, end, .. } => {
                        let st = self.check_expr(start, Some(&Type::Int));
                        if !matches!(st, Type::Int | Type::Error) {
                            self.report_expected_int(start, &st);
                        }
                        let et = self.check_expr(end, Some(&Type::Int));
                        if !matches!(et, Type::Int | Type::Error) {
                            self.report_expected_int(end, &et);
                        }
                        Type::Int
                    }
                    ForIter::List(e) => {
                        let t = self.check_expr(e, None);
                        match t {
                            Type::List(elem) => *elem,
                            Type::Error => Type::Error,
                            Type::Nullable(_) => {
                                let found_src = self.src(&e.span);
                                let needed = self.type_name(&t);
                                let _ = needed;
                                let inner = self.type_name(unwrap_nullable(&t).unwrap());
                                let err = make_error(
                                    self.sources,
                                    "KRV-E324",
                                    &e.span,
                                    &found_src,
                                    &inner,
                                    &[("found", &found_src), ("needed", &inner)],
                                );
                                self.errors.push(err);
                                Type::Error
                            }
                            other => {
                                let fd = self.type_name(&other);
                                let err = make_error(
                                    self.sources,
                                    "KRV-E327",
                                    &e.span,
                                    &fd,
                                    "[T] or a..b",
                                    &[("found", &fd)],
                                );
                                self.errors.push(err);
                                Type::Error
                            }
                        }
                    }
                };
                self.push_scope();
                if let Some((name, _, binding)) = var {
                    let b = self.fresh_binding();
                    *binding = b;
                    self.note_local(b);
                    self.scopes.last_mut().unwrap().push(Local { name: name.clone(), binding: b, ty: elem_ty });
                }
                self.in_loop += 1;
                self.test_depth += 1;
                for s in body.stmts.iter_mut() {
                    self.check_stmt(s);
                }
                self.test_depth -= 1;
                self.in_loop -= 1;
                self.pop_scope();
            }
            StmtKind::While { cond, body } => {
                let _ = self.check_cond_expr(cond);
                self.push_scope();
                self.in_loop += 1;
                self.test_depth += 1;
                for s in body.stmts.iter_mut() {
                    self.check_stmt(s);
                }
                self.test_depth -= 1;
                self.in_loop -= 1;
                self.pop_scope();
            }
            StmtKind::Break | StmtKind::Continue => {
                if self.in_loop == 0 {
                    let kw = if matches!(stmt.kind, StmtKind::Break) { "break" } else { "continue" };
                    let needed = if crate::v1::enabled() {
                        "inside `for` or `while`"
                    } else {
                        "inside `for`"
                    };
                    let e = make_error(
                        self.sources,
                        "KRV-E333",
                        &span,
                        kw,
                        needed,
                        &[("keyword", kw)],
                    );
                    self.errors.push(e);
                }
            }
            StmtKind::Return(val) => match self.ret.clone() {
                RetCtx::Test => {
                    if let Some(v) = val {
                        self.check_expr(v, None);
                        let found = self.src(&span);
                        let e = make_error(
                            self.sources,
                            "KRV-E304",
                            &span,
                            &found,
                            "return",
                            &[],
                        );
                        self.errors.push(e);
                    }
                }
                RetCtx::Fn(ret) => match (val, ret) {
                    (None, None) => {}
                    (None, Some(r)) => {
                        let found = self.src(&span);
                        let needed = format!("return {}", self.type_name(&r));
                        let e = make_error(
                            self.sources,
                            "KRV-E304",
                            &span,
                            &found,
                            &needed,
                            &[],
                        );
                        self.errors.push(e);
                    }
                    (Some(v), None) => {
                        self.check_expr(v, None);
                        let found = self.src(&span);
                        let e = make_error(
                            self.sources,
                            "KRV-E304",
                            &span,
                            &found,
                            "return",
                            &[],
                        );
                        self.errors.push(e);
                    }
                    (Some(v), Some(r)) => {
                        let vt = self.check_expr(v, Some(&r));
                        if !fits(&vt, &r) && !vt.is_error() && !r.is_error() {
                            if is_nullable(&vt) && !is_nullable(&r) {
                                let found_src = self.src(&v.span);
                                let needed = self.type_name(&r);
                                let e = make_error(
                                    self.sources,
                                    "KRV-E324",
                                    &v.span,
                                    &found_src,
                                    &needed,
                                    &[("found", &found_src), ("needed", &needed)],
                                );
                                self.errors.push(e);
                            } else {
                                let fd = self.type_name(&vt);
                                let nd = self.type_name(&r);
                                let e = make_error(
                                    self.sources,
                                    "KRV-E302",
                                    &v.span,
                                    &fd,
                                    &nd,
                                    &[("needed", &nd), ("found", &fd)],
                                );
                                self.errors.push(e);
                            }
                        }
                    }
                },
            },
            StmtKind::Fail(e) => {
                let t = self.check_expr(e, Some(&Type::String));
                self.check_expected_arg(e, &t, &Type::String, "fail", 1);
            }
            StmtKind::Match { scrutinee, arms } => {
                self.check_match(&span, scrutinee, arms, false, None);
            }
            StmtKind::Expect { expr } => {
                if !self.in_test || self.test_depth != 0 {
                    let found = "expect";
                    let e = make_error(self.sources, "KRV-E007", &span, found, "test block", &[("needed", "test block"), ("found", found)]);
                    self.errors.push(e);
                }
                let t = self.check_expr(expr, Some(&Type::Bool));
                if !matches!(t, Type::Bool | Type::Error) {
                    let fd = self.type_name(&t);
                    let e = make_error(
                        self.sources,
                        "KRV-E403",
                        &expr.span,
                        &fd,
                        "Bool expression",
                        &[("found", &fd)],
                    );
                    self.errors.push(e);
                }
            }
            StmtKind::ExpectFail { expr, msg } => {
                if !self.in_test || self.test_depth != 0 {
                    let found = "expect_fail";
                    let e = make_error(self.sources, "KRV-E007", &span, found, "test block", &[("needed", "test block"), ("found", found)]);
                    self.errors.push(e);
                }
                self.check_expr(expr, None);
                let mt = self.check_expr(msg, Some(&Type::String));
                self.check_expected_arg(msg, &mt, &Type::String, "expect_fail", 2);
            }
        }
    }

    fn report_expected_int(&mut self, e: &Expr, t: &Type) {
        if let Type::Nullable(_) = t {
            let found_src = self.src(&e.span);
            let needed = "Int".to_string();
            let err = make_error(
                self.sources,
                "KRV-E324",
                &e.span,
                &found_src,
                &needed,
                &[("found", &found_src), ("needed", &needed)],
            );
            self.errors.push(err);
        } else {
            let fd = self.type_name(t);
            let err = make_error(
                self.sources,
                "KRV-E317",
                &e.span,
                &fd,
                "Int",
                &[("op", ".."), ("found", &fd)],
            );
            self.errors.push(err);
        }
    }

    pub(super) fn check_expected_arg(&mut self, arg: &Expr, found_ty: &Type, needed: &Type, fn_name: &str, n: usize) {
        if fits(found_ty, needed) || found_ty.is_error() || needed.is_error() {
            return;
        }
        if is_nullable(found_ty) && !is_nullable(needed) {
            let found_src = self.src(&arg.span);
            let needed_disp = self.type_name(needed);
            let err = make_error(
                self.sources,
                "KRV-E324",
                &arg.span,
                &found_src,
                &needed_disp,
                &[("found", &found_src), ("needed", &needed_disp)],
            );
            self.errors.push(err);
        } else if matches!((needed, found_ty), (Type::String, Type::Int)) {
            let arg_src = self.src(&arg.span);
            let needed_text = format!("str.from_int({})", arg_src);
            let n_s = n.to_string();
            let err = make_error(
                self.sources,
                "KRV-E339",
                &arg.span,
                &arg_src,
                &needed_text,
                &[("n", &n_s), ("fn", fn_name)],
            );
            let edit = make_edit(self.sources, arg.span.file, arg.span.start, arg.span.end, &needed_text);
            self.errors.push(with_fix(err, vec![edit]));
        } else {
            let fd = self.type_name(found_ty);
            let nd = self.type_name(needed);
            let err = make_error(
                self.sources,
                "KRV-E323",
                &arg.span,
                &fd,
                &nd,
                &[("n", &n.to_string()), ("fn", fn_name), ("needed", &nd), ("found", &fd)],
            );
            self.errors.push(err);
        }
    }

    pub(super) fn apply_narrow(&mut self, items: &[(u32, Type)]) {
        for (b, t) in items {
            self.narrow.insert(*b, t.clone());
        }
    }

    fn e326(&mut self, span: &Span) {
        let tsrc = self.src(span);
        let needed = if crate::v1::enabled() {
            "assignable name, field or list element"
        } else {
            "name, field or list element"
        };
        let err = make_error(
            self.sources,
            "KRV-E326",
            span,
            &tsrc,
            needed,
            &[("target", &tsrc)],
        );
        self.errors.push(err);
    }

    fn check_lvalue(&mut self, e: &mut Expr, allow_bound_read: bool) -> Option<Type> {
        let span = e.span.clone();
        match &mut e.kind {
            ExprKind::Name(name) => {
                if let Some((b, ty)) = self.lookup_local(name) {
                    let _ = ty;
                    self.record_capture(b);
                    let raw = self.lookup_local_raw(name).unwrap();
                    // For assignment the declared (un-narrowed) type is used.
                    let declared = is_nullable(&raw.1) && fits(&raw.1, &raw.1);
                    let ty = raw.1.clone();
                    let _ = declared;
                    e.res = Res::Local(b);
                    e.ty = ty.clone();
                    Some(ty)
                } else {
                    let name_c = name.clone();
                    if let Some(imp) = self.find_import_with_item(&name_c, false) {
                        let info = self.env.infos[self.module].clone();
                        emit_e103(self.sources, &info, imp, &name_c, self.errors);
                    } else {
                        self.err_e101(&span, &name_c);
                    }
                    e.res = Res::Error;
                    e.ty = Type::Error;
                    None
                }
            }
            ExprKind::Field { base, name, member_span } => {
                let bt = self.check_lvalue(base, true)?;
                if bt.is_error() {
                    e.res = Res::Error;
                    e.ty = Type::Error;
                    return None;
                }
                if let Type::Nullable(inner) = &bt {
                    let found_src = self.src(&base.span);
                    let needed = self.type_name(inner);
                    let err = make_error(
                        self.sources,
                        "KRV-E324",
                        &base.span,
                        &found_src,
                        &needed,
                        &[("found", &found_src), ("needed", &needed)],
                    );
                    self.errors.push(err);
                    e.res = Res::Error;
                    e.ty = Type::Error;
                    return None;
                }
                if crate::v1::enabled() {
                    if let Type::Param(p) = &bt {
                        if let Some((_bound, fty)) = self.bound_field(*p, name) {
                            if !allow_bound_read {
                                self.e326(&span);
                                e.res = Res::Error;
                                e.ty = Type::Error;
                                return None;
                            }
                            e.res = Res::BoundField(name.clone());
                            e.ty = fty.clone();
                            return Some(fty);
                        }
                    }
                }
                if let Some(id) = type_id_of(&bt) {
                    if self.env.type_defs[id as usize].kind == TypeKind::Struct {
                        if let Some(idx) = self.env.type_defs[id as usize].fields.iter().position(|(f, _)| f == name) {
                            let fty = self.env.type_defs[id as usize].fields[idx].1.clone();
                            e.res = Res::FieldGet(idx as i32, false);
                            e.ty = fty.clone();
                            return Some(fty);
                        }
                    }
                }
                if matches!(bt, Type::String | Type::List(_)) {
                    self.e326(&span);
                } else {
                    let td = self.type_name(&bt);
                    let found = format!(".{}", name);
                    let err = make_error(
                        self.sources,
                        "KRV-E307",
                        member_span,
                        &found,
                        "existing field or method",
                        &[("type", &td), ("name", name)],
                    );
                    self.errors.push(err);
                }
                e.res = Res::Error;
                e.ty = Type::Error;
                None
            }
            ExprKind::Index { base, index } => {
                let bt = self.check_lvalue(base, true);
                let it = self.check_expr(index, Some(&Type::Int));
                if !matches!(it, Type::Int | Type::Error) {
                    let fd = self.type_name(&it);
                    let err = make_error(
                        self.sources,
                        "KRV-E320",
                        &index.span,
                        &fd,
                        "Int",
                        &[("found", &fd)],
                    );
                    self.errors.push(err);
                }
                match bt {
                    Some(Type::List(elem)) => {
                        e.res = Res::ListGet;
                        e.ty = (*elem).clone();
                        Some(*elem)
                    }
                    Some(Type::String) | Some(Type::Error) | None => {
                        if let Some(Type::String) = bt {
                            self.e326(&span);
                        }
                        e.res = Res::Error;
                        e.ty = Type::Error;
                        None
                    }
                    Some(other) => {
                        let _ = other;
                        e.res = Res::Error;
                        e.ty = Type::Error;
                        None
                    }
                }
            }
            _ => {
                self.e326(&span);
                self.check_expr(e, None);
                None
            }
        }
    }
}
