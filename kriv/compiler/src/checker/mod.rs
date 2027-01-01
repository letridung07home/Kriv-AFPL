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
pub use types::{contains_fn, emit_e103, fits, is_nullable, resolve_type_expr, type_from_id, type_id_of};
pub use exprs::is_namespace;
pub use needs::analyze_needs;

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostics::make_error;
use crate::loader::Module;

use context::{Checker, RetCtx};

pub fn check_all(sources: &Sources, modules: &mut [Module]) -> CheckOutput {
    let mut errors: Vec<Error> = Vec::new();
    let mut type_defs: Vec<TypeDef> = Vec::new();
    // Reserve ids 0..3.
    type_defs.push(TypeDef {
        id: 0,
        name: String::new(),
        kind: TypeKind::Struct,
        fields: Vec::new(),
        variants: Vec::new(),
    });
    let json = Type::Json;
    type_defs.push(TypeDef {
        id: JSON_TYPE_ID,
        name: "Json".to_string(),
        kind: TypeKind::Union,
        fields: Vec::new(),
        variants: vec![
            VariantInfo { name: "Null".into(), payload: 0, fields: vec![] },
            VariantInfo { name: "Bool".into(), payload: 1, fields: vec![("0".into(), Type::Bool)] },
            VariantInfo { name: "Int".into(), payload: 1, fields: vec![("0".into(), Type::Int)] },
            VariantInfo { name: "Str".into(), payload: 1, fields: vec![("0".into(), Type::String)] },
            VariantInfo { name: "Arr".into(), payload: 1, fields: vec![("0".into(), Type::List(Box::new(json.clone())))] },
            VariantInfo { name: "Obj".into(), payload: 1, fields: vec![("0".into(), Type::Map(Box::new(json)))] },
        ],
    });
    type_defs.push(TypeDef {
        id: HTTP_REQUEST_ID,
        name: "HttpRequest".to_string(),
        kind: TypeKind::Struct,
        fields: vec![
            ("method".into(), Type::String),
            ("url".into(), Type::String),
            ("headers".into(), Type::Map(Box::new(Type::String))),
            ("body".into(), Type::Nullable(Box::new(Type::String))),
        ],
        variants: Vec::new(),
    });
    type_defs.push(TypeDef {
        id: HTTP_RESPONSE_ID,
        name: "HttpResponse".to_string(),
        kind: TypeKind::Struct,
        fields: vec![("status".into(), Type::Int), ("body".into(), Type::String)],
        variants: Vec::new(),
    });

    let mut infos: Vec<ModuleInfo> = (0..modules.len()).map(|_| ModuleInfo::default()).collect();
    let mut fn_sigs: Vec<FnSig> = Vec::new();
    let mut type_order: Vec<(usize, usize, i32)> = Vec::new(); // module, item index, type id
    let mut fn_type_raw: Vec<(usize, usize, usize)> = Vec::new(); // module, item index, fn sig index
    let mut next_type_id = FIRST_USER_TYPE_ID;

    // Phase 1: collect top-level names and assign ids.
    for (mi, module) in modules.iter().enumerate() {
        for (ii, item) in module.program.items.iter().enumerate() {
            match item {
                Item::Type(td) => {
                    let file = module.file;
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
                    if infos[mi].top.contains_key(&td.name) {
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
                    let kind = match td.kind {
                        TypeDeclKind::Struct(_) => TypeKind::Struct,
                        TypeDeclKind::Union(_) => TypeKind::Union,
                    };
                    let id = next_type_id;
                    next_type_id += 1;
                    type_defs.push(TypeDef {
                        id,
                        name: td.name.clone(),
                        kind,
                        fields: Vec::new(),
                        variants: Vec::new(),
                    });
                    infos[mi].top.insert(td.name.clone(), TopItem::Type(id));
                    type_order.push((mi, ii, id));
                    let _ = file;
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
                    if infos[mi].top.contains_key(&fd.name) {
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
                    let sig_idx = fn_sigs.len();
                    fn_sigs.push(FnSig {
                        module: mi,
                        name: fd.name.clone(),
                        params: Vec::new(),
                        ret: None,
                        needs: None,
                        span: fd.span.clone(),
                        body_lbrace: fd.body.lbrace.clone(),
                        has_body: true,
                    });
                    infos[mi].top.insert(fd.name.clone(), TopItem::Fn(sig_idx));
                    infos[mi].fn_names.insert(fd.name.clone(), sig_idx);
                    infos[mi].fn_order.push(sig_idx);
                    fn_type_raw.push((mi, ii, sig_idx));
                }
                Item::Test(td) => {
                    if infos[mi].tests.iter().any(|t| t.name == td.name) {
                        errors.push(make_error(
                            sources,
                            "KRV-E404",
                            &td.name_span,
                            &format!("\"{}\"", td.name),
                            "unique name",
                            &[("name", &td.name)],
                        ));
                    }
                    infos[mi].tests.push(TestInfo {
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
    let mut import_item_idx = vec![Vec::new(); modules.len()]; // module -> import infos parallel to items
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
                        if seen.contains(&name) || infos[mi].top.contains_key(&name) {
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
                        if !infos[target].top.contains_key(&name) {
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
                        let item = infos[target].top.get(&name).cloned().unwrap();
                        infos[mi].import_scope.insert(name, (target, item));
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
                infos[mi].imports.push(info);
                import_item_idx[mi].push((ii, infos[mi].imports.len() - 1));
                let _ = (names, name_spans);
            }
        }
    }

    // Phase 2: resolve type declarations.
    for (mi, ii, tid) in type_order.clone() {
        let decl = match &modules[mi].program.items[ii] {
            Item::Type(td) => td.clone(),
            _ => continue,
        };
        let mut def = TypeDef {
            id: tid,
            name: decl.name.clone(),
            kind: type_defs[tid as usize].kind,
            fields: Vec::new(),
            variants: Vec::new(),
        };
        match &decl.kind {
            TypeDeclKind::Struct(fields) => {
                let mut seen: HashSet<String> = HashSet::new();
                for f in fields {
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
                    let ty = resolve_type_expr(sources, &infos, &type_defs, &mut errors, mi, &f.ty);
                    def.fields.push((f.name.clone(), ty));
                }
            }
            TypeDeclKind::Union(variants) => {
                let mut seen: HashSet<String> = HashSet::new();
                for v in variants {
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
                    let (payload, fields) = match &v.payload {
                        PayloadDecl::Unit => (0u8, Vec::new()),
                        PayloadDecl::Tuple(tys) => {
                            let mut out = Vec::new();
                            for (i, t) in tys.iter().enumerate() {
                                out.push((i.to_string(), resolve_type_expr(sources, &infos, &type_defs, &mut errors, mi, t)));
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
                                out.push((f.name.clone(), resolve_type_expr(sources, &infos, &type_defs, &mut errors, mi, &f.ty)));
                            }
                            (2u8, out)
                        }
                    };
                    def.variants.push(VariantInfo { name: v.name.clone(), payload, fields });
                }
            }
        }
        type_defs[tid as usize] = def;
    }

    // Phase 2b: resolve function signatures.
    for (mi, ii, sig_idx) in fn_type_raw.clone() {
        let decl = match &modules[mi].program.items[ii] {
            Item::Fn(fd) => fd.clone(),
            _ => continue,
        };
        let params: Vec<(String, Type)> = decl.params.iter().map(|p| (p.name.clone(), resolve_type_expr(sources, &infos, &type_defs, &mut errors, mi, &p.ty))).collect();
        let ret = decl.ret.as_ref().map(|t| resolve_type_expr(sources, &infos, &type_defs, &mut errors, mi, t));
        let needs = decl.needs.as_ref().map(|n| NeedsInfo {
            caps: n.caps.iter().map(|c| (c.name.clone(), c.span.clone())).collect(),
            span: n.span.clone(),
        });
        if decl.name == "main" && (!decl.params.is_empty() || decl.ret.is_some()) {
            errors.push(make_error(
                sources,
                "KRV-E331",
                &decl.name_span,
                "main",
                "fn main()",
                &[],
            ));
        }
        fn_sigs[sig_idx].params = params;
        fn_sigs[sig_idx].ret = ret;
        fn_sigs[sig_idx].needs = needs;
        fn_sigs[sig_idx].span = decl.span.clone();
        fn_sigs[sig_idx].body_lbrace = decl.body.lbrace.clone();
    }

    // Assign binding ids and check bodies.
    let mut next_binding: u32 = 1;
    let mut uses = Uses::default();
    let mut body = Checker {
        sources,
        infos: &infos,
        type_defs: &type_defs,
        fn_sigs: &fn_sigs,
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
    let lambda_captures = std::mem::take(&mut body.lambda_captures);
    let captured_bindings = std::mem::take(&mut body.captured_bindings);
    drop(body);
    analyze_needs(sources, modules, &fn_sigs, &uses, &mut errors);

    CheckOutput { errors, type_defs, fn_sigs, infos, lambda_captures, captured_bindings }
}

pub fn is_reserved_name(name: &str, type_decl: bool) -> bool {
    let builtin = matches!(
        name,
        "Int" | "Bool" | "String" | "Null" | "Json" | "HttpRequest" | "HttpResponse" | "Tcp" | "Map"
    );
    if builtin {
        return true;
    }
    if matches!(name, "min" | "max" | "console" | "fs" | "http" | "json" | "net" | "random" | "str" | "time" | "fake") {
        return true;
    }
    if type_decl && name == "main" {
        return true;
    }
    false
}
