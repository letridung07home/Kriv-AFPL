use std::collections::HashSet;

use crate::ast::*;
use crate::diagnostics::make_error;
use super::context::{block_always_exits, Checker, Local, RetCtx};
use super::model::*;

impl<'a> Checker<'a> {
    pub(super) fn check_fn(&mut self, fd: &mut FnDecl, sig_idx: usize) {
        let sig = self.env.fn_sigs[sig_idx].clone();
        self.scopes.clear();
        self.narrow.clear();
        self.ret = RetCtx::Fn(sig.ret.clone());
        self.in_test = false;
        self.test_depth = 0;
        self.in_loop = 0;
        self.direct_caps.clear();
        self.fn_calls.clear();
        self.current_test = None;
        self.lambdas.clear();
        self.binding_owner.clear();
        self.type_scope.clear();
        self.current_bounds.clear();
        for tp in &sig.type_params {
            self.type_scope.push((tp.name.clone(), Type::Param(tp.id)));
            if let Some(b) = &tp.bound {
                self.current_bounds.insert(tp.id, b.clone());
            }
        }
        self.current_generic_sig = if sig.is_generic() { Some(sig_idx) } else { None };
        self.push_scope();
        let mut seen: HashSet<String> = HashSet::new();
        for (i, p) in fd.params.iter_mut().enumerate() {
            if !seen.insert(p.name.clone()) {
                let e = make_error(
                    self.sources,
                    "KRV-E108",
                    &p.span,
                    &p.name,
                    "other name",
                    &[("name", &p.name)],
                );
                self.errors.push(e);
            }
            let ty = sig.params.get(i).map(|(_, t)| t.clone()).unwrap_or(Type::Error);
            let binding = self.fresh_binding();
            p.binding = binding;
            self.note_local(binding);
            if let Some(scope) = self.scopes.last_mut() {
                scope.push(Local { name: p.name.clone(), binding, ty });
            }
        }
        self.check_block(&mut fd.body, 0);
        if let RetCtx::Fn(Some(r)) = self.ret.clone() {
            if !r.is_error() && !block_always_exits(&fd.body) {
                let rdisp = self.type_name(&r);
                let e = make_error(
                    self.sources,
                    "KRV-E303",
                    &fd.body.rbrace,
                    "end of function",
                    &format!("return {}", rdisp),
                    &[("type", &rdisp)],
                );
                self.errors.push(e);
            }
        }
        self.pop_scope();
        let key = (self.module, fd.name.clone());
        self.uses.fn_direct.insert(key.clone(), std::mem::take(&mut self.direct_caps));
        self.uses.fn_calls.insert(key, std::mem::take(&mut self.fn_calls));
        self.type_scope.clear();
        self.current_bounds.clear();
        self.current_generic_sig = None;
    }

    pub(super) fn check_test(&mut self, td: &mut TestDecl, index: usize) {
        self.scopes.clear();
        self.narrow.clear();
        self.ret = RetCtx::Test;
        self.in_test = true;
        self.test_depth = 0;
        self.in_loop = 0;
        self.direct_caps.clear();
        self.fn_calls.clear();
        self.current_test = Some(index);
        self.lambdas.clear();
        self.binding_owner.clear();
        self.type_scope.clear();
        self.current_bounds.clear();
        self.current_generic_sig = None;
        self.push_scope();
        self.check_block(&mut td.body, 0);
        self.pop_scope();
        let uses = TestUses {
            module: self.module,
            index,
            name: td.name.clone(),
            span: td.span.clone(),
            direct: std::mem::take(&mut self.direct_caps),
            calls: std::mem::take(&mut self.fn_calls),
        };
        self.uses.tests.push(uses);
        self.current_test = None;
    }
}
