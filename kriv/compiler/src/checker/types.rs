use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use super::model::*;
pub(super) struct TypeResolver<'a> {
    pub(super) sources: &'a Sources,
    pub(super) infos: &'a [ModuleInfo],
    pub(super) type_defs: &'a [TypeDef],
    pub(super) errors: &'a mut Vec<Error>,
    pub(super) module: usize,
}

impl<'a> TypeResolver<'a> {
    pub(super) fn resolve(&mut self, te: &TypeExpr) -> Type {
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
        if let Some(kriv) = ts_type_name(name) {
            let found = self.sources.slice(span);
            let err = make_error(self.sources, "KRV-E341", span, &found, kriv, &[("type", name), ("needed", kriv)]);
            let edit = make_edit(self.sources, span.file, span.start, span.end, kriv);
            self.errors.push(with_fix(err, vec![edit]));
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

/// TypeScript base type names that map to one Kriv type.
fn ts_type_name(name: &str) -> Option<&'static str> {
    match name {
        "number" => Some("Int"),
        "string" => Some("String"),
        "boolean" => Some("Bool"),
        _ => None,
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

/// True when the type is or contains a function type (through lists, maps,
/// nullable, struct fields, or union payloads).
pub fn contains_fn(t: &Type, type_defs: &[TypeDef]) -> bool {
    fn walk(t: &Type, defs: &[TypeDef], seen: &mut Vec<i32>) -> bool {
        match t {
            Type::Fn(_) => true,
            Type::Nullable(inner) | Type::List(inner) | Type::Map(inner) => walk(inner, defs, seen),
            Type::Struct(id) | Type::Union(id) => {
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

impl Type {
    pub fn is_error(&self) -> bool {
        matches!(self, Type::Error)
    }
}
