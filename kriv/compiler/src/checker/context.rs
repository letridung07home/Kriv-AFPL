use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::model::*;
use super::types::*;

#[derive(Default)]
pub struct Uses {
    pub fn_direct: HashMap<(usize, String), Vec<DirectCap>>,
    pub fn_calls: HashMap<(usize, String), Vec<(usize, String)>>,
    pub tests: Vec<TestUses>,
}

#[derive(Clone, Debug)]
pub(super) enum RetCtx {
    Fn(Option<Type>),
    Test,
}

pub(super) struct Local {
    pub(super) name: String,
    pub(super) binding: u32,
    pub(super) ty: Type,
}

#[derive(Clone, Debug, Default)]
pub(super) struct CondInfo {
    pub(super) then_narrow: Vec<(u32, Type)>,
    pub(super) else_narrow: Vec<(u32, Type)>,
}

pub(super) struct LambdaCtx {
    pub(super) id: u32,
    pub(super) reqs: HashSet<String>,
}

pub(super) struct Checker<'a> {
    pub(super) sources: &'a Sources,
    pub(super) env: &'a mut Env,
    pub(super) errors: &'a mut Vec<Error>,
    pub(super) scopes: Vec<Vec<Local>>,
    pub(super) narrow: HashMap<u32, Type>,
    pub(super) next_binding: &'a mut u32,
    pub(super) module: usize,
    pub(super) ret: RetCtx,
    pub(super) in_test: bool,
    pub(super) test_depth: u32,
    pub(super) in_loop: u32,
    pub(super) direct_caps: Vec<DirectCap>,
    pub(super) fn_calls: Vec<(usize, String)>,
    pub(super) uses: &'a mut Uses,
    pub(super) current_test: Option<usize>,
    /// Active lambda bodies, outer to inner. Each carries the needs found in
    /// that body (not including nested lambda bodies).
    pub(super) lambdas: Vec<LambdaCtx>,
    /// Binding id -> declaring lambda expression id; 0 means a named function
    /// or test body.
    pub(super) binding_owner: HashMap<u32, u32>,
    pub(super) lambda_captures: HashMap<u32, Vec<u32>>,
    pub(super) captured_bindings: HashSet<u32>,
    /// Type parameters in scope while checking a generic declaration body.
    pub(super) type_scope: Vec<(String, Type)>,
    /// Declared bounds of the current generic function's type parameters.
    pub(super) current_bounds: HashMap<u32, BoundInfo>,
    /// Signature index of the generic function whose body is being checked.
    pub(super) current_generic_sig: Option<usize>,
}

impl<'a> Checker<'a> {
    pub(super) fn src(&self, span: &Span) -> String {
        self.sources.slice(span)
    }

    pub(super) fn type_name(&self, t: &Type) -> String {
        self.env.type_display(t)
    }

    pub(super) fn fresh_binding(&mut self) -> u32 {
        let b = *self.next_binding;
        *self.next_binding += 1;
        b
    }

    /// Record where a newly created local binding lives. Called right after
    /// `fresh_binding` for parameters, lets, loop variables, and pattern
    /// bindings.
    pub(super) fn note_local(&mut self, binding: u32) {
        let owner = self.lambdas.last().map(|l| l.id).unwrap_or(0);
        self.binding_owner.insert(binding, owner);
    }

    /// Record that a name expression refers to binding `b`: if it is bound
    /// outside the innermost active lambda, it is captured by that lambda and
    /// by every enclosing lambda up to its declaring scope.
    pub(super) fn record_capture(&mut self, b: u32) {
        let Some(inner) = self.lambdas.last().map(|l| l.id) else {
            return;
        };
        let owner = self.binding_owner.get(&b).copied().unwrap_or(0);
        if owner == inner {
            return;
        }
        self.captured_bindings.insert(b);
        for l in self.lambdas.iter().rev() {
            if l.id == owner {
                break;
            }
            let entry = self.lambda_captures.entry(l.id).or_default();
            if !entry.contains(&b) {
                entry.push(b);
            }
        }
    }

    /// Record a capability use at a call site: inside a lambda it feeds that
    /// lambda's inferred needs; in a named function or test it is a direct
    /// requirement of that body.
    pub(super) fn record_direct_cap(&mut self, cap: &str, callee: &str, span: &Span) {
        if let Some(l) = self.lambdas.last_mut() {
            l.reqs.insert(cap.to_string());
        } else {
            self.direct_caps.push(DirectCap {
                cap: cap.to_string(),
                callee: callee.to_string(),
                span: span.clone(),
            });
        }
    }

    /// Record a call to a named function: in a named function or test it adds
    /// the call edge for transitive needs; inside a lambda it adds the callee's
    /// declared needs to the lambda's inferred needs.
    pub(super) fn record_named_call(&mut self, module: usize, name: &str, declared: &[String]) {
        if let Some(l) = self.lambdas.last_mut() {
            for c in declared {
                l.reqs.insert(c.clone());
            }
        } else {
            self.fn_calls.push((module, name.to_string()));
        }
    }

    /// Record the capabilities of a function type at a call site.
    pub(super) fn record_fn_type_needs(&mut self, needs: &[String], callee: &str, span: &Span) {
        for cap in needs {
            if CAPS.contains(&cap.as_str()) {
                self.record_direct_cap(cap, callee, span);
            }
        }
    }

    pub(super) fn fn_type_of_sig(&self, sig_idx: usize) -> Type {
        let sig = &self.env.fn_sigs[sig_idx];
        Type::Fn(FnType {
            params: sig.params.iter().map(|(_, t)| t.clone()).collect(),
            ret: sig.ret.clone().map(Box::new),
            needs: declared_caps(&sig.needs),
        })
    }

    pub(super) fn push_scope(&mut self) {
        self.scopes.push(Vec::new());
    }

    pub(super) fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub(super) fn lookup_local(&self, name: &str) -> Option<(u32, Type)> {
        for scope in self.scopes.iter().rev() {
            for local in scope.iter().rev() {
                if local.name == name {
                    let ty = self.narrow.get(&local.binding).cloned().unwrap_or_else(|| local.ty.clone());
                    return Some((local.binding, ty));
                }
            }
        }
        None
    }

    pub(super) fn lookup_local_raw(&self, name: &str) -> Option<(u32, Type)> {
        for scope in self.scopes.iter().rev() {
            for local in scope.iter().rev() {
                if local.name == name {
                    return Some((local.binding, local.ty.clone()));
                }
            }
        }
        None
    }

    pub(super) fn resolve_type(&mut self, te: &TypeExpr) -> Type {
        resolve_type_expr(
            self.sources,
            self.env,
            self.errors,
            self.module,
            &self.type_scope,
            te,
        )
    }

    pub(super) fn subst_type(&mut self, t: &Type, map: &[(u32, Type)], place: Option<&Span>) -> Type {
        subst_type_env(self.env, self.sources, self.errors, self.module, t, map, place)
    }

    /// Resolve a type name written in a literal or pattern position.
    pub(super) fn resolve_literal_type(
        &mut self,
        name: &str,
        name_span: &Span,
        type_args: &[TypeExpr],
        _full_span: &Span,
    ) -> Type {
        let te = if type_args.is_empty() {
            TypeExpr { kind: TypeExprKind::Named(name.to_string()), span: name_span.clone() }
        } else {
            let end = self.generic_end(type_args);
            TypeExpr {
                kind: TypeExprKind::Generic {
                    name: name.to_string(),
                    name_span: name_span.clone(),
                    args: type_args.to_vec(),
                },
                span: Span::new(name_span.file, name_span.start, end),
            }
        };
        self.resolve_type(&te)
    }

    fn generic_end(&self, type_args: &[TypeExpr]) -> usize {
        let last = type_args.last().map(|a| a.span.end).unwrap_or(0);
        let file = type_args.first().map(|a| a.span.file).unwrap_or(0);
        let text = self.sources.files.get(file).map(|f| f.text.as_bytes());
        if let Some(bytes) = text {
            let mut end = last;
            while end < bytes.len() && bytes[end] != b'>' {
                end += 1;
            }
            if end < bytes.len() {
                end += 1;
            }
            end
        } else {
            last
        }
    }

    pub(super) fn known_type_name(&self, name: &str) -> bool {
        if crate::v1::enabled() && matches!(name, "Float" | "Result") {
            return true;
        }
        if matches!(
            name,
            "Int" | "Bool" | "String" | "Null" | "Json" | "HttpRequest" | "HttpResponse" | "Tcp" | "Map"
        ) {
            return true;
        }
        let info = &self.env.infos[self.module];
        if let Some(item) = info.top.get(name) {
            return item.is_type_like();
        }
        if let Some((_, item)) = info.import_scope.get(name) {
            return item.is_type_like();
        }
        false
    }

    pub(super) fn check_conforms_here(&mut self, ty: &Type, bound: &BoundInfo) -> bool {
        let sym = self.current_bounds.clone();
        check_conforms(self.env, self.sources, self.errors, ty, bound, &sym)
    }

    /// Look up a field of a symbolic type parameter through its declared
    /// bound. Returns the bound and the substituted field type.
    pub(super) fn bound_field(&mut self, p: u32, name: &str) -> Option<(BoundInfo, Type)> {
        let bound = self.current_bounds.get(&p).cloned()?;
        let fields = iface_fields(self.env, self.sources, self.errors, &bound);
        fields
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| (bound, t))
    }

    /// Register a generic function call or value: concrete instantiations are
    /// collected; symbolic ones inside a generic body record a template.
    pub(super) fn instantiate_fn_use(&mut self, sig_idx: usize, type_args: &[Type], place: &Span) -> Option<usize> {
        if type_args.iter().any(|t| t.is_error()) {
            return None;
        }
        let symbolic = type_args.iter().any(|t| contains_param(t, &self.env.type_defs));
        if symbolic {
            if let Some(cur) = self.current_generic_sig {
                self.env.fn_templates.entry(cur).or_default().push(FnTemplateCall {
                    callee_sig: sig_idx,
                    type_args: type_args.to_vec(),
                    place: place.clone(),
                });
            }
            return None;
        }
        add_fn_instance(self.env, self.sources, self.errors, sig_idx, type_args)
    }

    /// Substitute and check every bound of `sig_idx` with concrete or
    /// symbolic `type_args`. Reports KRV-E358 at `place`.
    pub(super) fn check_generic_bounds(&mut self, sig_idx: usize, type_args: &[Type], place: &Span) {
        let (params, map) = {
            let sig = &self.env.fn_sigs[sig_idx];
            let map: Vec<(u32, Type)> = sig
                .type_params
                .iter()
                .map(|p| p.id)
                .zip(type_args.iter().cloned())
                .collect();
            (sig.type_params.clone(), map)
        };
        for (i, tp) in params.iter().enumerate() {
            let Some(bound) = &tp.bound else { continue };
            let new_args: Vec<Type> = bound.args.iter().map(|a| self.subst_type(a, &map, Some(place))).collect();
            let bound2 = BoundInfo {
                interface: bound.interface,
                interface_span: bound.interface_span.clone(),
                args: new_args,
                span: bound.span.clone(),
            };
            let actual = type_args.get(i).cloned().unwrap_or(Type::Error);
            if actual.is_error() {
                continue;
            }
            if !self.check_conforms_here(&actual, &bound2) {
                report_bound_failure(self.env, self.sources, self.errors, &actual, &bound2, place);
            }
        }
    }

    pub(super) fn err_e101(&mut self, span: &Span, name: &str) {
        let e = make_error(self.sources, "KRV-E101", span, name, "declared name", &[("name", name)]);
        self.errors.push(e);
    }

    /// Report KRV-E337 and replace `edit_span` with `needed`.
    pub(super) fn member_fix(&mut self, err_span: &Span, edit_span: &Span, ty: &str, found: &str, needed: &str) {
        let err = make_error(self.sources, "KRV-E337", err_span, found, needed, &[("type", ty), ("name", found), ("needed", needed)]);
        let edit = make_edit(self.sources, edit_span.file, edit_span.start, edit_span.end, needed);
        self.errors.push(with_fix(err, vec![edit]));
    }

    pub(super) fn type_lookup(&self, name: &str) -> Option<Type> {
        match name {
            "Float" if crate::v1::enabled() => return Some(Type::Float),
            "Result" if crate::v1::enabled() => return None,
            "Int" => return Some(Type::Int),
            "Bool" => return Some(Type::Bool),
            "String" => return Some(Type::String),
            "Null" => return Some(Type::Null),
            "Json" => return Some(Type::Json),
            "HttpRequest" => return Some(Type::HttpRequest),
            "HttpResponse" => return Some(Type::HttpResponse),
            "Tcp" => return Some(Type::Tcp),
            _ => {}
        }
        let info = &self.env.infos[self.module];
        if let Some(TopItem::Type(id)) = info.top.get(name) {
            return Some(type_from_id(*id, &self.env.type_defs));
        }
        if let Some((_, TopItem::Type(id))) = info.import_scope.get(name) {
            return Some(type_from_id(*id, &self.env.type_defs));
        }
        None
    }

    pub(super) fn find_import_with_item(&self, name: &str, want_type: bool) -> Option<usize> {
        let info = &self.env.infos[self.module];
        let mut found = None;
        for (i, imp) in info.imports.iter().enumerate() {
            if imp.module < self.env.infos.len() {
                if let Some(item) = self.env.infos[imp.module].top.get(name) {
                    if item.is_type() == want_type {
                        if found.is_some() {
                            return None;
                        }
                        found = Some(i);
                    }
                }
            }
        }
        found
    }
}

pub(super) fn block_always_exits(block: &Block) -> bool {
    if let Some(last) = block.stmts.last() {
        stmt_always_exits(last)
    } else {
        false
    }
}

pub(super) fn stmt_always_exits(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Return(_) | StmtKind::Fail(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::If { then_block, else_branch: Some(eb), .. } => {
            let e = match eb {
                ElseBranch::Block(b) => block_always_exits(b),
                ElseBranch::If(s) => stmt_always_exits(s),
            };
            block_always_exits(then_block) && e
        }
        StmtKind::While { .. } => false,
        StmtKind::Match { arms, .. } => arms.iter().all(|a| match &a.body {
            ArmBody::Block(b) => block_always_exits(b),
            ArmBody::Expr(e) => matches!(&e.kind, ExprKind::Match { .. }),
        }),
        StmtKind::Expr(e) => matches!(&e.kind, ExprKind::Match { .. }),
        _ => false,
    }
}
