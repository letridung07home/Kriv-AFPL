use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::model::*;
use super::types::{type_from_id, TypeResolver};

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
    pub(super) infos: &'a [ModuleInfo],
    pub(super) type_defs: &'a [TypeDef],
    pub(super) fn_sigs: &'a [FnSig],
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
}

impl<'a> Checker<'a> {
    pub(super) fn src(&self, span: &Span) -> String {
        self.sources.slice(span)
    }

    pub(super) fn type_name(&self, t: &Type) -> String {
        let defs = self.type_defs;
        t.display(&|id| {
            defs.get(id as usize)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "?".to_string())
        })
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
        let sig = &self.fn_sigs[sig_idx];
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
        let mut tr = TypeResolver {
            sources: self.sources,
            infos: self.infos,
            type_defs: self.type_defs,
            errors: self.errors,
            module: self.module,
        };
        tr.resolve(te)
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
        let info = &self.infos[self.module];
        if let Some(TopItem::Type(id)) = info.top.get(name) {
            return Some(type_from_id(*id, self.type_defs));
        }
        if let Some((_, TopItem::Type(id))) = info.import_scope.get(name) {
            return Some(type_from_id(*id, self.type_defs));
        }
        None
    }

    pub(super) fn find_import_with_item(&self, name: &str, want_type: bool) -> Option<usize> {
        let info = &self.infos[self.module];
        let mut found = None;
        for (i, imp) in info.imports.iter().enumerate() {
            if imp.module < self.infos.len() {
                if let Some(item) = self.infos[imp.module].top.get(name) {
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
