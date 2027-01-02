//! Type, name, effect and test checker for Kriv. Fills AST annotations for codegen.

mod model;
mod context;
mod types;
mod decls;
mod stmts;
mod cond;
mod exprs;
mod calls;
mod needs;

pub use model::*;
pub use context::Uses;
pub use types::{
    contains_fn, contains_param, emit_e103, fits, is_nullable, resolve_type_expr, type_from_id,
    type_id_of,
};
pub use exprs::is_namespace;
pub use needs::analyze_needs;

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostics::make_error;
use crate::loader::Module;

use context::{Checker, RetCtx};
use types::{add_fn_instance, check_conforms, report_bound_failure, subst_type_env, TypeResolver};

fn builtin_def(id: i32, name: &str, kind: TypeKind, fields: Vec<(String, Type)>, variants: Vec<VariantInfo>) -> TypeDef {
    TypeDef {
        id,
        name: name.to_string(),
        kind,
        fields,
        variants,
        base_name: name.to_string(),
        decl_idx: -1,
        type_args: Vec::new(),
        module: 0,
    }
}

fn validate_type_params(sources: &Sources, errors: &mut Vec<Error>, tps: &[TypeParamDecl]) {
    let mut seen: HashSet<String> = HashSet::new();
    for tp in tps {
        if is_reserved_name(&tp.name, true) {
            errors.push(make_error(
                sources,
                "KRV-E107",
                &tp.name_span,
                &tp.name,
                "other name",
                &[("name", &tp.name)],
            ));
            continue;
        }
        if !seen.insert(tp.name.clone()) {
            errors.push(make_error(
                sources,
                "KRV-E108",
                &tp.name_span,
                &tp.name,
                "other name",
                &[("name", &tp.name)],
            ));
        }
    }
}

pub fn check_all(sources: &Sources, modules: &mut [Module]) -> CheckOutput {
    let mut errors: Vec<Error> = Vec::new();
    let mut type_defs: Vec<TypeDef> = Vec::new();
    // Reserve ids 0..3.
    type_defs.push(builtin_def(0, "", TypeKind::Struct, Vec::new(), Vec::new()));
    let json = Type::Json;
    let mut json_variants = vec![
        VariantInfo { name: "Null".into(), payload: 0, fields: vec![] },
        VariantInfo { name: "Bool".into(), payload: 1, fields: vec![("0".into(), Type::Bool)] },
        VariantInfo { name: "Int".into(), payload: 1, fields: vec![("0".into(), Type::Int)] },
    ];
    if crate::v1::enabled() {
        json_variants.push(VariantInfo {
            name: "Float".into(),
            payload: 1,
            fields: vec![("0".into(), Type::Float)],
        });
    }
    json_variants.push(VariantInfo { name: "Str".into(), payload: 1, fields: vec![("0".into(), Type::String)] });
    json_variants.push(VariantInfo { name: "Arr".into(), payload: 1, fields: vec![("0".into(), Type::List(Box::new(json.clone())))] });
    json_variants.push(VariantInfo { name: "Obj".into(), payload: 1, fields: vec![("0".into(), Type::Map(Box::new(json)))] });
    type_defs.push(builtin_def(
        JSON_TYPE_ID,
        "Json",
        TypeKind::Union,
        Vec::new(),
        json_variants,
    ));
    type_defs.push(builtin_def(
        HTTP_REQUEST_ID,
        "HttpRequest",
        TypeKind::Struct,
        vec![
            ("method".into(), Type::String),
            ("url".into(), Type::String),
            ("headers".into(), Type::Map(Box::new(Type::String))),
            ("body".into(), Type::Nullable(Box::new(Type::String))),
        ],
        Vec::new(),
    ));
    type_defs.push(builtin_def(
        HTTP_RESPONSE_ID,
        "HttpResponse",
        TypeKind::Struct,
        vec![("status".into(), Type::Int), ("body".into(), Type::String)],
        Vec::new(),
    ));

    let mut infos: Vec<ModuleInfo> = (0..modules.len()).map(|_| ModuleInfo::default()).collect();
    for (mi, module) in modules.iter().enumerate() {
        infos[mi].file = module.file;
    }
    let mut env = Env {
        infos,
        type_defs,
        generic_types: Vec::new(),
        aliases: Vec::new(),
        interfaces: Vec::new(),
        fn_sigs: Vec::new(),
        fn_instances: Vec::new(),
        fn_templates: HashMap::new(),
        fn_cap_reported: HashSet::new(),
        param_names: HashMap::new(),
        next_param_id: 1,
        result_idx: None,
    };
    if crate::v1::enabled() {
        let t_id = env.new_param("T");
        let e_id = env.new_param("E");
        let idx = env.generic_types.len();
        env.generic_types.push(GenericTypeDecl {
            module: 0,
            name: "Result".to_string(),
            name_span: Span::default(),
            span: Span::default(),
            params: vec!["T".to_string(), "E".to_string()],
            param_ids: vec![t_id, e_id],
            kind: TypeDeclKind::Union(Vec::new()),
            template_fields: Vec::new(),
            template_variants: vec![
                VariantInfo { name: "Ok".to_string(), payload: 1, fields: vec![("0".to_string(), Type::Param(t_id))] },
                VariantInfo { name: "Err".to_string(), payload: 1, fields: vec![("0".to_string(), Type::Param(e_id))] },
            ],
            instances: Vec::new(),
            concrete_count: 0,
            validated: true,
            validating: false,
            cap_reported: false,
        });
        env.result_idx = Some(idx);
    }
    let mut type_order: Vec<(usize, usize, i32)> = Vec::new(); // module, item index, type id
    let mut generic_raw: Vec<(usize, usize, usize)> = Vec::new();
    let mut alias_raw: Vec<(usize, usize, usize)> = Vec::new();
    let mut interface_raw: Vec<(usize, usize, usize)> = Vec::new();
    let mut fn_type_raw: Vec<(usize, usize, usize)> = Vec::new(); // module, item index, fn sig index
    let mut next_type_id = FIRST_USER_TYPE_ID;

    // Phase 1: collect top-level names and assign ids.
    for (mi, module) in modules.iter().enumerate() {
        for (ii, item) in module.program.items.iter().enumerate() {
            match item {
                Item::Type(td) => {
                    let span = td.name_span.clone();
                    if is_reserved_name(&td.name, true) {
                        errors.push(make_error(
                            sources,
                            "KRV-E107",
                            &span,
                            &td.name,
                            "other name",
                            &[("name", &td.name)],
                        ));
                        continue;
                    }
                    if env.infos[mi].top.contains_key(&td.name) {
                        errors.push(make_error(
                            sources,
                            "KRV-E102",
                            &span,
                            &td.name,
                            "unique name",
                            &[("name", &td.name)],
                        ));
                        continue;
                    }
                    if !td.type_params.is_empty() {
                        validate_type_params(sources, &mut errors, &td.type_params);
                    }
                    match &td.kind {
                        TypeDeclKind::Alias(_) => {
                            let mut params = Vec::new();
                            let mut pids = Vec::new();
                            for tp in &td.type_params {
                                params.push(tp.name.clone());
                                pids.push(env.new_param(&tp.name));
                            }
                            let idx = env.aliases.len();
                            env.aliases.push(AliasDecl {
                                module: mi,
                                name: td.name.clone(),
                                name_span: td.name_span.clone(),
                                span: td.span.clone(),
                                params,
                                param_ids: pids,
                                target: match &td.kind {
                                    TypeDeclKind::Alias(te) => te.clone(),
                                    _ => TypeExpr { kind: TypeExprKind::Error, span: td.span.clone() },
                                },
                                resolved: None,
                                validated: false,
                                cyclic: false,
                            });
                            env.infos[mi].top.insert(td.name.clone(), TopItem::Alias(idx));
                            alias_raw.push((mi, ii, idx));
                        }
                        TypeDeclKind::Struct(_) | TypeDeclKind::Union(_) if !td.type_params.is_empty() => {
                            let mut params = Vec::new();
                            let mut pids = Vec::new();
                            for tp in &td.type_params {
                                params.push(tp.name.clone());
                                pids.push(env.new_param(&tp.name));
                            }
                            let idx = env.generic_types.len();
                            env.generic_types.push(GenericTypeDecl {
                                module: mi,
                                name: td.name.clone(),
                                name_span: td.name_span.clone(),
                                span: td.span.clone(),
                                params,
                                param_ids: pids,
                                kind: td.kind.clone(),
                                template_fields: Vec::new(),
                                template_variants: Vec::new(),
                                instances: Vec::new(),
                                concrete_count: 0,
                                validated: false,
                                validating: false,
                                cap_reported: false,
                            });
                            env.infos[mi].top.insert(td.name.clone(), TopItem::GenericType(idx));
                            generic_raw.push((mi, ii, idx));
                        }
                        _ => {
                            let kind = match td.kind {
                                TypeDeclKind::Struct(_) => TypeKind::Struct,
                                TypeDeclKind::Union(_) => TypeKind::Union,
                                TypeDeclKind::Alias(_) => TypeKind::Struct,
                            };
                            let id = next_type_id;
                            next_type_id += 1;
                            env.type_defs.push(TypeDef {
                                id,
                                name: td.name.clone(),
                                kind,
                                fields: Vec::new(),
                                variants: Vec::new(),
                                base_name: td.name.clone(),
                                decl_idx: -1,
                                type_args: Vec::new(),
                                module: mi,
                            });
                            env.infos[mi].top.insert(td.name.clone(), TopItem::Type(id));
                            type_order.push((mi, ii, id));
                        }
                    }
                }
                Item::Interface(id) => {
                    let span = id.name_span.clone();
                    if is_reserved_name(&id.name, true) {
                        errors.push(make_error(
                            sources,
                            "KRV-E107",
                            &span,
                            &id.name,
                            "other name",
                            &[("name", &id.name)],
                        ));
                        continue;
                    }
                    if env.infos[mi].top.contains_key(&id.name) {
                        errors.push(make_error(
                            sources,
                            "KRV-E102",
                            &span,
                            &id.name,
                            "unique name",
                            &[("name", &id.name)],
                        ));
                        continue;
                    }
                    if !id.type_params.is_empty() {
                        validate_type_params(sources, &mut errors, &id.type_params);
                    }
                    let mut params = Vec::new();
                    let mut pids = Vec::new();
                    for tp in &id.type_params {
                        params.push(tp.name.clone());
                        pids.push(env.new_param(&tp.name));
                    }
                    let idx = env.interfaces.len();
                    env.interfaces.push(InterfaceDeclInfo {
                        module: mi,
                        name: id.name.clone(),
                        name_span: id.name_span.clone(),
                        span: id.span.clone(),
                        params,
                        param_ids: pids,
                        fields_raw: id.fields.clone(),
                        fields: Vec::new(),
                        validated: false,
                    });
                    env.infos[mi].top.insert(id.name.clone(), TopItem::Interface(idx));
                    interface_raw.push((mi, ii, idx));
                }
                Item::Fn(fd) => {
                    let span = fd.name_span.clone();
                    if is_reserved_name(&fd.name, false) {
                        errors.push(make_error(
                            sources,
                            "KRV-E107",
                            &span,
                            &fd.name,
                            "other name",
                            &[("name", &fd.name)],
                        ));
                        continue;
                    }
                    if env.infos[mi].top.contains_key(&fd.name) {
                        errors.push(make_error(
                            sources,
                            "KRV-E102",
                            &span,
                            &fd.name,
                            "unique name",
                            &[("name", &fd.name)],
                        ));
                        continue;
                    }
                    if !fd.type_params.is_empty() {
                        validate_type_params(sources, &mut errors, &fd.type_params);
                    }
                    let mut type_params = Vec::new();
                    for tp in &fd.type_params {
                        let id = env.new_param(&tp.name);
                        type_params.push(GenericParam {
                            name: tp.name.clone(),
                            name_span: tp.name_span.clone(),
                            id,
                            bound: None,
                        });
                    }
                    let sig_idx = env.fn_sigs.len();
                    env.fn_sigs.push(FnSig {
                        module: mi,
                        name: fd.name.clone(),
                        name_span: fd.name_span.clone(),
                        params: Vec::new(),
                        ret: None,
                        needs: None,
                        span: fd.span.clone(),
                        body_lbrace: fd.body.lbrace.clone(),
                        has_body: true,
                        type_params,
                    });
                    env.infos[mi].top.insert(fd.name.clone(), TopItem::Fn(sig_idx));
                    env.infos[mi].fn_names.insert(fd.name.clone(), sig_idx);
                    env.infos[mi].fn_order.push(sig_idx);
                    fn_type_raw.push((mi, ii, sig_idx));
                }
                Item::Test(td) => {
                    if env.infos[mi].tests.iter().any(|t| t.name == td.name) {
                        errors.push(make_error(
                            sources,
                            "KRV-E404",
                            &td.name_span,
                            &format!("\"{}\"", td.name),
                            "unique name",
                            &[("name", &td.name)],
                        ));
                    }
                    env.infos[mi].tests.push(TestInfo {
                        name: td.name.clone(),
                        span: td.span.clone(),
                        body_lbrace: td.body.lbrace.clone(),
                    });
                }
                Item::Import(_) => {}
            }
        }
    }

    // Phase 1b: imports.
    let mut import_item_idx = vec![Vec::new(); modules.len()];
    for (mi, module) in modules.iter().enumerate() {
        let resolved = &module.resolved_imports;
        for (ii, item) in module.program.items.iter().enumerate() {
            if let Item::Import(imp) = item {
                let target = resolved.get(ii).and_then(|r| *r);
                let mut names = Vec::new();
                let mut name_spans = Vec::new();
                let mut seen: HashSet<String> = HashSet::new();
                if let Some(target) = target {
                    for n in &imp.names {
                        let name = n.name.clone();
                        if is_reserved_name(&name, true) {
                            errors.push(make_error(
                                sources,
                                "KRV-E107",
                                &n.span,
                                &name,
                                "other name",
                                &[("name", &name)],
                            ));
                            continue;
                        }
                        if seen.contains(&name) || env.infos[mi].top.contains_key(&name) {
                            errors.push(make_error(
                                sources,
                                "KRV-E108",
                                &n.span,
                                &name,
                                "other name",
                                &[("name", &name)],
                            ));
                            continue;
                        }
                        if !env.infos[target].top.contains_key(&name) {
                            errors.push(make_error(
                                sources,
                                "KRV-E105",
                                &n.span,
                                &name,
                                "name declared in that module",
                                &[("name", &name), ("path", &imp.path)],
                            ));
                            continue;
                        }
                        seen.insert(name.clone());
                        names.push(name.clone());
                        name_spans.push(n.span.clone());
                        let item = env.infos[target].top.get(&name).cloned().unwrap();
                        env.infos[mi].import_scope.insert(name, (target, item));
                    }
                }
                let info = ImportInfo {
                    module: target.unwrap_or(usize::MAX),
                    path: imp.path.clone(),
                    path_raw: imp.path_raw.clone(),
                    span: imp.span.clone(),
                    names: imp.names.iter().map(|n| n.name.clone()).collect(),
                    name_spans: imp.names.iter().map(|n| n.span.clone()).collect(),
                };
                env.infos[mi].imports.push(info);
                import_item_idx[mi].push((ii, env.infos[mi].imports.len() - 1));
                let _ = (names, name_spans);
            }
        }
    }

    // Phase 2: resolve non-generic type declarations.
    for (mi, ii, tid) in type_order.clone() {
        let decl = match &modules[mi].program.items[ii] {
            Item::Type(td) => td.clone(),
            _ => continue,
        };
        let kind = env.type_defs[tid as usize].kind;
        let mut fields = Vec::new();
        let mut variants = Vec::new();
        match &decl.kind {
            TypeDeclKind::Struct(fs) => {
                let mut seen: HashSet<String> = HashSet::new();
                for f in fs {
                    if !seen.insert(f.name.clone()) {
                        errors.push(make_error(
                            sources,
                            "KRV-E113",
                            &f.name_span,
                            &f.name,
                            "unique field names",
                            &[("field", &f.name), ("type", &decl.name)],
                        ));
                        continue;
                    }
                    let ty = resolve_type_expr(sources, &mut env, &mut errors, mi, &[], &f.ty);
                    fields.push((f.name.clone(), ty));
                }
            }
            TypeDeclKind::Union(vs) => {
                let mut seen: HashSet<String> = HashSet::new();
                for v in vs {
                    if !seen.insert(v.name.clone()) {
                        errors.push(make_error(
                            sources,
                            "KRV-E114",
                            &v.name_span,
                            &v.name,
                            "unique variant names",
                            &[("variant", &v.name), ("type", &decl.name)],
                        ));
                        continue;
                    }
                    let (payload, vfields) = match &v.payload {
                        PayloadDecl::Unit => (0u8, Vec::new()),
                        PayloadDecl::Tuple(tys) => {
                            let mut out = Vec::new();
                            for (i, t) in tys.iter().enumerate() {
                                out.push((i.to_string(), resolve_type_expr(sources, &mut env, &mut errors, mi, &[], t)));
                            }
                            (1u8, out)
                        }
                        PayloadDecl::Named(fs) => {
                            let mut fseen: HashSet<String> = HashSet::new();
                            let mut out = Vec::new();
                            for f in fs {
                                if !fseen.insert(f.name.clone()) {
                                    errors.push(make_error(
                                        sources,
                                        "KRV-E113",
                                        &f.name_span,
                                        &f.name,
                                        "unique field names",
                                        &[("field", &f.name), ("type", &decl.name)],
                                    ));
                                    continue;
                                }
                                out.push((f.name.clone(), resolve_type_expr(sources, &mut env, &mut errors, mi, &[], &f.ty)));
                            }
                            (2u8, out)
                        }
                    };
                    variants.push(VariantInfo { name: v.name.clone(), payload, fields: vfields });
                }
            }
            TypeDeclKind::Alias(_) => {}
        }
        let def = &mut env.type_defs[tid as usize];
        def.kind = kind;
        def.fields = fields;
        def.variants = variants;
    }

    // Phase 2a: validate interfaces, aliases, and generic type templates.
    for &(_, _, idx) in &interface_raw {
        let module = env.interfaces[idx].module;
        let mut r = TypeResolver {
            sources,
            errors: &mut errors,
            env: &mut env,
            module,
            scope: Vec::new(),
            alias_stack: Vec::new(),
            cap_place: None,
        };
        r.ensure_interface(idx);
    }
    for &(_, _, idx) in &alias_raw {
        let module = env.aliases[idx].module;
        let mut r = TypeResolver {
            sources,
            errors: &mut errors,
            env: &mut env,
            module,
            scope: Vec::new(),
            alias_stack: Vec::new(),
            cap_place: None,
        };
        r.ensure_alias(idx);
    }
    for &(_, _, idx) in &generic_raw {
        let module = env.generic_types[idx].module;
        let mut r = TypeResolver {
            sources,
            errors: &mut errors,
            env: &mut env,
            module,
            scope: Vec::new(),
            alias_stack: Vec::new(),
            cap_place: None,
        };
        r.ensure_type_template(idx);
    }

    // Phase 2b: resolve function signatures.
    for (mi, ii, sig_idx) in fn_type_raw.clone() {
        let decl = match &modules[mi].program.items[ii] {
            Item::Fn(fd) => fd.clone(),
            _ => continue,
        };
        let sig_params = env.fn_sigs[sig_idx].type_params.clone();
        let mut scope: Vec<(String, Type)> = Vec::new();
        for tp in &sig_params {
            scope.push((tp.name.clone(), Type::Param(tp.id)));
        }
        let mut bounds: Vec<Option<BoundInfo>> = vec![None; sig_params.len()];
        {
            let mut r = TypeResolver {
                sources,
                errors: &mut errors,
                env: &mut env,
                module: mi,
                scope: scope.clone(),
                alias_stack: Vec::new(),
                cap_place: None,
            };
            for (ti, _tp) in sig_params.iter().enumerate() {
                let raw = decl.type_params.get(ti).and_then(|t| t.bound.clone());
                if let Some(bd) = raw {
                    bounds[ti] = r.resolve_bound(&bd);
                }
            }
        }
        let mut r = TypeResolver {
            sources,
            errors: &mut errors,
            env: &mut env,
            module: mi,
            scope,
            alias_stack: Vec::new(),
            cap_place: None,
        };
        let params: Vec<(String, Type)> = decl
            .params
            .iter()
            .map(|p| (p.name.clone(), r.resolve(&p.ty)))
            .collect();
        let ret = decl.ret.as_ref().map(|t| r.resolve(t));
        let needs = decl.needs.as_ref().map(|n| NeedsInfo {
            caps: n.caps.iter().map(|c| (c.name.clone(), c.span.clone())).collect(),
            span: n.span.clone(),
        });
        if decl.name == "main"
            && (!decl.type_params.is_empty() || !decl.params.is_empty() || decl.ret.is_some())
        {
            let found = if crate::v1::enabled() { "main header" } else { "main" };
            errors.push(make_error(sources, "KRV-E331", &decl.name_span, found, "fn main()", &[]));
        }
        let sig = &mut env.fn_sigs[sig_idx];
        sig.params = params;
        sig.ret = ret;
        sig.needs = needs;
        sig.span = decl.span.clone();
        sig.body_lbrace = decl.body.lbrace.clone();
        sig.name_span = decl.name_span.clone();
        for (ti, b) in bounds.into_iter().enumerate() {
            if let Some(tp) = sig.type_params.get_mut(ti) {
                tp.bound = b;
            }
        }
    }

    // Assign binding ids and check bodies.
    let mut next_binding: u32 = 1;
    let mut uses = Uses::default();
    let lambda_captures;
    let captured_bindings;
    {
        let mut body = Checker {
            sources,
            env: &mut env,
            errors: &mut errors,
            scopes: Vec::new(),
            narrow: HashMap::new(),
            next_binding: &mut next_binding,
            module: 0,
            ret: RetCtx::Fn(None),
            in_test: false,
            test_depth: 0,
            in_loop: 0,
            direct_caps: Vec::new(),
            fn_calls: Vec::new(),
            uses: &mut uses,
            current_test: None,
            lambdas: Vec::new(),
            binding_owner: HashMap::new(),
            lambda_captures: HashMap::new(),
            captured_bindings: HashSet::new(),
            type_scope: Vec::new(),
            current_bounds: HashMap::new(),
            current_generic_sig: None,
        };

        for (mi, module) in modules.iter_mut().enumerate() {
            let items_len = module.program.items.len();
            for ii in 0..items_len {
                let sig_idx = {
                    let mut found = None;
                    for (m2, i2, s2) in &fn_type_raw {
                        if *m2 == mi && *i2 == ii {
                            found = Some(*s2);
                            break;
                        }
                    }
                    found
                };
                if let Some(sig_idx) = sig_idx {
                    if let Item::Fn(fd) = &mut module.program.items[ii] {
                        body.module = mi;
                        body.check_fn(fd, sig_idx);
                    }
                }
            }
            let mut test_idx = 0usize;
            for item in module.program.items.iter_mut() {
                if let Item::Test(td) = item {
                    body.module = mi;
                    body.check_test(td, test_idx);
                    test_idx += 1;
                }
            }
        }
        lambda_captures = std::mem::take(&mut body.lambda_captures);
        captured_bindings = std::mem::take(&mut body.captured_bindings);
    }

    // Close concrete function instance templates (transitive closure).
    let mut i = 0usize;
    while i < env.fn_instances.len() {
        let inst = env.fn_instances[i].clone();
        let sig = env.fn_sigs[inst.sig_idx].clone();
        let map: Vec<(u32, Type)> = sig
            .type_params
            .iter()
            .map(|p| p.id)
            .zip(inst.type_args.iter().cloned())
            .collect();
        let templates = env.fn_templates.get(&inst.sig_idx).cloned().unwrap_or_default();
        for t in templates {
            let new_args: Vec<Type> = t
                .type_args
                .iter()
                .map(|a| subst_type_env(&mut env, sources, &mut errors, sig.module, a, &map, Some(&t.place)))
                .collect();
            if new_args.iter().any(|a| a.is_error()) {
                continue;
            }
            if new_args.iter().any(|a| contains_param(a, &env.type_defs)) {
                continue;
            }
            let is_new = env.find_fn_instance(t.callee_sig, &new_args).is_none();
            if add_fn_instance(&mut env, sources, &mut errors, t.callee_sig, &new_args).is_none() {
                continue;
            }
            if is_new {
                let csig = env.fn_sigs[t.callee_sig].clone();
                let cmap: Vec<(u32, Type)> = csig
                    .type_params
                    .iter()
                    .map(|p| p.id)
                    .zip(new_args.iter().cloned())
                    .collect();
                let empty_sym: HashMap<u32, BoundInfo> = HashMap::new();
                for (ti, tp) in csig.type_params.iter().enumerate() {
                    let Some(bound) = &tp.bound else { continue };
                    let bargs: Vec<Type> = bound
                        .args
                        .iter()
                        .map(|a| subst_type_env(&mut env, sources, &mut errors, csig.module, a, &cmap, Some(&t.place)))
                        .collect();
                    let bound2 = BoundInfo {
                        interface: bound.interface,
                        interface_span: bound.interface_span.clone(),
                        args: bargs,
                        span: bound.span.clone(),
                    };
                    let actual = new_args.get(ti).cloned().unwrap_or(Type::Error);
                    if actual.is_error() {
                        continue;
                    }
                    if !check_conforms(&mut env, sources, &mut errors, &actual, &bound2, &empty_sym) {
                        report_bound_failure(&env, sources, &mut errors, &actual, &bound2, &t.place);
                    }
                }
            }
        }
        i += 1;
    }

    analyze_needs(sources, modules, &env.fn_sigs, &uses, &mut errors);

    CheckOutput {
        errors,
        type_defs: env.type_defs,
        fn_sigs: env.fn_sigs,
        infos: env.infos,
        fn_instances: env.fn_instances,
        lambda_captures,
        captured_bindings,
    }
}

pub fn is_reserved_name(name: &str, type_decl: bool) -> bool {
    let builtin = matches!(
        name,
        "Int" | "Bool" | "String" | "Null" | "Json" | "HttpRequest" | "HttpResponse" | "Tcp" | "Map"
    ) || (crate::v1::enabled() && matches!(name, "Float" | "Result"));
    if builtin {
        return true;
    }
    if matches!(name, "min" | "max" | "console" | "fs" | "http" | "json" | "net" | "random" | "str" | "time" | "fake")
        || (crate::v1::enabled() && name == "math")
    {
        return true;
    }
    if type_decl && name == "main" {
        return true;
    }
    false
}
