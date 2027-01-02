use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::model::*;

pub(super) struct TypeResolver<'a, 'b> {
    pub(super) sources: &'a Sources,
    pub(super) errors: &'a mut Vec<Error>,
    pub(super) env: &'b mut Env,
    pub(super) module: usize,
    pub(super) scope: Vec<(String, Type)>,
    pub(super) alias_stack: Vec<usize>,
    /// Written type form at the current use site for the built-in Result cap.
    pub(super) cap_place: Option<Span>,
}

pub fn resolve_type_expr(
    sources: &Sources,
    env: &mut Env,
    errors: &mut Vec<Error>,
    module: usize,
    scope: &[(String, Type)],
    te: &TypeExpr,
) -> Type {
    let mut tr = TypeResolver {
        sources,
        errors,
        env,
        module,
        scope: scope.to_vec(),
        alias_stack: Vec::new(),
        cap_place: None,
    };
    tr.resolve(te)
}

/// Substitute type parameters in `t` and re-instantiate generic types whose
/// arguments change.
pub fn subst_type_env(
    env: &mut Env,
    sources: &Sources,
    errors: &mut Vec<Error>,
    module: usize,
    t: &Type,
    map: &[(u32, Type)],
    cap_place: Option<&Span>,
) -> Type {
    let mut tr = TypeResolver {
        sources,
        errors,
        env,
        module,
        scope: Vec::new(),
        alias_stack: Vec::new(),
        cap_place: cap_place.cloned(),
    };
    tr.subst_type(t, map)
}

impl<'a, 'b> TypeResolver<'a, 'b> {
    pub(super) fn resolve(&mut self, te: &TypeExpr) -> Type {
        match &te.kind {
            TypeExprKind::Error => Type::Error,
            TypeExprKind::Named(name) => self.resolve_named(name, Vec::new(), &te.span, &te.span),
            TypeExprKind::Generic { name, name_span, args } => {
                let refs: Vec<&TypeExpr> = args.iter().collect();
                self.resolve_named_generic(name, &refs, &te.span, name_span)
            }
            TypeExprKind::List(inner) => Type::List(Box::new(self.resolve(inner))),
            TypeExprKind::Map(args) => {
                if args.len() != 1 {
                    if crate::v1::enabled() {
                        for a in args {
                            let _ = self.resolve(a);
                        }
                        let found = self.sources.slice(&te.span);
                        self.errors.push(make_error(
                            self.sources,
                            "KRV-E112",
                            &te.span,
                            &found,
                            "Map<V>",
                            &[("type", "Map"), ("n", "1")],
                        ));
                    } else {
                        let found = self.sources.slice(&te.span);
                        self.errors.push(make_error(
                            self.sources,
                            "KRV-E112",
                            &te.span,
                            &found,
                            "`Map<V>`",
                            &[("type", "Map"), ("n", "1")],
                        ));
                    }
                    return Type::Error;
                }
                Type::Map(Box::new(self.resolve(&args[0])))
            }
            TypeExprKind::Nullable(inner) => Type::Nullable(Box::new(self.resolve(inner))),
            TypeExprKind::Fn { params, ret, needs } => {
                let ps: Vec<Type> = params.iter().map(|p| self.resolve(p)).collect();
                let r = ret.as_ref().map(|t| Box::new(self.resolve(t)));
                let caps = match needs {
                    Some(clause) => super::needs::validate_needs_clause(self.sources, clause, self.errors),
                    None => Vec::new(),
                };
                Type::Fn(FnType { params: ps, ret: r, needs: caps })
            }
            TypeExprKind::Union(_) => {
                let found = self.sources.slice(&te.span);
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E111",
                    &te.span,
                    &found,
                    "T | Null or a named union",
                    &[],
                ));
                Type::Error
            }
        }
    }

    fn e112(&mut self, type_name: &str, n: usize, found: &str, needed: &str, place: &Span) {
        let ns = n.to_string();
        self.errors.push(make_error(
            self.sources,
            "KRV-E112",
            place,
            found,
            needed,
            &[("type", type_name), ("n", &ns)],
        ));
    }

    fn with_cap_place(&mut self, whole: &Span, f: impl FnOnce(&mut Self) -> Type) -> Type {
        let save = self.cap_place.clone();
        if self.cap_place.is_none() {
            self.cap_place = Some(whole.clone());
        }
        let t = f(self);
        self.cap_place = save;
        t
    }

    fn resolve_named(&mut self, name: &str, args: Vec<TypeExpr>, whole: &Span, name_span: &Span) -> Type {
        let refs: Vec<&TypeExpr> = args.iter().collect();
        self.resolve_named_generic(name, &refs, whole, name_span)
    }

    fn resolve_named_generic(
        &mut self,
        name: &str,
        args: &[&TypeExpr],
        whole: &Span,
        name_span: &Span,
    ) -> Type {
        // Built-in scalar and runtime types.
        let builtin = match name {
            "Float" if crate::v1::enabled() => Some(Type::Float),
            "Int" => Some(Type::Int),
            "Bool" => Some(Type::Bool),
            "String" => Some(Type::String),
            "Null" => Some(Type::Null),
            "Json" => Some(Type::Json),
            "HttpRequest" => Some(Type::HttpRequest),
            "HttpResponse" => Some(Type::HttpResponse),
            "Tcp" => Some(Type::Tcp),
            _ => None,
        };
        if let Some(b) = builtin {
            if !args.is_empty() {
                if crate::v1::enabled() {
                    let found = self.sources.slice(whole);
                    self.e112(name, 0, &found, name, whole);
                } else {
                    self.e112(name, 0, name, "`Map<V>`", name_span);
                }
                return Type::Error;
            }
            return b;
        }
        if crate::v1::enabled() && name == "Result" {
            let Some(ridx) = self.env.result_idx else {
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E110",
                    name_span,
                    name,
                    "declared type",
                    &[("type", name)],
                ));
                return Type::Error;
            };
            if args.len() != 2 {
                let found = self.sources.slice(whole);
                self.e112("Result", 2, &found, "Result<T, E>", whole);
                return Type::Error;
            }
            let rargs: Vec<Type> = args.iter().map(|a| self.resolve(a)).collect();
            return self.with_cap_place(whole, |tr| tr.instantiate_generic_type(ridx, rargs));
        }
        if name == "Map" {
            if crate::v1::enabled() {
                let found = self.sources.slice(whole);
                self.e112("Map", 1, &found, "Map<V>", whole);
            } else {
                self.e112("Map", 1, name, "`Map<V>`", name_span);
            }
            return Type::Error;
        }
        // Type parameters in scope shadow top-level type names.
        if let Some((_, ty)) = self.scope.iter().rev().find(|(n, _)| n == name) {
            if !args.is_empty() {
                let found = self.sources.slice(whole);
                self.e112(name, 0, &found, name, whole);
                return Type::Error;
            }
            return ty.clone();
        }
        let top = self.env.infos[self.module].top.get(name).cloned();
        if let Some(item) = top {
            return self.resolve_top(name, item, args, whole, name_span);
        }
        let imported = self.env.infos[self.module].import_scope.get(name).cloned();
        if let Some((_, item)) = imported {
            return self.resolve_top(name, item, args, whole, name_span);
        }
        // E103: exists in an imported module but not imported.
        if let Some(imp_idx) = self.find_import_with_type(name) {
            let info = self.env.infos[self.module].clone();
            emit_e103(self.sources, &info, imp_idx, name, self.errors);
            return Type::Error;
        }
        if let Some(kriv) = ts_type_name(name) {
            if args.is_empty() {
                let found = self.sources.slice(name_span);
                let err = make_error(self.sources, "KRV-E341", name_span, &found, kriv, &[("type", name), ("needed", kriv)]);
                let edit = make_edit(self.sources, name_span.file, name_span.start, name_span.end, kriv);
                self.errors.push(with_fix(err, vec![edit]));
                return Type::Error;
            }
        }
        self.errors.push(make_error(
            self.sources,
            "KRV-E110",
            name_span,
            name,
            "declared type",
            &[("type", name)],
        ));
        Type::Error
    }

    fn resolve_top(&mut self, name: &str, item: TopItem, args: &[&TypeExpr], whole: &Span, name_span: &Span) -> Type {
        match item {
            TopItem::Type(id) => {
                if !args.is_empty() {
                    if crate::v1::enabled() {
                        let found = self.sources.slice(whole);
                        self.e112(name, 0, &found, name, whole);
                    } else {
                        self.e112(name, 0, name, "`Map<V>`", name_span);
                    }
                    return Type::Error;
                }
                type_from_id(id, &self.env.type_defs)
            }
            TopItem::GenericType(idx) => {
                let (params, decl_name) = {
                    let d = &self.env.generic_types[idx];
                    (d.params.clone(), d.name.clone())
                };
                if args.len() != params.len() {
                    let found = self.sources.slice(whole);
                    let needed = arity_needed(&decl_name, &params);
                    self.e112(&decl_name, params.len(), &found, &needed, whole);
                    return Type::Error;
                }
                let rargs: Vec<Type> = args.iter().map(|a| self.resolve(a)).collect();
                self.with_cap_place(whole, |tr| tr.instantiate_generic_type(idx, rargs))
            }
            TopItem::Alias(idx) => {
                let (params, decl_name) = {
                    let d = &self.env.aliases[idx];
                    (d.params.clone(), d.name.clone())
                };
                if args.len() != params.len() {
                    let found = self.sources.slice(whole);
                    let needed = arity_needed(&decl_name, &params);
                    self.e112(&decl_name, params.len(), &found, &needed, whole);
                    return Type::Error;
                }
                let rargs: Vec<Type> = args.iter().map(|a| self.resolve(a)).collect();
                self.with_cap_place(whole, |tr| tr.expand_alias(idx, rargs))
            }
            TopItem::Interface(idx) => {
                let iface_name = self.env.interfaces[idx].name.clone();
                let found = if args.is_empty() {
                    iface_name
                } else {
                    let rargs: Vec<Type> = args.iter().map(|a| self.resolve(a)).collect();
                    self.env.type_display_for_args(&iface_name, &rargs)
                };
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E356",
                    whole,
                    &found,
                    "a type",
                    &[("found", &found)],
                ));
                Type::Error
            }
            TopItem::Fn(_) => {
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E110",
                    name_span,
                    name,
                    "declared type",
                    &[("type", name)],
                ));
                Type::Error
            }
        }
    }

    fn find_import_with_type(&self, name: &str) -> Option<usize> {
        let info = &self.env.infos[self.module];
        let mut found = None;
        for (i, imp) in info.imports.iter().enumerate() {
            if imp.module < self.env.infos.len() {
                if let Some(item) = self.env.infos[imp.module].top.get(name) {
                    if item.is_type_like() {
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

    /// Resolve a function type-parameter bound `I` or `I<Args>`.
    pub(super) fn resolve_bound(&mut self, bound: &BoundDecl) -> Option<BoundInfo> {
        let name = &bound.name;
        let interface_idx: Option<usize>;
        let top = self.env.infos[self.module].top.get(name).cloned();
        let imported = self.env.infos[self.module].import_scope.get(name).cloned();
        if let Some(item) = top {
            match item {
                TopItem::Interface(idx) => interface_idx = Some(idx),
                _ => {
                    self.errors.push(make_error(
                        self.sources,
                        "KRV-E361",
                        &bound.name_span,
                        name,
                        "declared interface",
                        &[("found", name)],
                    ));
                    return None;
                }
            }
        } else if let Some((_, item)) = imported {
            match item {
                TopItem::Interface(idx) => interface_idx = Some(idx),
                _ => {
                    self.errors.push(make_error(
                        self.sources,
                        "KRV-E361",
                        &bound.name_span,
                        name,
                        "declared interface",
                        &[("found", name)],
                    ));
                    return None;
                }
            }
        } else if matches!(
            name.as_str(),
            "Int" | "Bool" | "String" | "Null" | "Json" | "HttpRequest" | "HttpResponse" | "Tcp" | "Map"
        ) || (crate::v1::enabled() && matches!(name.as_str(), "Float" | "Result")) {
            self.errors.push(make_error(
                self.sources,
                "KRV-E361",
                &bound.name_span,
                name,
                "declared interface",
                &[("found", name)],
            ));
            return None;
        } else if let Some(imp_idx) = self.find_import_with_interface(name) {
            let info = self.env.infos[self.module].clone();
            emit_e103(self.sources, &info, imp_idx, name, self.errors);
            return None;
        } else {
            // A declared non-interface item in an imported module.
            let mut non_iface = false;
            for imp in &self.env.infos[self.module].imports {
                if imp.module < self.env.infos.len() {
                    if let Some(item) = self.env.infos[imp.module].top.get(name) {
                        if !matches!(item, TopItem::Interface(_)) {
                            non_iface = true;
                        }
                    }
                }
            }
            if non_iface {
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E361",
                    &bound.name_span,
                    name,
                    "declared interface",
                    &[("found", name)],
                ));
            } else {
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E110",
                    &bound.name_span,
                    name,
                    "declared type",
                    &[("type", name)],
                ));
            }
            return None;
        }
        let idx = interface_idx?;
        let (params, iface_name, iface_span) = {
            let i = &self.env.interfaces[idx];
            (i.params.clone(), i.name.clone(), i.name_span.clone())
        };
        let rargs: Vec<Type> = bound.args.iter().map(|a| self.resolve(a)).collect();
        if rargs.len() != params.len() {
            let found = self.sources.slice(&bound.span);
            let needed = arity_needed(&iface_name, &params);
            self.e112(&iface_name, params.len(), &found, &needed, &bound.span);
            return None;
        }
        Some(BoundInfo {
            interface: idx,
            interface_span: iface_span,
            args: rargs,
            span: bound.span.clone(),
        })
    }

    fn find_import_with_interface(&self, name: &str) -> Option<usize> {
        let info = &self.env.infos[self.module];
        let mut found = None;
        for (i, imp) in info.imports.iter().enumerate() {
            if imp.module < self.env.infos.len() {
                if let Some(TopItem::Interface(_)) = self.env.infos[imp.module].top.get(name) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(i);
                }
            }
        }
        found
    }

    fn eval_alias_chain(&self, stack: &[usize], repeat: usize) -> String {
        let mut ids: Vec<usize> = stack.to_vec();
        ids.push(repeat);
        let mut parts = Vec::new();
        for idx in ids {
            let a = &self.env.aliases[idx];
            let file_display = match self.env.infos.get(a.module).and_then(|m| self.sources.files.get(m.file)) {
                Some(f) => f.display.clone(),
                None => format!("module{}", a.module),
            };
            parts.push(format!("{}.{}", file_display, a.name));
        }
        parts.join(" -> ")
    }

    pub(super) fn ensure_alias(&mut self, idx: usize) {
        if self.env.aliases[idx].validated || self.env.aliases[idx].cyclic {
            return;
        }
        if let Some(pos) = self.alias_stack.iter().position(|&x| x == idx) {
            let chain = self.eval_alias_chain(&self.alias_stack[pos..], idx);
            let span = self.env.aliases[idx].name_span.clone();
            self.errors.push(make_error(
                self.sources,
                "KRV-E357",
                &span,
                &chain,
                "acyclic aliases",
                &[("chain", &chain)],
            ));
            let ids: Vec<usize> = self.alias_stack[pos..].to_vec();
            for i in ids {
                self.env.aliases[i].cyclic = true;
            }
            self.env.aliases[idx].cyclic = true;
            return;
        }
        let (module, params, pids, target) = {
            let a = &self.env.aliases[idx];
            (a.module, a.params.clone(), a.param_ids.clone(), a.target.clone())
        };
        self.alias_stack.push(idx);
        let save_module = self.module;
        let save_scope = std::mem::take(&mut self.scope);
        self.module = module;
        for (n, id) in params.iter().zip(pids.iter()) {
            self.scope.push((n.clone(), Type::Param(*id)));
        }
        let resolved = self.resolve(&target);
        self.scope = save_scope;
        self.module = save_module;
        self.alias_stack.pop();
        self.env.aliases[idx].resolved = Some(resolved);
        self.env.aliases[idx].validated = true;
    }

    fn expand_alias(&mut self, idx: usize, args: Vec<Type>) -> Type {
        self.ensure_alias(idx);
        if self.env.aliases[idx].cyclic {
            return Type::Error;
        }
        if args.iter().any(|a| a.is_error()) {
            return Type::Error;
        }
        let (template, pids) = {
            let a = &self.env.aliases[idx];
            (a.resolved.clone().unwrap_or(Type::Error), a.param_ids.clone())
        };
        let map: Vec<(u32, Type)> = pids.iter().copied().zip(args).collect();
        self.subst_type(&template, &map)
    }

    pub(super) fn ensure_interface(&mut self, idx: usize) {
        if self.env.interfaces[idx].validated {
            return;
        }
        self.env.interfaces[idx].validated = true;
        let (module, name, params, pids, fields_raw) = {
            let i = &self.env.interfaces[idx];
            (i.module, i.name.clone(), i.params.clone(), i.param_ids.clone(), i.fields_raw.clone())
        };
        let save_module = self.module;
        let save_scope = std::mem::take(&mut self.scope);
        let save_stack = std::mem::take(&mut self.alias_stack);
        self.module = module;
        for (n, id) in params.iter().zip(pids.iter()) {
            self.scope.push((n.clone(), Type::Param(*id)));
        }
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut fields = Vec::new();
        for f in fields_raw {
            if !seen.insert(f.name.clone()) {
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E113",
                    &f.name_span,
                    &f.name,
                    "unique field names",
                    &[("field", &f.name), ("type", &name)],
                ));
                continue;
            }
            let ty = self.resolve(&f.ty);
            fields.push((f.name, ty));
        }
        self.module = save_module;
        self.scope = save_scope;
        self.alias_stack = save_stack;
        self.env.interfaces[idx].fields = fields;
    }

    pub(super) fn ensure_type_template(&mut self, idx: usize) {
        if self.env.generic_types[idx].validated {
            return;
        }
        let (module, name, params, pids, kind) = {
            let d = &self.env.generic_types[idx];
            (d.module, d.name.clone(), d.params.clone(), d.param_ids.clone(), d.kind.clone())
        };
        let pending_start = self.env.generic_types[idx].instances.len();
        self.env.generic_types[idx].validating = true;
        let save_module = self.module;
        let save_scope = std::mem::take(&mut self.scope);
        let save_stack = std::mem::take(&mut self.alias_stack);
        self.module = module;
        for (n, id) in params.iter().zip(pids.iter()) {
            self.scope.push((n.clone(), Type::Param(*id)));
        }
        let mut tfields = Vec::new();
        let mut tvariants = Vec::new();
        match &kind {
            TypeDeclKind::Struct(fields) => {
                let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
                for f in fields {
                    if !seen.insert(f.name.clone()) {
                        self.errors.push(make_error(
                            self.sources,
                            "KRV-E113",
                            &f.name_span,
                            &f.name,
                            "unique field names",
                            &[("field", &f.name), ("type", &name)],
                        ));
                        continue;
                    }
                    let ty = self.resolve(&f.ty);
                    tfields.push((f.name.clone(), ty));
                }
            }
            TypeDeclKind::Union(variants) => {
                let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
                for v in variants {
                    if !seen.insert(v.name.clone()) {
                        self.errors.push(make_error(
                            self.sources,
                            "KRV-E114",
                            &v.name_span,
                            &v.name,
                            "unique variant names",
                            &[("variant", &v.name), ("type", &name)],
                        ));
                        continue;
                    }
                    let (payload, fields) = self.resolve_payload(v, &name);
                    tvariants.push(VariantInfo { name: v.name.clone(), payload, fields });
                }
            }
            TypeDeclKind::Alias(_) => {}
        }
        self.module = save_module;
        self.scope = save_scope;
        self.alias_stack = save_stack;
        self.env.generic_types[idx].template_fields = tfields;
        self.env.generic_types[idx].template_variants = tvariants;
        self.env.generic_types[idx].validating = false;
        self.env.generic_types[idx].validated = true;

        // Fill placeholders created during template validation when their
        // arguments are concrete (for example a concrete self-reference).
        let pending: Vec<(Vec<Type>, i32)> = self.env.generic_types[idx].instances[pending_start..].to_vec();
        for (args, id) in pending {
            if args.iter().all(|t| !contains_param(t, &self.env.type_defs)) {
                self.fill_instance(idx, &args, id);
            }
        }
    }

    fn resolve_payload(&mut self, v: &VariantDecl, type_name: &str) -> (u8, Vec<(String, Type)>) {
        match &v.payload {
            PayloadDecl::Unit => (0u8, Vec::new()),
            PayloadDecl::Tuple(tys) => {
                let mut out = Vec::new();
                for (i, t) in tys.iter().enumerate() {
                    out.push((i.to_string(), self.resolve(t)));
                }
                (1u8, out)
            }
            PayloadDecl::Named(fs) => {
                let mut fseen: std::collections::HashSet<String> = std::collections::HashSet::new();
                let mut out = Vec::new();
                for f in fs {
                    if !fseen.insert(f.name.clone()) {
                        self.errors.push(make_error(
                            self.sources,
                            "KRV-E113",
                            &f.name_span,
                            &f.name,
                            "unique field names",
                            &[("field", &f.name), ("type", type_name)],
                        ));
                        continue;
                    }
                    out.push((f.name.clone(), self.resolve(&f.ty)));
                }
                (2u8, out)
            }
        }
    }

    pub(super) fn instantiate_generic_type(&mut self, idx: usize, args: Vec<Type>) -> Type {
        if args.iter().any(|a| a.is_error()) {
            return Type::Error;
        }
        if let Some((_, id)) = self.env.generic_types[idx].instances.iter().find(|(a, _)| *a == args) {
            return type_from_id(*id, &self.env.type_defs);
        }
        let concrete = args.iter().all(|t| !contains_param(t, &self.env.type_defs));
        let validating = self.env.generic_types[idx].validating;
        if validating {
            // A self-reference while resolving this declaration's template:
            // create an empty placeholder; concrete placeholders are filled
            // after validation completes.
            let name = {
                let base = self.env.generic_types[idx].name.clone();
                self.env.type_display_for_args(&base, &args)
            };
            let id = self.env.type_defs.len() as i32;
            let kind = self.generic_kind(idx);
            self.env.type_defs.push(TypeDef {
                id,
                name,
                kind,
                fields: Vec::new(),
                variants: Vec::new(),
                base_name: self.env.generic_types[idx].name.clone(),
                decl_idx: idx as i32,
                type_args: args.clone(),
                module: self.env.generic_types[idx].module,
            });
            self.env.generic_types[idx].instances.push((args, id));
            return type_from_id(id, &self.env.type_defs);
        }
        if concrete && self.env.generic_types[idx].concrete_count >= GENERIC_INSTANCE_LIMIT {
            self.report_type_cap(idx);
            return Type::Error;
        }
        self.ensure_type_template(idx);
        if self.env.generic_types[idx].concrete_count >= GENERIC_INSTANCE_LIMIT && concrete {
            self.report_type_cap(idx);
            return Type::Error;
        }
        let name = {
            let base = self.env.generic_types[idx].name.clone();
            self.env.type_display_for_args(&base, &args)
        };
        let id = self.env.type_defs.len() as i32;
        let kind = self.generic_kind(idx);
        self.env.type_defs.push(TypeDef {
            id,
            name,
            kind,
            fields: Vec::new(),
            variants: Vec::new(),
            base_name: self.env.generic_types[idx].name.clone(),
            decl_idx: idx as i32,
            type_args: args.clone(),
            module: self.env.generic_types[idx].module,
        });
        if concrete {
            self.env.generic_types[idx].concrete_count += 1;
        }
        self.env.generic_types[idx].instances.push((args.clone(), id));
        self.fill_instance(idx, &args, id);
        type_from_id(id, &self.env.type_defs)
    }

    fn generic_kind(&self, idx: usize) -> TypeKind {
        match &self.env.generic_types[idx].kind {
            TypeDeclKind::Union(_) => TypeKind::Union,
            _ => TypeKind::Struct,
        }
    }

    fn fill_instance(&mut self, idx: usize, args: &[Type], id: i32) {
        let (tfields, tvariants, pids) = {
            let d = &self.env.generic_types[idx];
            (d.template_fields.clone(), d.template_variants.clone(), d.param_ids.clone())
        };
        let map: Vec<(u32, Type)> = pids.iter().copied().zip(args.iter().cloned()).collect();
        let fields: Vec<(String, Type)> = tfields
            .iter()
            .map(|(n, t)| (n.clone(), self.subst_type(t, &map)))
            .collect();
        let variants: Vec<VariantInfo> = tvariants
            .iter()
            .map(|v| {
                let vfields: Vec<(String, Type)> = v
                    .fields
                    .iter()
                    .map(|(n, t)| (n.clone(), self.subst_type(t, &map)))
                    .collect();
                VariantInfo { name: v.name.clone(), payload: v.payload, fields: vfields }
            })
            .collect();
        if let Some(def) = self.env.type_defs.get_mut(id as usize) {
            def.fields = fields;
            def.variants = variants;
        }
    }

    fn report_type_cap(&mut self, idx: usize) {
        if self.env.generic_types[idx].cap_reported {
            return;
        }
        self.env.generic_types[idx].cap_reported = true;
        let name = self.env.generic_types[idx].name.clone();
        let is_result = self.env.result_idx == Some(idx);
        let (span, found) = if is_result {
            match self.cap_place.clone() {
                Some(s) => {
                    let f = self.sources.slice(&s);
                    (s, f)
                }
                None => (self.env.generic_types[idx].name_span.clone(), name.clone()),
            }
        } else {
            (self.env.generic_types[idx].name_span.clone(), name.clone())
        };
        self.errors.push(make_error(
            self.sources,
            "KRV-E360",
            &span,
            &found,
            "at most 64 distinct instantiations",
            &[("name", &name)],
        ));
    }

    pub(super) fn subst_type(&mut self, t: &Type, map: &[(u32, Type)]) -> Type {
        match t {
            Type::Param(p) => {
                if let Some((_, ty)) = map.iter().find(|(id, _)| id == p) {
                    ty.clone()
                } else {
                    Type::Param(*p)
                }
            }
            Type::List(inner) => Type::List(Box::new(self.subst_type(inner, map))),
            Type::Map(inner) => Type::Map(Box::new(self.subst_type(inner, map))),
            Type::Nullable(inner) => Type::Nullable(Box::new(self.subst_type(inner, map))),
            Type::Fn(f) => {
                let params: Vec<Type> = f.params.iter().map(|p| self.subst_type(p, map)).collect();
                let ret = f.ret.as_ref().map(|r| Box::new(self.subst_type(r, map)));
                Type::Fn(FnType { params, ret, needs: f.needs.clone() })
            }
            Type::Struct(id) | Type::Union(id) => {
                let info = match self.env.type_defs.get(*id as usize) {
                    Some(d) if d.decl_idx >= 0 => Some((d.decl_idx as usize, d.type_args.clone())),
                    _ => None,
                };
                if let Some((decl_idx, targs)) = info {
                    let new_args: Vec<Type> = targs.iter().map(|a| self.subst_type(a, map)).collect();
                    if new_args.iter().any(|a| a.is_error()) {
                        return Type::Error;
                    }
                    let is_struct = matches!(t, Type::Struct(_));
                    let r = self.instantiate_generic_type(decl_idx, new_args);
                    match (is_struct, r) {
                        (true, Type::Error) => Type::Error,
                        (false, Type::Error) => Type::Error,
                        (_, other) => other,
                    }
                } else {
                    t.clone()
                }
            }
            other => other.clone(),
        }
    }
}

fn arity_needed(name: &str, params: &[String]) -> String {
    if params.is_empty() {
        name.to_string()
    } else {
        format!("{}<{}>", name, params.join(", "))
    }
}

/// TypeScript base type names that map to one Kriv type.
fn ts_type_name(name: &str) -> Option<&'static str> {
    match name {
        "number" => Some("Int"),
        "string" => Some("String"),
        "boolean" => Some("Bool"),
        _ => None,
    }
}

pub fn type_from_id(id: i32, type_defs: &[TypeDef]) -> Type {
    match type_defs.get(id as usize).map(|d| d.kind) {
        Some(TypeKind::Struct) => Type::Struct(id),
        Some(TypeKind::Union) => Type::Union(id),
        None => Type::Error,
    }
}

pub fn type_id_of(t: &Type) -> Option<i32> {
    match t {
        Type::Json => Some(JSON_TYPE_ID),
        Type::HttpRequest => Some(HTTP_REQUEST_ID),
        Type::HttpResponse => Some(HTTP_RESPONSE_ID),
        Type::Struct(id) | Type::Union(id) => Some(*id),
        _ => None,
    }
}

pub fn emit_e103(
    sources: &Sources,
    info: &ModuleInfo,
    imp_idx: usize,
    name: &str,
    errors: &mut Vec<Error>,
) {
    let imp = &info.imports[imp_idx];
    let found = sources.slice(&imp.span);
    let mut names: Vec<String> = imp.names.clone();
    if !names.iter().any(|n| n == name) {
        names.push(name.to_string());
    }
    names.sort();
    names.dedup();
    let needed = format!("import {{ {} }} from {}", names.join(", "), imp.path_raw);
    let mut err = make_error(
        sources,
        "KRV-E103",
        &imp.span,
        &found,
        &needed,
        &[("name", name), ("path", &imp.path)],
    );
    if imp.module != usize::MAX {
        let edit = make_edit(sources, imp.span.file, imp.span.start, imp.span.end, &needed);
        err = with_fix(err, vec![edit]);
    }
    errors.push(err);
}

pub fn fits(found: &Type, expected: &Type) -> bool {
    if found == expected {
        return true;
    }
    match (found, expected) {
        (Type::Error, _) | (_, Type::Error) => true,
        (Type::Null, Type::Nullable(_)) => true,
        (Type::Nullable(a), Type::Nullable(b)) => fits(a, b),
        (_, Type::Nullable(b)) => fits(found, b),
        (Type::Fn(a), Type::Fn(b)) => {
            a.params == b.params
                && a.ret == b.ret
                && a.needs.iter().all(|cap| b.needs.contains(cap))
        }
        _ => false,
    }
}

/// True when `t` contains a symbolic type parameter directly or through
/// generic type arguments or fields.
pub fn contains_param(t: &Type, defs: &[TypeDef]) -> bool {
    fn walk(t: &Type, defs: &[TypeDef], seen: &mut Vec<i32>) -> bool {
        match t {
            Type::Param(_) => true,
            Type::Nullable(inner) | Type::List(inner) | Type::Map(inner) => walk(inner, defs, seen),
            Type::Fn(f) => {
                f.params.iter().any(|p| walk(p, defs, seen))
                    || f.ret.as_ref().map(|r| walk(r, defs, seen)).unwrap_or(false)
            }
            Type::Struct(id) | Type::Union(id) => {
                let Some(def) = defs.get(*id as usize) else { return false; };
                if def.type_args.iter().any(|a| walk(a, defs, seen)) {
                    return true;
                }
                if seen.contains(id) {
                    return false;
                }
                seen.push(*id);
                if def.fields.iter().any(|(_, ft)| walk(ft, defs, seen)) {
                    return true;
                }
                for v in &def.variants {
                    if v.fields.iter().any(|(_, ft)| walk(ft, defs, seen)) {
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }
    walk(t, defs, &mut Vec::new())
}

/// True when `t` contains a symbolic type parameter whose id is in `ids`.
pub fn contains_any_param(t: &Type, ids: &[u32], defs: &[TypeDef]) -> bool {
    fn walk(t: &Type, ids: &[u32], defs: &[TypeDef], seen: &mut Vec<i32>) -> bool {
        match t {
            Type::Param(p) => ids.contains(p),
            Type::Nullable(inner) | Type::List(inner) | Type::Map(inner) => walk(inner, ids, defs, seen),
            Type::Fn(f) => {
                f.params.iter().any(|p| walk(p, ids, defs, seen))
                    || f.ret.as_ref().map(|r| walk(r, ids, defs, seen)).unwrap_or(false)
            }
            Type::Struct(id) | Type::Union(id) => {
                let Some(def) = defs.get(*id as usize) else { return false; };
                if def.type_args.iter().any(|a| walk(a, ids, defs, seen)) {
                    return true;
                }
                if seen.contains(id) {
                    return false;
                }
                seen.push(*id);
                if def.fields.iter().any(|(_, ft)| walk(ft, ids, defs, seen)) {
                    return true;
                }
                for v in &def.variants {
                    if v.fields.iter().any(|(_, ft)| walk(ft, ids, defs, seen)) {
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }
    walk(t, ids, defs, &mut Vec::new())
}

/// True when the type is or contains a function type (through lists, maps,
/// nullable, struct fields, or union payloads).
pub fn contains_fn(t: &Type, type_defs: &[TypeDef]) -> bool {
    fn walk(t: &Type, defs: &[TypeDef], seen: &mut Vec<i32>) -> bool {
        match t {
            Type::Fn(_) => true,
            Type::Nullable(inner) | Type::List(inner) | Type::Map(inner) => walk(inner, defs, seen),
            Type::Struct(id) | Type::Union(id) => {
                if let Some(def) = defs.get(*id as usize) {
                    if def.type_args.iter().any(|a| walk(a, defs, seen)) {
                        return true;
                    }
                }
                if seen.contains(id) {
                    return false;
                }
                seen.push(*id);
                if let Some(def) = defs.get(*id as usize) {
                    for (_, ft) in &def.fields {
                        if walk(ft, defs, seen) {
                            return true;
                        }
                    }
                    for v in &def.variants {
                        for (_, ft) in &v.fields {
                            if walk(ft, defs, seen) {
                                return true;
                            }
                        }
                    }
                }
                false
            }
            Type::Json => false,
            _ => false,
        }
    }
    walk(t, type_defs, &mut Vec::new())
}

pub fn is_nullable(t: &Type) -> bool {
    matches!(t, Type::Nullable(_))
}

/// Resolved field types of an interface bound with bound arguments
/// substituted.
pub fn iface_fields(
    env: &mut Env,
    sources: &Sources,
    errors: &mut Vec<Error>,
    bound: &BoundInfo,
) -> Vec<(String, Type)> {
    let (module, fields, pids) = {
        let iface = &env.interfaces[bound.interface];
        (iface.module, iface.fields.clone(), iface.param_ids.clone())
    };
    let map: Vec<(u32, Type)> = pids.iter().copied().zip(bound.args.iter().cloned()).collect();
    fields
        .iter()
        .map(|(n, t)| (n.clone(), subst_type_env(env, sources, errors, module, t, &map, Some(&bound.span))))
        .collect()
}

/// Check whether `ty` satisfies `bound`. `sym` holds the declared bounds of
/// symbolic type parameters currently in scope.
pub fn check_conforms(
    env: &mut Env,
    sources: &Sources,
    errors: &mut Vec<Error>,
    ty: &Type,
    bound: &BoundInfo,
    sym: &std::collections::HashMap<u32, BoundInfo>,
) -> bool {
    if ty.is_error() {
        return true;
    }
    let target_fields = iface_fields(env, sources, errors, bound);
    let a_fields: Option<Vec<(String, Type)>> = match ty {
        Type::Struct(id) => env.type_defs.get(*id as usize).map(|d| d.fields.clone()),
        Type::HttpRequest => env.type_defs.get(HTTP_REQUEST_ID as usize).map(|d| d.fields.clone()),
        Type::HttpResponse => env.type_defs.get(HTTP_RESPONSE_ID as usize).map(|d| d.fields.clone()),
        Type::Param(p) => match sym.get(p) {
            Some(src_bound) => {
                if src_bound.interface == bound.interface && src_bound.args == bound.args {
                    return true;
                }
                let src_fields = iface_fields(env, sources, errors, src_bound);
                Some(src_fields)
            }
            None => None,
        },
        _ => None,
    };
    let Some(af) = a_fields else { return false; };
    for (fname, fty) in &target_fields {
        let Some((_, aty)) = af.iter().find(|(n, _)| n == fname) else { return false; };
        if !fits(aty, fty) {
            return false;
        }
    }
    true
}

pub fn report_bound_failure(
    env: &Env,
    sources: &Sources,
    errors: &mut Vec<Error>,
    ty: &Type,
    bound: &BoundInfo,
    place: &Span,
) {
    let found = env.type_display(ty);
    let needed = env.bound_text(bound);
    errors.push(make_error(
        sources,
        "KRV-E358",
        place,
        &found,
        &needed,
        &[("found", &found), ("needed", &needed)],
    ));
}

/// Register a concrete generic function instance, enforcing the 64-instance
/// limit per generic function declaration.
pub fn add_fn_instance(
    env: &mut Env,
    sources: &Sources,
    errors: &mut Vec<Error>,
    sig_idx: usize,
    args: &[Type],
) -> Option<usize> {
    if args.iter().any(|a| a.is_error()) {
        return None;
    }
    if let Some(i) = env.find_fn_instance(sig_idx, args) {
        return Some(i);
    }
    let count = env.fn_instances.iter().filter(|i| i.sig_idx == sig_idx).count();
    if count >= GENERIC_INSTANCE_LIMIT {
        if env.fn_cap_reported.insert(sig_idx) {
            let name = env.fn_sigs[sig_idx].name.clone();
            let span = env.fn_sigs[sig_idx].name_span.clone();
            errors.push(make_error(
                sources,
                "KRV-E360",
                &span,
                &name,
                "at most 64 distinct instantiations",
                &[("name", &name)],
            ));
        }
        return None;
    }
    env.fn_instances.push(FnInstance { sig_idx, type_args: args.to_vec() });
    Some(env.fn_instances.len() - 1)
}

impl Type {
    pub fn is_error(&self) -> bool {
        matches!(self, Type::Error)
    }
}
