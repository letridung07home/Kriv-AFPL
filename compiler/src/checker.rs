//! Type, name, effect and test checker for Kriv. Fills AST annotations for codegen.

use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use crate::loader::Module;

pub const JSON_TYPE_ID: i32 = 1;
pub const HTTP_REQUEST_ID: i32 = 2;
pub const HTTP_RESPONSE_ID: i32 = 3;
pub const FIRST_USER_TYPE_ID: i32 = 4;
pub const CAPS: [&str; 6] = ["console", "fs", "http", "net", "random", "time"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TypeKind {
    Struct,
    Union,
}

#[derive(Clone, Debug)]
pub struct TypeDef {
    pub id: i32,
    pub name: String,
    pub kind: TypeKind,
    pub fields: Vec<(String, Type)>,
    pub variants: Vec<VariantInfo>,
}

#[derive(Clone, Debug)]
pub struct VariantInfo {
    pub name: String,
    pub payload: u8, // 0 unit, 1 tuple, 2 named
    pub fields: Vec<(String, Type)>,
}

impl TypeDef {
    pub fn variant(&self, name: &str) -> Option<(usize, &VariantInfo)> {
        self.variants.iter().enumerate().find(|(_, v)| v.name == name)
    }
}

#[derive(Clone, Debug)]
pub enum TopItem {
    Fn(usize), // index into fn_sigs
    Type(i32),
}

#[derive(Clone, Debug)]
pub struct ImportInfo {
    pub module: usize,
    pub path: String,
    pub path_raw: String,
    pub span: Span,
    pub names: Vec<String>,
    pub name_spans: Vec<Span>,
}

#[derive(Clone, Debug)]
pub struct NeedsInfo {
    pub caps: Vec<(String, Span)>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct FnSig {
    pub module: usize,
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub ret: Option<Type>,
    pub needs: Option<NeedsInfo>,
    pub span: Span,
    pub body_lbrace: Span,
    pub has_body: bool,
}

#[derive(Clone, Debug)]
pub struct TestInfo {
    pub name: String,
    pub span: Span,
    pub body_lbrace: Span,
}

#[derive(Clone, Debug, Default)]
pub struct ModuleInfo {
    pub top: HashMap<String, TopItem>,
    pub import_scope: HashMap<String, (usize, TopItem)>,
    pub imports: Vec<ImportInfo>,
    pub tests: Vec<TestInfo>,
    pub fn_names: HashMap<String, usize>, // fn name -> fn_sigs index
    pub fn_order: Vec<usize>,             // fn_sigs indices in source order
}

#[derive(Clone, Debug)]
pub struct DirectCap {
    pub cap: String,
    pub callee: String,
    pub span: Span,
}

#[derive(Clone, Debug, Default)]
pub struct TestUses {
    pub module: usize,
    pub index: usize,
    pub name: String,
    pub span: Span,
    pub direct: Vec<DirectCap>,
    pub calls: Vec<(usize, String)>,
}

pub struct CheckOutput {
    pub errors: Vec<Error>,
    pub type_defs: Vec<TypeDef>,
    pub fn_sigs: Vec<FnSig>,
    pub infos: Vec<ModuleInfo>,
}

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
    analyze_needs(sources, modules, &fn_sigs, &uses, &mut errors);

    CheckOutput { errors, type_defs, fn_sigs, infos }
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

struct TypeResolver<'a> {
    sources: &'a Sources,
    infos: &'a [ModuleInfo],
    type_defs: &'a [TypeDef],
    errors: &'a mut Vec<Error>,
    module: usize,
}

impl<'a> TypeResolver<'a> {
    fn resolve(&mut self, te: &TypeExpr) -> Type {
        match &te.kind {
            TypeExprKind::Error => Type::Error,
            TypeExprKind::Named(name) => self.resolve_named(name, &te.span),
            TypeExprKind::List(inner) => Type::List(Box::new(self.resolve(inner))),
            TypeExprKind::Map(args) => {
                if args.len() != 1 {
                    let found = self.sources.slice(&te.span);
                    let err = make_error(
                        self.sources,
                        "KRV-E112",
                        &te.span,
                        &found,
                        "`Map<V>`",
                        &[("type", "Map"), ("n", "1")],
                    );
                    self.errors.push(err);
                    return Type::Error;
                }
                Type::Map(Box::new(self.resolve(&args[0])))
            }
            TypeExprKind::Nullable(inner) => Type::Nullable(Box::new(self.resolve(inner))),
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

    fn resolve_named(&mut self, name: &str, span: &Span) -> Type {
        match name {
            "Int" => return Type::Int,
            "Bool" => return Type::Bool,
            "String" => return Type::String,
            "Null" => return Type::Null,
            "Json" => return Type::Json,
            "HttpRequest" => return Type::HttpRequest,
            "HttpResponse" => return Type::HttpResponse,
            "Tcp" => return Type::Tcp,
            "Map" => {
                let found = name.to_string();
                self.errors.push(make_error(
                    self.sources,
                    "KRV-E112",
                    span,
                    &found,
                    "`Map<V>`",
                    &[("type", "Map"), ("n", "1")],
                ));
                return Type::Error;
            }
            _ => {}
        }
        let info = &self.infos[self.module];
        if let Some(TopItem::Type(id)) = info.top.get(name) {
            return type_from_id(*id, self.type_defs);
        }
        if let Some((_, TopItem::Type(id))) = info.import_scope.get(name) {
            return type_from_id(*id, self.type_defs);
        }
        // E103: exists in an imported module but not imported.
        if let Some(imp_idx) = self.find_import_with_type(name) {
            emit_e103(self.sources, &self.infos[self.module], imp_idx, name, self.errors);
            return Type::Error;
        }
        self.errors.push(make_error(
            self.sources,
            "KRV-E110",
            span,
            name,
            "declared type",
            &[("type", name)],
        ));
        Type::Error
    }

    fn find_import_with_type(&self, name: &str) -> Option<usize> {
        let info = &self.infos[self.module];
        let mut found = None;
        for (i, imp) in info.imports.iter().enumerate() {
            if imp.module < self.infos.len() {
                if let Some(TopItem::Type(_)) = self.infos[imp.module].top.get(name) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(i);
                }
            }
        }
        found
    }
}

pub fn resolve_type_expr(sources: &Sources, infos: &[ModuleInfo], type_defs: &[TypeDef], errors: &mut Vec<Error>, module: usize, te: &TypeExpr) -> Type {
    let mut tr = TypeResolver { sources, infos, type_defs, errors, module };
    tr.resolve(te)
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

impl TopItem {
    fn is_type(&self) -> bool {
        matches!(self, TopItem::Type(_))
    }
}

#[derive(Default)]
pub struct Uses {
    pub fn_direct: HashMap<(usize, String), Vec<DirectCap>>,
    pub fn_calls: HashMap<(usize, String), Vec<(usize, String)>>,
    pub tests: Vec<TestUses>,
}

#[derive(Clone, Debug)]
enum RetCtx {
    Fn(Option<Type>),
    Test,
}

struct Local {
    name: String,
    binding: u32,
    ty: Type,
}

#[derive(Clone, Debug, Default)]
struct CondInfo {
    then_narrow: Vec<(u32, Type)>,
    else_narrow: Vec<(u32, Type)>,
}

struct Checker<'a> {
    sources: &'a Sources,
    infos: &'a [ModuleInfo],
    type_defs: &'a [TypeDef],
    fn_sigs: &'a [FnSig],
    errors: &'a mut Vec<Error>,
    scopes: Vec<Vec<Local>>,
    narrow: HashMap<u32, Type>,
    next_binding: &'a mut u32,
    module: usize,
    ret: RetCtx,
    in_test: bool,
    test_depth: u32,
    in_loop: u32,
    direct_caps: Vec<DirectCap>,
    fn_calls: Vec<(usize, String)>,
    uses: &'a mut Uses,
    current_test: Option<usize>,
}

impl<'a> Checker<'a> {
    fn src(&self, span: &Span) -> String {
        self.sources.slice(span)
    }

    fn type_name(&self, t: &Type) -> String {
        let defs = self.type_defs;
        t.display(&|id| {
            defs.get(id as usize)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "?".to_string())
        })
    }

    fn fresh_binding(&mut self) -> u32 {
        let b = *self.next_binding;
        *self.next_binding += 1;
        b
    }

    fn push_scope(&mut self) {
        self.scopes.push(Vec::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn add_local(&mut self, name: &str, ty: Type) -> u32 {
        let binding = self.fresh_binding();
        if let Some(scope) = self.scopes.last_mut() {
            scope.push(Local { name: name.to_string(), binding, ty });
        }
        binding
    }

    fn lookup_local(&self, name: &str) -> Option<(u32, Type)> {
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

    fn lookup_local_raw(&self, name: &str) -> Option<(u32, Type)> {
        for scope in self.scopes.iter().rev() {
            for local in scope.iter().rev() {
                if local.name == name {
                    return Some((local.binding, local.ty.clone()));
                }
            }
        }
        None
    }

    fn resolve_type(&mut self, te: &TypeExpr) -> Type {
        let mut tr = TypeResolver {
            sources: self.sources,
            infos: self.infos,
            type_defs: self.type_defs,
            errors: self.errors,
            module: self.module,
        };
        tr.resolve(te)
    }

    fn err_e101(&mut self, span: &Span, name: &str) {
        let e = make_error(self.sources, "KRV-E101", span, name, "declared name", &[("name", name)]);
        self.errors.push(e);
    }

    fn type_lookup(&self, name: &str) -> Option<Type> {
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

    fn find_import_with_item(&self, name: &str, want_type: bool) -> Option<usize> {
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

    fn check_fn(&mut self, fd: &mut FnDecl, sig_idx: usize) {
        let sig = self.fn_sigs[sig_idx].clone();
        self.scopes.clear();
        self.narrow.clear();
        self.ret = RetCtx::Fn(sig.ret.clone());
        self.in_test = false;
        self.test_depth = 0;
        self.in_loop = 0;
        self.direct_caps.clear();
        self.fn_calls.clear();
        self.current_test = None;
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
    }

    fn check_test(&mut self, td: &mut TestDecl, index: usize) {
        self.scopes.clear();
        self.narrow.clear();
        self.ret = RetCtx::Test;
        self.in_test = true;
        self.test_depth = 0;
        self.in_loop = 0;
        self.direct_caps.clear();
        self.fn_calls.clear();
        self.current_test = Some(index);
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

    fn check_block(&mut self, block: &mut Block, extra_depth: u32) {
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
                if let Some(scope) = self.scopes.last_mut() {
                    scope.push(Local { name: name.clone(), binding: b, ty: final_ty });
                }
            }
            StmtKind::Assign { target, value } => {
                let target_ty = self.check_lvalue(target);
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
            StmtKind::Break | StmtKind::Continue => {
                if self.in_loop == 0 {
                    let kw = if matches!(stmt.kind, StmtKind::Break) { "break" } else { "continue" };
                    let e = make_error(
                        self.sources,
                        "KRV-E333",
                        &span,
                        kw,
                        "inside `for`",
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

    fn check_expected_arg(&mut self, arg: &Expr, found_ty: &Type, needed: &Type, fn_name: &str, n: usize) {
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

    fn apply_narrow(&mut self, items: &[(u32, Type)]) {
        for (b, t) in items {
            self.narrow.insert(*b, t.clone());
        }
    }

    fn check_lvalue(&mut self, e: &mut Expr) -> Option<Type> {
        let span = e.span.clone();
        match &mut e.kind {
            ExprKind::Name(name) => {
                if let Some((b, ty)) = self.lookup_local(name) {
                    let _ = ty;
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
                        emit_e103(self.sources, &self.infos[self.module], imp, &name_c, self.errors);
                    } else {
                        self.err_e101(&span, &name_c);
                    }
                    e.res = Res::Error;
                    e.ty = Type::Error;
                    None
                }
            }
            ExprKind::Field { base, name, member_span } => {
                let bt = self.check_lvalue(base)?;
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
                if let Some(id) = type_id_of(&bt) {
                    if self.type_defs[id as usize].kind == TypeKind::Struct {
                        if let Some(idx) = self.type_defs[id as usize].fields.iter().position(|(f, _)| f == name) {
                            let fty = self.type_defs[id as usize].fields[idx].1.clone();
                            e.res = Res::FieldGet(idx as i32, false);
                            e.ty = fty.clone();
                            return Some(fty);
                        }
                    }
                }
                if matches!(bt, Type::String | Type::List(_)) {
                    let tsrc = self.src(&span);
                    let err = make_error(
                        self.sources,
                        "KRV-E326",
                        &span,
                        &tsrc,
                        "name, field or list element",
                        &[("target", &tsrc)],
                    );
                    self.errors.push(err);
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
                let bt = self.check_lvalue(base);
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
                            let tsrc = self.src(&span);
                            let err = make_error(
                                self.sources,
                                "KRV-E326",
                                &span,
                                &tsrc,
                                "name, field or list element",
                                &[("target", &tsrc)],
                            );
                            self.errors.push(err);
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
                let tsrc = self.src(&span);
                let err = make_error(
                    self.sources,
                    "KRV-E326",
                    &span,
                    &tsrc,
                    "name, field or list element",
                    &[("target", &tsrc)],
                );
                self.errors.push(err);
                self.check_expr(e, None);
                None
            }
        }
    }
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
        _ => false,
    }
}

pub fn is_nullable(t: &Type) -> bool {
    matches!(t, Type::Nullable(_))
}

impl Type {
    pub fn is_error(&self) -> bool {
        matches!(self, Type::Error)
    }
}

fn block_always_exits(block: &Block) -> bool {
    if let Some(last) = block.stmts.last() {
        stmt_always_exits(last)
    } else {
        false
    }
}

fn stmt_always_exits(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Return(_) | StmtKind::Fail(_) | StmtKind::Break | StmtKind::Continue => true,
        StmtKind::If { then_block, else_branch: Some(eb), .. } => {
            let e = match eb {
                ElseBranch::Block(b) => block_always_exits(b),
                ElseBranch::If(s) => stmt_always_exits(s),
            };
            block_always_exits(then_block) && e
        }
        StmtKind::Match { arms, .. } => arms.iter().all(|a| match &a.body {
            ArmBody::Block(b) => block_always_exits(b),
            ArmBody::Expr(e) => matches!(&e.kind, ExprKind::Match { .. }),
        }),
        StmtKind::Expr(e) => matches!(&e.kind, ExprKind::Match { .. }),
        _ => false,
    }
}

fn unwrap_parens(mut e: &Expr) -> &Expr {
    while let ExprKind::Paren(inner) = &e.kind {
        e = inner;
    }
    e
}

impl<'a> Checker<'a> {
    fn check_cond_expr(&mut self, e: &mut Expr) -> CondInfo {
        // Handle and/or without taking a second mutable borrow of e.
        if let ExprKind::Binary { op, left, right } = &mut e.kind {
            match op {
                BinOp::And => {
                    let li = self.check_cond_expr(left);
                    let saved = self.narrow.clone();
                    self.apply_narrow(&li.then_narrow);
                    let ri = self.check_cond_expr(right);
                    self.narrow = saved;
                    e.ty = Type::Bool;
                    let mut then = li.then_narrow.clone();
                    then.extend(ri.then_narrow);
                    return CondInfo { then_narrow: then, else_narrow: Vec::new() };
                }
                BinOp::Or => {
                    let li = self.check_cond_expr(left);
                    let saved = self.narrow.clone();
                    self.apply_narrow(&li.else_narrow);
                    let ri = self.check_cond_expr(right);
                    self.narrow = saved;
                    e.ty = Type::Bool;
                    let mut els = li.else_narrow.clone();
                    els.extend(ri.else_narrow);
                    return CondInfo { then_narrow: Vec::new(), else_narrow: els };
                }
                _ => {}
            }
        }
        match &mut e.kind {
            ExprKind::Paren(inner) => {
                let info = self.check_cond_expr(inner);
                e.ty = Type::Bool;
                info
            }
            ExprKind::Unary { op: UnOp::Not, expr } => {
                let inner_info = self.check_not_operand(expr);
                e.ty = Type::Bool;
                CondInfo { then_narrow: inner_info.else_narrow, else_narrow: inner_info.then_narrow }
            }
            ExprKind::Binary { op: BinOp::Eq, .. } | ExprKind::Binary { op: BinOp::Ne, .. } => {
                self.check_expr(e, Some(&Type::Bool));
                self.cond_narrow_from_eq(e)
            }
            _ => {
                let t = self.check_expr(e, Some(&Type::Bool));
                if let Type::Nullable(inner) = t.clone() {
                    let found_src = self.src(&e.span);
                    let needed = format!("{} != null", found_src);
                    let err = make_error(self.sources, "KRV-E306", &e.span, &found_src, &needed, &[]);
                    let edit = make_edit(self.sources, e.span.file, e.span.start, e.span.end, &needed);
                    self.errors.push(with_fix(err, vec![edit]));
                    e.ty = Type::Bool;
                    let mut then_narrow = Vec::new();
                    if let ExprKind::Name(name) = &e.kind {
                        if let Some((b, raw)) = self.lookup_local_raw(name) {
                            if is_nullable(&raw) {
                                then_narrow.push((b, (*inner).clone()));
                            }
                        }
                    }
                    CondInfo { then_narrow, else_narrow: Vec::new() }
                } else if !matches!(t, Type::Bool | Type::Error) {
                    let fd = self.type_name(&t);
                    let err = make_error(self.sources, "KRV-E305", &e.span, &fd, "Bool expression", &[("found", &fd)]);
                    self.errors.push(err);
                    e.ty = Type::Bool;
                    CondInfo::default()
                } else {
                    CondInfo::default()
                }
            }
        }
    }

    fn check_not_operand(&mut self, inner: &mut Expr) -> CondInfo {
        let t = self.check_expr(inner, Some(&Type::Bool));
        if !matches!(t, Type::Bool | Type::Error) {
            let fd = self.type_name(&t);
            let err = make_error(self.sources, "KRV-E305", &inner.span, &fd, "Bool expression", &[("found", &fd)]);
            self.errors.push(err);
            return CondInfo::default();
        }
        let target = unwrap_parens(inner);
        if matches!(target.kind, ExprKind::Binary { op: BinOp::Eq, .. } | ExprKind::Binary { op: BinOp::Ne, .. }) {
            return self.cond_narrow_from_eq(target);
        }
        CondInfo::default()
    }

    fn cond_narrow_from_eq(&self, e: &Expr) -> CondInfo {
        if let ExprKind::Binary { op, left, right } = &e.kind {
            let (is_ne, l, r) = (matches!(op, BinOp::Ne), unwrap_parens(left), unwrap_parens(right));
            let mut pair: Option<(u32, Type)> = None;
            if let (ExprKind::Name(name), ExprKind::Null) = (&l.kind, &r.kind) {
                if let Some((b, raw)) = self.lookup_local_raw(name) {
                    if let Type::Nullable(inner) = raw {
                        pair = Some((b, *inner));
                    }
                }
            } else if let (ExprKind::Null, ExprKind::Name(name)) = (&l.kind, &r.kind) {
                if let Some((b, raw)) = self.lookup_local_raw(name) {
                    if let Type::Nullable(inner) = raw {
                        pair = Some((b, *inner));
                    }
                }
            }
            if let Some(p) = pair {
                if is_ne {
                    return CondInfo { then_narrow: vec![p], else_narrow: Vec::new() };
                } else {
                    return CondInfo { then_narrow: Vec::new(), else_narrow: vec![p] };
                }
            }
        }
        CondInfo::default()
    }

    fn check_match(&mut self, span: &Span, scrutinee: &mut Expr, arms: &mut Vec<MatchArm>, is_value: bool, expected: Option<&Type>) -> Type {
        let st = self.check_expr(scrutinee, None);
        let union_id = match &st {
            Type::Union(id) => Some(*id),
            Type::Json => Some(JSON_TYPE_ID),
            _ => None,
        };
        let mut covered: HashSet<i32> = HashSet::new();
        let mut catch_all = false;
        let mut common: Option<Type> = None;
        for arm in arms.iter_mut() {
            self.push_scope();
            let mut bindings: Vec<(String, Span)> = Vec::new();
            self.check_pattern(&mut arm.pat, &st, union_id, true, &mut bindings, &mut covered, &mut catch_all);
            match &mut arm.body {
                ArmBody::Block(b) => {
                    if is_value {
                        let src = self.src(&b.span);
                        let err = make_error(self.sources, "KRV-E316", &arm.span, &src, "expression arm", &[]);
                        self.errors.push(err);
                    }
                    self.check_block(b, 1);
                }
                ArmBody::Expr(e) => {
                    let exp = if is_value {
                        if let Some(c) = &common {
                            Some(c.clone())
                        } else {
                            expected.cloned()
                        }
                    } else {
                        None
                    };
                    let t = self.check_expr(e, exp.as_ref());
                    if is_value {
                        match &common {
                            None => {
                                if !t.is_error() {
                                    common = Some(t.clone());
                                }
                            }
                            Some(c) => {
                                if !t.is_error() && !fits(&t, c) {
                                    let fd = self.type_name(&t);
                                    let nd = self.type_name(c);
                                    let err = make_error(self.sources, "KRV-E314", &e.span, &fd, &nd, &[("found", &fd), ("needed", &nd)]);
                                    self.errors.push(err);
                                }
                            }
                        }
                    }
                }
            }
            self.pop_scope();
        }
        if let Some(id) = union_id {
            if !catch_all {
                let def = &self.type_defs[id as usize];
                let missing: Vec<String> = def
                    .variants
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !covered.contains(&(*i as i32)))
                    .map(|(_, v)| v.name.clone())
                    .collect();
                if !missing.is_empty() {
                    let m = missing.join(", ");
                    let err = make_error(
                        self.sources,
                        "KRV-E313",
                        span,
                        &format!("missing {}", m),
                        "arms covering all variants",
                        &[("variants", &m)],
                    );
                    self.errors.push(err);
                }
            }
        } else if !catch_all && !st.is_error() {
            let err = make_error(
                self.sources,
                "KRV-E313",
                span,
                "match without `_`",
                "a catch-all arm `_`",
                &[("variants", "`_`")],
            );
            self.errors.push(err);
        }
        if is_value {
            common.unwrap_or(Type::Error)
        } else {
            Type::Error
        }
    }

    fn pat_binding(&mut self, name: &str, span: &Span, ty: Type, bindings: &mut Vec<(String, Span)>, out: &mut u32) {
        if bindings.iter().any(|(n, _)| n == name) {
            let err = make_error(
                self.sources,
                "KRV-E335",
                span,
                name,
                "distinct names",
                &[("name", name)],
            );
            self.errors.push(err);
        } else {
            bindings.push((name.to_string(), span.clone()));
        }
        let b = self.fresh_binding();
        *out = b;
        if let Some(scope) = self.scopes.last_mut() {
            scope.push(Local { name: name.to_string(), binding: b, ty });
        }
    }

    fn pat_mismatch(&mut self, span: &Span, needed: &Type) {
        let nd = self.type_name(needed);
        let found = self.src(span);
        let err = make_error(self.sources, "KRV-E315", span, &found, &nd, &[("needed", &nd)]);
        self.errors.push(err);
    }

    fn check_pattern(
        &mut self,
        pat: &mut Pat,
        st: &Type,
        union_id: Option<i32>,
        top: bool,
        bindings: &mut Vec<(String, Span)>,
        covered: &mut HashSet<i32>,
        catch_all: &mut bool,
    ) {
        let pspan = pat.span.clone();
        match &mut pat.kind {
            PatKind::Wildcard => {
                if top {
                    *catch_all = true;
                }
            }
            PatKind::Binding { name, binding } => {
                if top {
                    *catch_all = true;
                }
                let ty = st.clone();
                let b = *binding;
                let mut out = b;
                let name_c = name.clone();
                self.pat_binding(&name_c, &pat.span, ty, bindings, &mut out);
                *binding = out;
            }
            PatKind::Int(_) => {
                let ok = matches!(st, Type::Int | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::Int | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Str(_) => {
                let ok = matches!(st, Type::String | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::String | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Bool(_) => {
                let ok = matches!(st, Type::Bool | Type::Error) || matches!(st, Type::Nullable(inner) if matches!(**inner, Type::Bool | Type::Error));
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Null => {
                let ok = matches!(st, Type::Null | Type::Nullable(_) | Type::Error);
                if !ok {
                    self.pat_mismatch(&pspan, st);
                }
            }
            PatKind::Variant { ty, ty_span, variant, payload, res, .. } => {
                let Some(uid) = union_id else {
                    if !st.is_error() {
                        self.pat_mismatch(&pspan, st);
                    }
                    return;
                };
                let want_name = self.type_defs[uid as usize].name.clone();
                let known = *ty == want_name || (uid == JSON_TYPE_ID && *ty == "Json");
                if !known {
                    if self.type_lookup(ty).is_none() && *ty != "Json" {
                        let tyc = ty.clone();
                        let err = make_error(self.sources, "KRV-E110", ty_span, &tyc, "declared type", &[("type", &tyc)]);
                        self.errors.push(err);
                    } else {
                        self.pat_mismatch(&pspan, st);
                    }
                    return;
                }
                let Some((vidx, vi)) = self.type_defs[uid as usize].variant(variant) else {
                    self.pat_mismatch(&pspan, st);
                    return;
                };
                let vi_name = vi.name.clone();
                let vi_payload = vi.payload;
                let vi_fields = vi.fields.clone();
                let _ = vi_name;
                let mut order: Vec<usize> = Vec::new();
                match (&mut *payload, vi_payload) {
                    (PatPayload::Unit, 0) => {}
                    (PatPayload::Tuple(pats), 1) => {
                        if pats.len() != vi_fields.len() {
                            self.pat_mismatch(&pspan, st);
                        }
                        for (i, p) in pats.iter_mut().enumerate() {
                            let fty = vi_fields.get(i).map(|(_, t)| t.clone()).unwrap_or(Type::Error);
                            self.check_pattern(p, &fty, None, false, bindings, covered, catch_all);
                        }
                    }
                    (PatPayload::Named(pfields), 2) => {
                        let mut seen_fields: HashSet<String> = HashSet::new();
                        order = vec![usize::MAX; vi_fields.len()];
                        for (pidx, (fname, _, p)) in pfields.iter_mut().enumerate() {
                            if let Some(pos) = vi_fields.iter().position(|(n, _)| n == fname) {
                                if seen_fields.insert(fname.clone()) {
                                    order[pos] = pidx;
                                } else {
                                    self.pat_mismatch(&pspan, st);
                                }
                                let fty = vi_fields[pos].1.clone();
                                self.check_pattern(p, &fty, None, false, bindings, covered, catch_all);
                            } else {
                                self.pat_mismatch(&pspan, st);
                            }
                        }
                        if seen_fields.len() != vi_fields.len() {
                            self.pat_mismatch(&pspan, st);
                        }
                    }
                    _ => {
                        self.pat_mismatch(&pspan, st);
                    }
                }
                res.type_id = uid;
                res.variant = vidx as i32;
                res.field_order = order;
                res.named = vi_payload == 2;
                if top {
                    covered.insert(vidx as i32);
                }
            }
        }
    }
}

struct AddCandidate {
    span: Span,
    found: String,
    needed: String,
}

fn distinct_types(tys: &[Type]) -> Vec<Type> {
    let mut out: Vec<Type> = Vec::new();
    for t in tys {
        if t.is_error() {
            continue;
        }
        if !out.contains(t) {
            out.push(t.clone());
        }
    }
    out
}

fn eq_compatible(a: &Type, b: &Type) -> bool {
    if a == b {
        return true;
    }
    matches!((a, b), (Type::Null, Type::Nullable(_)) | (Type::Nullable(_), Type::Null))
}

fn unwrap_expected(t: &Type) -> &Type {
    match t {
        Type::Nullable(inner) => inner,
        other => other,
    }
}

pub fn is_namespace(name: &str) -> bool {
    matches!(name, "console" | "fs" | "http" | "json" | "net" | "random" | "str" | "time" | "fake")
}

impl<'a> Checker<'a> {
    fn check_expr(&mut self, e: &mut Expr, expected: Option<&Type>) -> Type {
        let ty = self.check_expr_inner(e, expected);
        e.ty = ty.clone();
        ty
    }

    fn check_expr_inner(&mut self, e: &mut Expr, expected: Option<&Type>) -> Type {
        let span = e.span.clone();
        if matches!(e.kind, ExprKind::Field { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::Field { mut base, name, member_span } = kind {
                let ty = self.check_field_expr(e, &mut base, &name, &member_span);
                e.kind = ExprKind::Field { base, name, member_span };
                return ty;
            }
        }
        if matches!(e.kind, ExprKind::Call { .. }) {
            let kind = std::mem::replace(&mut e.kind, ExprKind::Error);
            if let ExprKind::Call { mut callee, mut args } = kind {
                let ty = self.check_call_expr(e, &mut callee, &mut args);
                e.kind = ExprKind::Call { callee, args };
                return ty;
            }
        }
        let ty = match &mut e.kind {
            ExprKind::Error => Type::Error,
            ExprKind::Int(_) => Type::Int,
            ExprKind::IntBad => Type::Error,
            ExprKind::Str(_) => Type::String,
            ExprKind::Bool(_) => Type::Bool,
            ExprKind::Null => Type::Null,
            ExprKind::Paren(inner) => self.check_expr(inner, expected),
            ExprKind::List(items) => {
                let exp_elem: Option<Type> = match expected.map(unwrap_expected) {
                    Some(Type::List(t)) => Some((**t).clone()),
                    _ => None,
                };
                if items.is_empty() {
                    if let Some(t) = exp_elem {
                        return Type::List(Box::new(t));
                    }
                    let err = make_error(
                        self.sources,
                        "KRV-E328",
                        &span,
                        "[]",
                        "type annotation on this binding",
                        &[],
                    );
                    self.errors.push(err);
                    return Type::List(Box::new(Type::Error));
                }
                let mut tys = Vec::new();
                for it in items.iter_mut() {
                    let t = self.check_expr(it, exp_elem.as_ref());
                    tys.push(t);
                }
                if let Some(t) = &exp_elem {
                    if tys.iter().all(|x| fits(x, t)) {
                        return Type::List(Box::new(t.clone()));
                    }
                    let distinct = distinct_types(&tys);
                    if distinct.len() >= 2 {
                        let first = self.type_name(&distinct[0]);
                        let second = self.type_name(&distinct[1]);
                        let src = self.src(&span);
                        let err = make_error(
                            self.sources,
                            "KRV-E336",
                            &span,
                            &src,
                            "elements of one type",
                            &[("kind", "list"), ("first", &first), ("second", &second)],
                        );
                        self.errors.push(err);
                        return Type::List(Box::new(t.clone()));
                    }
                    return Type::List(Box::new(tys.into_iter().next().unwrap_or(Type::Error)));
                }
                let distinct = distinct_types(&tys);
                if distinct.len() >= 2 {
                    let first = self.type_name(&distinct[0]);
                    let second = self.type_name(&distinct[1]);
                    let src = self.src(&span);
                    let err = make_error(
                        self.sources,
                        "KRV-E336",
                        &span,
                        &src,
                        "elements of one type",
                        &[("kind", "list"), ("first", &first), ("second", &second)],
                    );
                    self.errors.push(err);
                }
                Type::List(Box::new(distinct.into_iter().next().unwrap_or(Type::Error)))
            }
            ExprKind::Map(entries) => {
                let exp_val: Option<Type> = match expected.map(unwrap_expected) {
                    Some(Type::Map(v)) => Some((**v).clone()),
                    _ => None,
                };
                let mut seen: HashSet<String> = HashSet::new();
                for (k, kspan, _) in entries.iter() {
                    if !seen.insert(k.clone()) {
                        let err = make_error(
                            self.sources,
                            "KRV-E329",
                            kspan,
                            k,
                            "unique keys",
                            &[("key", k)],
                        );
                        self.errors.push(err);
                    }
                }
                if entries.is_empty() {
                    if let Some(t) = exp_val {
                        return Type::Map(Box::new(t));
                    }
                    let err = make_error(
                        self.sources,
                        "KRV-E328",
                        &span,
                        "{}",
                        "type annotation on this binding",
                        &[],
                    );
                    self.errors.push(err);
                    return Type::Map(Box::new(Type::Error));
                }
                let mut tys = Vec::new();
                for (_, _, val) in entries.iter_mut() {
                    let t = self.check_expr(val, exp_val.as_ref());
                    tys.push(t);
                }
                if let Some(t) = &exp_val {
                    if tys.iter().all(|x| fits(x, t)) {
                        return Type::Map(Box::new(t.clone()));
                    }
                    let distinct = distinct_types(&tys);
                    if distinct.len() >= 2 {
                        let first = self.type_name(&distinct[0]);
                        let second = self.type_name(&distinct[1]);
                        let src = self.src(&span);
                        let err = make_error(
                            self.sources,
                            "KRV-E336",
                            &span,
                            &src,
                            "values of one type",
                            &[("kind", "map"), ("first", &first), ("second", &second)],
                        );
                        self.errors.push(err);
                        return Type::Map(Box::new(t.clone()));
                    }
                    return Type::Map(Box::new(tys.into_iter().next().unwrap_or(Type::Error)));
                }
                let distinct = distinct_types(&tys);
                if distinct.len() >= 2 {
                    let first = self.type_name(&distinct[0]);
                    let second = self.type_name(&distinct[1]);
                    let src = self.src(&span);
                    let err = make_error(
                        self.sources,
                        "KRV-E336",
                        &span,
                        &src,
                        "values of one type",
                        &[("kind", "map"), ("first", &first), ("second", &second)],
                    );
                    self.errors.push(err);
                }
                Type::Map(Box::new(distinct.into_iter().next().unwrap_or(Type::Error)))
            }
            ExprKind::Name(name) => {
                if let Some((b, ty)) = self.lookup_local(name) {
                    e.res = Res::Local(b);
                    return ty;
                }
                let name_c = name.clone();
                let info = &self.infos[self.module];
                if let Some(item) = info.top.get(&name_c).cloned() {
                    if matches!(item, TopItem::Type(_)) {
                        e.res = Res::TypeName(name_c.clone());
                        let src = self.src(&span);
                        let err = make_error(self.sources, "KRV-E330", &span, &src, "function name or constructor", &[("found", &src)]);
                        self.errors.push(err);
                        return Type::Error;
                    }
                    e.res = Res::Error;
                    let err = make_error(self.sources, "KRV-E330", &span, &name_c, "function name or constructor", &[("found", &name_c)]);
                    self.errors.push(err);
                    return Type::Error;
                }
                if let Some((_, item)) = info.import_scope.get(&name_c).cloned() {
                    if matches!(item, TopItem::Type(_)) {
                        let err = make_error(self.sources, "KRV-E330", &span, &name_c, "function name or constructor", &[("found", &name_c)]);
                        self.errors.push(err);
                        return Type::Error;
                    }
                    let err = make_error(self.sources, "KRV-E330", &span, &name_c, "function name or constructor", &[("found", &name_c)]);
                    self.errors.push(err);
                    return Type::Error;
                }
                if matches!(name_c.as_str(), "min" | "max") || is_namespace(&name_c) {
                    e.res = Res::Namespace(name_c.clone());
                    let err = make_error(self.sources, "KRV-E330", &span, &name_c, "function name or constructor", &[("found", &name_c)]);
                    self.errors.push(err);
                    return Type::Error;
                }
                if let Some(imp) = self.find_import_with_item(&name_c, false).or_else(|| self.find_import_with_item(&name_c, true)) {
                    emit_e103(self.sources, &self.infos[self.module], imp, &name_c, self.errors);
                } else {
                    self.err_e101(&span, &name_c);
                }
                e.res = Res::Error;
                Type::Error
            }
            ExprKind::Unary { op, expr } => {
                match op {
                    UnOp::Neg => {
                        let t = self.check_expr(expr, Some(&Type::Int));
                        if t.is_error() {
                            return Type::Int;
                        }
                        if is_nullable(&t) {
                            let found_src = self.src(&expr.span);
                            let needed = "Int".to_string();
                            let err = make_error(self.sources, "KRV-E324", &expr.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                            self.errors.push(err);
                            return Type::Int;
                        }
                        if !matches!(t, Type::Int) {
                            let fd = self.type_name(&t);
                            let err = make_error(self.sources, "KRV-E317", &span, &fd, "Int", &[("op", "-"), ("found", &fd)]);
                            self.errors.push(err);
                        }
                        Type::Int
                    }
                    UnOp::Not => {
                        self.check_not_operand(expr);
                        Type::Bool
                    }
                }
            }
            ExprKind::Binary { op, .. } => {
                match op {
                    BinOp::And | BinOp::Or => {
                        self.check_cond_expr(e);
                        return Type::Bool;
                    }
                    BinOp::Add => {
                        let (t, cand) = self.check_add_node(e);
                        if let Some(c) = cand {
                            let err = make_error(self.sources, "KRV-E318", &c.span, &c.found, &c.needed, &[]);
                            let edit = make_edit(self.sources, c.span.file, c.span.start, c.span.end, &c.needed);
                            self.errors.push(with_fix(err, vec![edit]));
                        }
                        return t;
                    }
                    _ => {
                        return self.check_binary_other(e);
                    }
                }
            }
            ExprKind::Index { base, index } => {
                let bt = self.check_expr(base, None);
                let it = self.check_expr(index, Some(&Type::Int));
                if !matches!(it, Type::Int | Type::Error) {
                    let fd = self.type_name(&it);
                    let err = make_error(self.sources, "KRV-E320", &index.span, &fd, "Int", &[("found", &fd)]);
                    self.errors.push(err);
                }
                if bt.is_error() {
                    e.res = Res::Error;
                    return Type::Error;
                }
                if let Type::Nullable(inner) = &bt {
                    let found_src = self.src(&base.span);
                    let needed = self.type_name(inner);
                    let err = make_error(self.sources, "KRV-E324", &base.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
                match bt {
                    Type::List(elem) => {
                        e.res = Res::ListGet;
                        return (*elem).clone();
                    }
                    Type::String => {
                        e.res = Res::StrIndex;
                        return Type::String;
                    }
                    other => {
                        let fd = self.type_name(&other);
                        let err = make_error(self.sources, "KRV-E321", &base.span, &fd, "[T] or String", &[("found", &fd)]);
                        self.errors.push(err);
                        e.res = Res::Error;
                        return Type::Error;
                    }
                }
            }
            ExprKind::Field { .. } => Type::Error,
            ExprKind::Call { .. } => Type::Error,
            ExprKind::StructLit { name, name_span, fields } => {
                let name_c = name.clone();
                let found_ty = self.type_lookup(&name_c);
                let Some(found_ty) = found_ty else {
                    if let Some(imp) = self.find_import_with_item(&name_c, true) {
                        emit_e103(self.sources, &self.infos[self.module], imp, &name_c, self.errors);
                    } else {
                        let err = make_error(self.sources, "KRV-E110", name_span, &name_c, "declared type", &[("type", &name_c)]);
                        self.errors.push(err);
                    }
                    for (_, _, v) in fields.iter_mut() {
                        self.check_expr(v, None);
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let tid = match &found_ty {
                    Type::Struct(id) => Some(*id),
                    Type::HttpRequest => Some(HTTP_REQUEST_ID),
                    Type::HttpResponse => Some(HTTP_RESPONSE_ID),
                    _ => None,
                };
                let Some(tid) = tid else {
                    let err = make_error(self.sources, "KRV-E334", name_span, &name_c, "struct type", &[("name", &name_c)]);
                    self.errors.push(err);
                    for (_, _, v) in fields.iter_mut() {
                        self.check_expr(v, None);
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let declared = self.type_defs[tid as usize].fields.clone();
                let tname = self.type_defs[tid as usize].name.clone();
                let order = self.check_lit_fields(&tname, &declared, fields, &span);
                e.res = Res::StructLit { type_id: tid, order };
                return found_ty;
            }
            ExprKind::VariantLit { ty, ty_span, variant, variant_span, payload } => {
                let ty_c = ty.clone();
                let variant_c = variant.clone();
                let found_ty = self.type_lookup(&ty_c);
                let Some(found_ty) = found_ty else {
                    if let Some(imp) = self.find_import_with_item(&ty_c, true) {
                        emit_e103(self.sources, &self.infos[self.module], imp, &ty_c, self.errors);
                    } else {
                        let err = make_error(self.sources, "KRV-E110", ty_span, &ty_c, "declared type", &[("type", &ty_c)]);
                        self.errors.push(err);
                    }
                    if let VariantLitKind::Named(fs) = &mut payload.kind {
                        for (_, _, v) in fs.iter_mut() {
                            self.check_expr(v, None);
                        }
                    } else if let VariantLitKind::Tuple(es) = &mut payload.kind {
                        for v in es.iter_mut() {
                            self.check_expr(v, None);
                        }
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let tid = match &found_ty {
                    Type::Union(id) => Some(*id),
                    Type::Json => Some(JSON_TYPE_ID),
                    _ => None,
                };
                let Some(tid) = tid else {
                    let err = make_error(self.sources, "KRV-E312", variant_span, &variant_c, "declared variant with the right payload form", &[("variant", &variant_c), ("type", &ty_c)]);
                    self.errors.push(err);
                    if let VariantLitKind::Named(fs) = &mut payload.kind {
                        for (_, _, v) in fs.iter_mut() {
                            self.check_expr(v, None);
                        }
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let def = self.type_defs[tid as usize].clone();
                let Some((vidx, vi)) = def.variant(&variant_c) else {
                    let err = make_error(self.sources, "KRV-E312", variant_span, &variant_c, "declared variant with the right payload form", &[("variant", &variant_c), ("type", &def.name)]);
                    self.errors.push(err);
                    if let VariantLitKind::Named(fs) = &mut payload.kind {
                        for (_, _, v) in fs.iter_mut() {
                            self.check_expr(v, None);
                        }
                    }
                    e.res = Res::Error;
                    return Type::Error;
                };
                let vi = vi.clone();
                if vi.payload != 2 {
                    let err = make_error(self.sources, "KRV-E312", variant_span, &variant_c, "declared variant with the right payload form", &[("variant", &variant_c), ("type", &def.name)]);
                    self.errors.push(err);
                }
                let tname = format!("{}.{}", def.name, vi.name);
                let order = match &mut payload.kind {
                    VariantLitKind::Named(fs) => self.check_lit_fields(&tname, &vi.fields, fs, &span),
                    VariantLitKind::Tuple(es) => {
                        for v in es.iter_mut() {
                            self.check_expr(v, None);
                        }
                        Vec::new()
                    }
                    VariantLitKind::Unit => Vec::new(),
                };
                e.res = Res::VariantLit { type_id: tid, variant: vidx as i32, order };
                return found_ty;
            }
            ExprKind::Match { scrutinee, arms } => {
                return self.check_match(&span, scrutinee, arms, true, expected);
            }
        };
        ty
    }

    fn check_lit_fields(
        &mut self,
        tname: &str,
        declared: &[(String, Type)],
        fields: &mut Vec<(String, Span, Expr)>,
        lit_span: &Span,
    ) -> Vec<usize> {
        let mut order: Vec<Option<usize>> = vec![None; declared.len()];
        let mut seen: HashSet<String> = HashSet::new();
        for (i, (fname, fspan, val)) in fields.iter_mut().enumerate() {
            if let Some(pos) = declared.iter().position(|(n, _)| n == fname) {
                if !seen.insert(fname.clone()) {
                    let err = make_error(self.sources, "KRV-E311", fspan, fname, "one field", &[("field", fname.as_str()), ("type", tname)]);
                    self.errors.push(err);
                } else {
                    order[pos] = Some(i);
                }
                let fty = declared[pos].1.clone();
                let vt = self.check_expr(val, Some(&fty));
                if !fits(&vt, &fty) && !vt.is_error() && !fty.is_error() {
                    if is_nullable(&vt) && !is_nullable(&fty) {
                        let found_src = self.src(&val.span);
                        let nd = self.type_name(&fty);
                        let err = make_error(self.sources, "KRV-E324", &val.span, &found_src, &nd, &[("found", &found_src), ("needed", &nd)]);
                        self.errors.push(err);
                    } else {
                        let fd = self.type_name(&vt);
                        let nd = self.type_name(&fty);
                        let err = make_error(self.sources, "KRV-E301", &val.span, &fd, &nd, &[("name", fname.as_str()), ("needed", &nd), ("found", &fd)]);
                        self.errors.push(err);
                    }
                }
            } else {
                let err = make_error(self.sources, "KRV-E309", fspan, fname, "existing field", &[("type", tname), ("field", fname)]);
                self.errors.push(err);
                self.check_expr(val, None);
            }
        }
        for (pos, (fname, _)) in declared.iter().enumerate() {
            if order[pos].is_none() {
                let src = self.src(lit_span);
                let trimmed = src.trim_end();
                let needed = if let Some(brace) = trimmed.rfind('}') {
                    let head = trimmed[..brace].trim_end();
                    if head.ends_with('{') {
                        format!("{} {}: value }}", head, fname)
                    } else {
                        format!("{}, {}: value }}", head, fname)
                    }
                } else {
                    format!("{}", fname)
                };
                let err = make_error(self.sources, "KRV-E310", lit_span, &src, &needed, &[("field", fname.as_str()), ("type", tname)]);
                self.errors.push(err);
            }
        }
        order.into_iter().map(|o| o.unwrap_or(0)).collect()
    }

    fn check_add_node(&mut self, e: &mut Expr) -> (Type, Option<AddCandidate>) {
        let (t, c) = self.check_add_node_inner(e);
        e.ty = t.clone();
        (t, c)
    }

    fn check_add_node_inner(&mut self, e: &mut Expr) -> (Type, Option<AddCandidate>) {
        let (op, left, right) = match &mut e.kind {
            ExprKind::Binary { op, left, right } => (*op, left, right),
            _ => return (Type::Error, None),
        };
        let _ = op;
        let (lt, lcand) = if matches!(left.kind, ExprKind::Binary { op: BinOp::Add, .. }) {
            self.check_add_node(left)
        } else {
            let t = self.check_expr(left, None);
            (t, None)
        };
        let rt = self.check_expr(right, None);
        if lt.is_error() || rt.is_error() {
            let res = if matches!(lt, Type::String) || matches!(rt, Type::String) { Type::String } else { Type::Int };
            return (res, lcand);
        }
        if is_nullable(&lt) || is_nullable(&rt) {
            let (bad, badty) = if is_nullable(&lt) { (&left.span, &lt) } else { (&right.span, &rt) };
            let inner = unwrap_nullable(badty).unwrap();
            let found_src = self.src(bad);
            let needed = self.type_name(inner);
            let err = make_error(self.sources, "KRV-E324", bad, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
            self.errors.push(err);
            let _ = &lt;
            return (Type::Error, lcand);
        }
        match (&lt, &rt) {
            (Type::Int, Type::Int) => (Type::Int, lcand),
            (Type::String, Type::String) => (Type::String, lcand),
            (Type::String, Type::Int) | (Type::Int, Type::String) => {
                let ltext = self.src(&left.span);
                let rtext = self.src(&right.span);
                let found = self.src(&e.span);
                let needed = if matches!(lt, Type::String) {
                    format!("{} + str.from_int({})", ltext, rtext)
                } else {
                    format!("str.from_int({}) + {}", ltext, rtext)
                };
                (Type::String, Some(AddCandidate { span: e.span.clone(), found, needed }))
            }
            (a, b) if matches!(a, Type::Int | Type::String) && matches!(b, Type::Int | Type::String) => (Type::Int, lcand),
            (a, b) => {
                let found = if matches!(a, Type::Int | Type::String) { self.type_name(b) } else { self.type_name(a) };
                let err = make_error(self.sources, "KRV-E317", &e.span, &found, "two Ints or two Strings", &[("op", "+"), ("found", &found)]);
                self.errors.push(err);
                (Type::Error, lcand)
            }
        }
    }

    fn check_binary_other(&mut self, e: &mut Expr) -> Type {
        let span = e.span.clone();
        let (op, left, right) = match &mut e.kind {
            ExprKind::Binary { op, left, right } => (*op, left, right),
            _ => return Type::Error,
        };
        let lt = self.check_expr(left, None);
        let rt = self.check_expr(right, None);
        match op {
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                for (operand, t) in [(&*left, &lt), (&*right, &rt)] {
                    if t.is_error() {
                        continue;
                    }
                    if is_nullable(t) {
                        let inner = unwrap_nullable(t).unwrap();
                        let found_src = self.src(&operand.span);
                        let needed = self.type_name(inner);
                        let err = make_error(self.sources, "KRV-E324", &operand.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                        self.errors.push(err);
                    } else if !matches!(t, Type::Int) {
                        let fd = self.type_name(t);
                        let err = make_error(self.sources, "KRV-E317", &span, &fd, "two Ints", &[("op", op.text()), ("found", &fd)]);
                        self.errors.push(err);
                    }
                }
                Type::Int
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if lt.is_error() || rt.is_error() {
                    return Type::Bool;
                }
                if is_nullable(&lt) {
                    let inner = unwrap_nullable(&lt).unwrap();
                    let found_src = self.src(&left.span);
                    let needed = self.type_name(inner);
                    let err = make_error(self.sources, "KRV-E324", &left.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                    self.errors.push(err);
                    return Type::Bool;
                }
                if is_nullable(&rt) {
                    let inner = unwrap_nullable(&rt).unwrap();
                    let found_src = self.src(&right.span);
                    let needed = self.type_name(inner);
                    let err = make_error(self.sources, "KRV-E324", &right.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
                    self.errors.push(err);
                    return Type::Bool;
                }
                let ok = matches!((&lt, &rt), (Type::Int, Type::Int) | (Type::String, Type::String));
                if !ok {
                    let bad = if matches!(lt, Type::Int | Type::String) { &rt } else { &lt };
                    let fd = self.type_name(bad);
                    let err = make_error(self.sources, "KRV-E317", &span, &fd, "two Ints or two Strings", &[("op", op.text()), ("found", &fd)]);
                    self.errors.push(err);
                }
                Type::Bool
            }
            BinOp::Eq | BinOp::Ne => {
                if !lt.is_error() && !rt.is_error() && !eq_compatible(&lt, &rt) {
                    let ld = self.type_name(&lt);
                    let rd = self.type_name(&rt);
                    let err = make_error(self.sources, "KRV-E319", &span, &ld, &rd, &[("left", &ld), ("right", &rd)]);
                    self.errors.push(err);
                }
                Type::Bool
            }
            _ => Type::Error,
        }
    }

    fn check_field_expr(&mut self, e: &mut Expr, base: &mut Expr, name: &str, member_span: &Span) -> Type {
        let span = e.span.clone();
        if let ExprKind::Name(bname) = &base.kind {
            let bname_c = bname.clone();
            if self.lookup_local(&bname_c).is_none() {
                if let Some(t) = self.type_lookup(&bname_c) {
                    if let Some(id) = type_id_of(&t) {
                        if self.type_defs[id as usize].kind == TypeKind::Union {
                            if let Some((vidx, vi)) = self.type_defs[id as usize].variant(name) {
                                if vi.payload == 0 {
                                    e.res = Res::VariantUnit(id, vidx as i32);
                                    return t;
                                }
                            }
                            let nc = name.to_string();
                            let err = make_error(self.sources, "KRV-E312", member_span, &nc, "declared variant with the right payload form", &[("variant", &nc), ("type", &bname_c)]);
                            self.errors.push(err);
                            e.res = Res::Error;
                            return Type::Error;
                        }
                    }
                    let found = format!(".{}", name);
                    let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &bname_c), ("name", name)]);
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
                if is_namespace(&bname_c) {
                    let src = self.src(&span);
                    let err = make_error(self.sources, "KRV-E330", &span, &src, "function name or constructor", &[("found", &src)]);
                    self.errors.push(err);
                    e.res = Res::Error;
                    return Type::Error;
                }
            }
        }
        let bt = self.check_expr(base, None);
        if bt.is_error() {
            e.res = Res::Error;
            return Type::Error;
        }
        if let Type::Nullable(inner) = &bt {
            let found_src = self.src(&base.span);
            let needed = self.type_name(inner);
            let err = make_error(self.sources, "KRV-E324", &base.span, &found_src, &needed, &[("found", &found_src), ("needed", &needed)]);
            self.errors.push(err);
            e.res = Res::Error;
            return Type::Error;
        }
        if matches!(bt, Type::String | Type::List(_) | Type::Map(_)) {
            if name == "len" {
                e.res = Res::Method("len".to_string());
                return Type::Int;
            }
            if name == "length" {
                let err = make_error(self.sources, "KRV-E308", member_span, ".length", ".len", &[]);
                let edit = make_edit(self.sources, member_span.file, member_span.start, member_span.end, ".len");
                self.errors.push(with_fix(err, vec![edit]));
                e.res = Res::Error;
                return Type::Int;
            }
            let td = self.type_name(&bt);
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
            self.errors.push(err);
            e.res = Res::Error;
            return Type::Error;
        }
        if let Some(id) = type_id_of(&bt) {
            let def = self.type_defs[id as usize].clone();
            if def.kind == TypeKind::Struct {
                if let Some(idx) = def.fields.iter().position(|(f, _)| f == name) {
                    let fty = def.fields[idx].1.clone();
                    e.res = Res::FieldGet(idx as i32, false);
                    return fty;
                }
            }
            let td = self.type_name(&bt);
            let found = format!(".{}", name);
            let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
            self.errors.push(err);
            e.res = Res::Error;
            return Type::Error;
        }
        let td = self.type_name(&bt);
        let found = format!(".{}", name);
        let err = make_error(self.sources, "KRV-E307", member_span, &found, "existing field or method", &[("type", &td), ("name", name)]);
        self.errors.push(err);
        e.res = Res::Error;
        Type::Error
    }
}

impl<'a> Checker<'a> {
    fn check_args_against(&mut self, fn_path: &str, args: &mut Vec<Expr>, params: &[Type]) -> bool {
        if args.len() != params.len() {
            let src = args.first().map(|a| self.src(&a.span)).unwrap_or_default();
            let _ = src;
            let needed = params.len().to_string();
            let found = args.len().to_string();
            let span = args.first().map(|a| a.span.clone()).unwrap_or_else(Span::dummy);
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

    fn check_call_expr(&mut self, e: &mut Expr, callee: &mut Expr, args: &mut Vec<Expr>) -> Type {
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
            self.check_args_against(name, args, &params);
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
        self.check_args_against(name, args, &params);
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
        self.check_args_against(&fn_path, args, &params);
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
        self.check_args_against(&fn_path, args, &params);
        e.res = Res::Fake(name.to_string());
        ret
    }

    fn check_stdlib_call(&mut self, e: &mut Expr, ns: &str, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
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
        self.check_args_against(&path, args, &params);
        if let Some(cap) = cap {
            self.direct_caps.push(DirectCap { cap: cap.to_string(), callee: path.clone(), span: e.span.clone() });
        }
        e.res = Res::Stdlib(path);
        ret
    }

    fn check_method_call(&mut self, e: &mut Expr, bt: &Type, name: &str, member_span: &Span, args: &mut Vec<Expr>) -> Type {
        let mut len_like = false;
        let spec: Option<(String, Vec<Type>, Type, Option<&str>)> = match bt {
            Type::String => {
                len_like = true;
                match name {
                    "contains" | "starts_with" | "ends_with" => Some((name.to_string(), vec![Type::String], Type::Bool, None)),
                    "index_of" => Some((name.to_string(), vec![Type::String], Type::Int, None)),
                    "slice" => Some((name.to_string(), vec![Type::Int, Type::Int], Type::String, None)),
                    "split" => Some((name.to_string(), vec![Type::String], Type::List(Box::new(Type::String)), None)),
                    "trim" | "to_lower" | "to_upper" => Some((name.to_string(), vec![], Type::String, None)),
                    _ => None,
                }
            }
            Type::List(elem) => {
                len_like = true;
                let elem_ty = (**elem).clone();
                match name {
                    "push" => Some((name.to_string(), vec![elem_ty], Type::Null, None)),
                    "pop" => Some((name.to_string(), vec![], elem_ty, None)),
                    "insert" => Some((name.to_string(), vec![Type::Int, elem_ty], Type::Null, None)),
                    "remove" => Some((name.to_string(), vec![Type::Int], elem_ty, None)),
                    "sort" => {
                        if matches!(elem_ty, Type::Int | Type::String) {
                            Some((name.to_string(), vec![], Type::Null, None))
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
                            Some((name.to_string(), vec![Type::String], Type::String, None))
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
                match name {
                    "get" => Some((name.to_string(), vec![Type::String], get_ret, None)),
                    "set" => Some((name.to_string(), vec![Type::String, v], Type::Null, None)),
                    "has" => Some((name.to_string(), vec![Type::String], Type::Bool, None)),
                    "remove" => Some((name.to_string(), vec![Type::String], Type::Bool, None)),
                    "keys" => Some((name.to_string(), vec![], Type::List(Box::new(Type::String)), None)),
                    _ => None,
                }
            }
            Type::Tcp => {
                match name {
                    "send" => Some((name.to_string(), vec![Type::String], Type::Null, Some("net"))),
                    "recv_line" => Some((name.to_string(), vec![], Type::Nullable(Box::new(Type::String)), Some("net"))),
                    "close" => Some((name.to_string(), vec![], Type::Null, Some("net"))),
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
        self.check_args_against(&path, args, &params);
        if let Some(cap) = cap {
            self.direct_caps.push(DirectCap { cap: cap.to_string(), callee: path.clone(), span: e.span.clone() });
        }
        e.res = Res::Method(path);
        ret
    }
}

pub fn analyze_needs(
    sources: &Sources,
    modules: &[Module],
    fn_sigs: &[FnSig],
    uses: &Uses,
    errors: &mut Vec<Error>,
) {
    type Key = (usize, String);
    let mut all_keys: Vec<Key> = fn_sigs.iter().map(|s| (s.module, s.name.clone())).collect();
    all_keys.sort();
    all_keys.dedup();
    let mut req: HashMap<Key, HashSet<String>> = HashMap::new();
    for k in &all_keys {
        let mut set: HashSet<String> = HashSet::new();
        if let Some(ds) = uses.fn_direct.get(k) {
            for d in ds {
                set.insert(d.cap.clone());
            }
        }
        req.insert(k.clone(), set);
    }
    loop {
        let mut changed = false;
        for k in &all_keys {
            let callees = uses.fn_calls.get(k).cloned().unwrap_or_default();
            let mut add: Vec<String> = Vec::new();
            for c in &callees {
                if let Some(cs) = req.get(c) {
                    for cap in cs {
                        if !req.get(k).map(|r| r.contains(cap)).unwrap_or(false) {
                            add.push(cap.clone());
                        }
                    }
                }
            }
            if !add.is_empty() {
                let s = req.get_mut(k).unwrap();
                for a in add {
                    if s.insert(a) {
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut callers: HashMap<Key, Vec<Key>> = HashMap::new();
    for k in &all_keys {
        for c in uses.fn_calls.get(k).cloned().unwrap_or_default() {
            callers.entry(c).or_default().push(k.clone());
        }
    }
    let mut declared: HashMap<Key, Vec<String>> = HashMap::new();
    let mut sig_by_key: HashMap<Key, usize> = HashMap::new();
    for (i, s) in fn_sigs.iter().enumerate() {
        let key = (s.module, s.name.clone());
        sig_by_key.insert(key.clone(), i);
        let mut caps = Vec::new();
        if let Some(n) = &s.needs {
            for (c, _) in &n.caps {
                caps.push(c.clone());
            }
        }
        declared.insert(key, caps);
    }
    let cap_rank = |c: &str| CAPS.iter().position(|x| *x == c).unwrap_or(99);

    for sig in fn_sigs.iter() {
        let Some(needs) = &sig.needs else { continue };
        let file = modules[sig.module].file;
        let clause_src = sources.slice(&needs.span);
        let token_caps = needs.caps.clone();
        let mut known: Vec<(String, Span)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut dup_positions: Vec<usize> = Vec::new();
        for (idx, (c, sp)) in token_caps.iter().enumerate() {
            if !CAPS.contains(&c.as_str()) {
                errors.push(make_error(sources, "KRV-E201", sp, c, "one of console, fs, http, net, random, time", &[("cap", c)]));
                continue;
            }
            if seen.contains(c) {
                dup_positions.push(idx);
            } else {
                seen.insert(c.clone());
                known.push((c.clone(), sp.clone()));
            }
        }
        if !dup_positions.is_empty() {
            for idx in dup_positions {
                let (c, sp) = &token_caps[idx];
                let mut edits: Vec<Edit> = Vec::new();
                let prev_end = token_caps[idx - 1].1.end;
                let text = &sources.file(file).text.as_bytes();
                let mut comma = None;
                for p in prev_end..sp.start {
                    if text.get(p) == Some(&b',') {
                        comma = Some(p);
                        break;
                    }
                }
                if let Some(cs) = comma {
                    edits.push(make_edit(sources, file, cs, sp.end, ""));
                }
                let mut remaining: Vec<String> = Vec::new();
                let mut seen2: HashSet<String> = HashSet::new();
                for (c2, _) in &token_caps {
                    if CAPS.contains(&c2.as_str()) && seen2.insert(c2.clone()) {
                        remaining.push(c2.clone());
                    }
                }
                let needed = if remaining.is_empty() {
                    String::new()
                } else {
                    format!("needs {{ {} }}", remaining.join(", "))
                };
                let err = make_error(sources, "KRV-E202", &needs.span, &clause_src, &needed, &[("cap", c)]);
                errors.push(with_fix(err, edits));
            }
        } else {
            let names: Vec<String> = known.iter().map(|(c, _)| c.clone()).collect();
            let mut sorted = names.clone();
            sorted.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
            if names != sorted {
                let needed = format!("needs {{ {} }}", sorted.join(", "));
                let err = make_error(sources, "KRV-E203", &needs.span, &clause_src, &needed, &[]);
                let edit = make_edit(sources, file, needs.span.start, needs.span.end, &needed);
                errors.push(with_fix(err, vec![edit]));
            }
            let required = req.get(&(sig.module, sig.name.clone())).cloned().unwrap_or_default();
            for (k, (c, sp)) in known.iter().enumerate() {
                if required.contains(c) {
                    continue;
                }
                let edit;
                let needed;
                if known.len() == 1 {
                    let text = &sources.file(file).text.as_bytes();
                    let start = if needs.span.start > 0 && text.get(needs.span.start - 1) == Some(&b' ') {
                        needs.span.start - 1
                    } else {
                        needs.span.start
                    };
                    edit = make_edit(sources, file, start, needs.span.end, "");
                    needed = String::new();
                } else if k + 1 < known.len() {
                    let next_start = known[k + 1].1.start;
                    edit = make_edit(sources, file, sp.start, next_start, "");
                    let rem: Vec<String> = known.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, (n, _))| n.clone()).collect();
                    needed = format!("needs {{ {} }}", rem.join(", "));
                } else {
                    let prev_end = known[k - 1].1.end;
                    edit = make_edit(sources, file, prev_end, sp.end, "");
                    let rem: Vec<String> = known.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, (n, _))| n.clone()).collect();
                    needed = format!("needs {{ {} }}", rem.join(", "));
                }
                let err = make_error(sources, "KRV-E205", &needs.span, &clause_src, &needed, &[("fn", &sig.name), ("cap", c)]);
                errors.push(with_fix(err, vec![edit]));
            }
        }
    }

    for key in &all_keys {
        let req_caps = req.get(key).cloned().unwrap_or_default();
        let decl_list = declared.get(key).cloned().unwrap_or_default();
        let decl_caps: HashSet<String> = decl_list.iter().cloned().collect();
        for cap in CAPS {
            if !req_caps.contains(cap) || decl_caps.contains(cap) {
                continue;
            }
            let calls = uses.fn_calls.get(key).cloned().unwrap_or_default();
            let has_deeper = calls.iter().any(|c| {
                req.get(c).map(|r| r.contains(cap)).unwrap_or(false)
                    && !declared.get(c).map(|d| d.iter().any(|x| x == cap)).unwrap_or(false)
            });
            if has_deeper {
                continue;
            }
            let sig_idx = sig_by_key[key];
            let sig = &fn_sigs[sig_idx];
            let mut callee_disp = String::new();
            for c in &calls {
                if let Some(d) = declared.get(c) {
                    if d.iter().any(|x| x == cap) {
                        callee_disp = c.1.clone();
                        break;
                    }
                }
            }
            if callee_disp.is_empty() {
                if let Some(ds) = uses.fn_direct.get(key) {
                    for d in ds {
                        if d.cap == *cap {
                            callee_disp = d.callee.clone();
                            break;
                        }
                    }
                }
            }
            if callee_disp.is_empty() {
                for c in &calls {
                    if req.get(c).map(|r| r.contains(cap)).unwrap_or(false) {
                        callee_disp = c.1.clone();
                        break;
                    }
                }
            }
            let mut edit_fns: Vec<Key> = Vec::new();
            let mut stackv: Vec<Key> = vec![key.clone()];
            let mut visited: HashSet<Key> = HashSet::new();
            while let Some(k) = stackv.pop() {
                if !visited.insert(k.clone()) {
                    continue;
                }
                let lacks = !declared.get(&k).map(|d| d.iter().any(|x| x == cap)).unwrap_or(false);
                if lacks {
                    edit_fns.push(k.clone());
                }
                if let Some(ps) = callers.get(&k) {
                    for p in ps {
                        let p_req = req.get(p).map(|r| r.contains(cap)).unwrap_or(false);
                        let p_lacks = !declared.get(p).map(|d| d.iter().any(|x| x == cap)).unwrap_or(false);
                        if p_req && p_lacks {
                            stackv.push(p.clone());
                        }
                    }
                }
            }
            let mut edits: Vec<Edit> = Vec::new();
            for k in &edit_fns {
                let si = sig_by_key[k];
                let s = &fn_sigs[si];
                let sf = modules[s.module].file;
                if let Some(n) = &s.needs {
                    let mut caps: Vec<String> = n
                        .caps
                        .iter()
                        .map(|(c, _)| c.clone())
                        .filter(|c| CAPS.contains(&c.as_str()))
                        .collect();
                    caps.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
                    caps.dedup();
                    if !caps.iter().any(|x| x == cap) {
                        caps.push(cap.to_string());
                    }
                    caps.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
                    let new_clause = format!("needs {{ {} }}", caps.join(", "));
                    edits.push(make_edit(sources, sf, n.span.start, n.span.end, &new_clause));
                } else {
                    let brace = &s.body_lbrace;
                    edits.push(make_edit(sources, sf, brace.start, brace.end, &format!("needs {{ {} }} {{", cap)));
                }
            }
            edits.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
            let (found, needed, place) = if let Some(n) = &sig.needs {
                let mut caps: Vec<String> = n
                    .caps
                    .iter()
                    .map(|(c, _)| c.clone())
                    .filter(|c| CAPS.contains(&c.as_str()))
                    .collect();
                caps.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
                caps.dedup();
                if !caps.iter().any(|x| x == cap) {
                    caps.push(cap.to_string());
                }
                caps.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
                (
                    sources.slice(&n.span),
                    format!("needs {{ {} }}", caps.join(", ")),
                    n.span.clone(),
                )
            } else {
                ("{".to_string(), format!("needs {{ {} }} {{", cap), sig.body_lbrace.clone())
            };
            let mut err = make_error(
                sources,
                "KRV-E204",
                &place,
                &found,
                &needed,
                &[("fn", &sig.name), ("callee", &callee_disp), ("cap", cap)],
            );
            err = with_fix(err, edits);
            errors.push(err);
        }
    }

    for tu in &uses.tests {
        let mut reqc: HashSet<String> = HashSet::new();
        for d in &tu.direct {
            reqc.insert(d.cap.clone());
        }
        for c in &tu.calls {
            if let Some(r) = req.get(c) {
                for cap in r {
                    reqc.insert(cap.clone());
                }
            }
        }
        if reqc.contains("net") {
            let found = "needs { net }".to_string();
            let err = make_error(sources, "KRV-E401", &tu.span, &found, "fakeable call or capability", &[("cap", "net")]);
            errors.push(err);
        }
    }
}

// @@APPEND@@
