use std::collections::{HashMap, HashSet};

use crate::ast::{Error, FieldDecl, Span, Type, TypeDeclKind, TypeExpr};

pub const JSON_TYPE_ID: i32 = 1;
pub const HTTP_REQUEST_ID: i32 = 2;
pub const HTTP_RESPONSE_ID: i32 = 3;
pub const FIRST_USER_TYPE_ID: i32 = 4;
pub const CAPS: [&str; 6] = ["console", "fs", "http", "net", "random", "time"];
pub const GENERIC_INSTANCE_LIMIT: usize = 64;

pub fn cap_rank(c: &str) -> usize {
    CAPS.iter().position(|x| *x == c).unwrap_or(99)
}

/// The declared capabilities of a function: known capabilities, unique, in
/// canonical order. Used for named function values and lambda inference.
pub fn declared_caps(needs: &Option<NeedsInfo>) -> Vec<String> {
    let mut caps: Vec<String> = Vec::new();
    if let Some(n) = needs {
        for (c, _) in &n.caps {
            if CAPS.contains(&c.as_str()) && !caps.contains(c) {
                caps.push(c.clone());
            }
        }
    }
    caps.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
    caps
}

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
    /// Declaration name for a generic instance, or the type name itself.
    pub base_name: String,
    /// Index into `Env::generic_types`, or -1 for a non-instance type.
    pub decl_idx: i32,
    /// Concrete or symbolic type arguments of a generic instance.
    pub type_args: Vec<Type>,
    /// Module that declares the type.
    pub module: usize,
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
    GenericType(usize), // index into generic_types
    Alias(usize),       // index into aliases
    Interface(usize),   // index into interfaces
}

impl TopItem {
    pub fn is_type(&self) -> bool {
        matches!(self, TopItem::Type(_) | TopItem::GenericType(_) | TopItem::Alias(_))
    }

    pub fn is_type_like(&self) -> bool {
        matches!(
            self,
            TopItem::Type(_) | TopItem::GenericType(_) | TopItem::Alias(_) | TopItem::Interface(_)
        )
    }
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
pub struct BoundInfo {
    pub interface: usize,
    pub interface_span: Span,
    pub args: Vec<Type>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct GenericParam {
    pub name: String,
    pub name_span: Span,
    pub id: u32,
    pub bound: Option<BoundInfo>,
}

#[derive(Clone, Debug)]
pub struct FnSig {
    pub module: usize,
    pub name: String,
    pub name_span: Span,
    pub params: Vec<(String, Type)>,
    pub ret: Option<Type>,
    pub needs: Option<NeedsInfo>,
    pub span: Span,
    pub body_lbrace: Span,
    pub has_body: bool,
    pub type_params: Vec<GenericParam>,
}

impl FnSig {
    pub fn is_generic(&self) -> bool {
        !self.type_params.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct GenericTypeDecl {
    pub module: usize,
    pub name: String,
    pub name_span: Span,
    pub span: Span,
    pub params: Vec<String>,
    pub param_ids: Vec<u32>,
    pub kind: TypeDeclKind,
    pub template_fields: Vec<(String, Type)>,
    pub template_variants: Vec<VariantInfo>,
    pub instances: Vec<(Vec<Type>, i32)>,
    pub concrete_count: usize,
    pub validated: bool,
    pub validating: bool,
    pub cap_reported: bool,
}

#[derive(Clone, Debug)]
pub struct AliasDecl {
    pub module: usize,
    pub name: String,
    pub name_span: Span,
    pub span: Span,
    pub params: Vec<String>,
    pub param_ids: Vec<u32>,
    pub target: TypeExpr,
    pub resolved: Option<Type>,
    pub validated: bool,
    pub cyclic: bool,
}

#[derive(Clone, Debug)]
pub struct InterfaceDeclInfo {
    pub module: usize,
    pub name: String,
    pub name_span: Span,
    pub span: Span,
    pub params: Vec<String>,
    pub param_ids: Vec<u32>,
    pub fields_raw: Vec<FieldDecl>,
    pub fields: Vec<(String, Type)>,
    pub validated: bool,
}

#[derive(Clone, Debug)]
pub struct FnInstance {
    pub sig_idx: usize,
    pub type_args: Vec<Type>,
}

#[derive(Clone, Debug)]
pub struct FnTemplateCall {
    pub callee_sig: usize,
    pub type_args: Vec<Type>,
    pub place: Span,
}

#[derive(Clone, Debug)]
pub struct TestInfo {
    pub name: String,
    pub span: Span,
    pub body_lbrace: Span,
}

#[derive(Clone, Debug, Default)]
pub struct ModuleInfo {
    pub file: usize,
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

#[derive(Clone, Debug, Default)]
pub struct Env {
    pub infos: Vec<ModuleInfo>,
    pub type_defs: Vec<TypeDef>,
    pub generic_types: Vec<GenericTypeDecl>,
    pub aliases: Vec<AliasDecl>,
    pub interfaces: Vec<InterfaceDeclInfo>,
    pub fn_sigs: Vec<FnSig>,
    pub fn_instances: Vec<FnInstance>,
    pub fn_templates: HashMap<usize, Vec<FnTemplateCall>>,
    pub fn_cap_reported: HashSet<usize>,
    pub param_names: HashMap<u32, String>,
    pub next_param_id: u32,
    /// Index of the built-in `Result` generic type declaration in v1 mode.
    pub result_idx: Option<usize>,
}

impl Env {
    pub fn new_param(&mut self, name: &str) -> u32 {
        let id = self.next_param_id;
        self.next_param_id += 1;
        self.param_names.insert(id, name.to_string());
        id
    }

    pub fn type_display(&self, t: &Type) -> String {
        let defs = &self.type_defs;
        let pnames = &self.param_names;
        t.display_ext(
            &|id| defs.get(id as usize).map(|d| d.name.clone()).unwrap_or_else(|| "?".to_string()),
            &|p| pnames.get(&p).cloned().unwrap_or_else(|| format!("T{}", p)),
        )
    }

    pub fn bound_text(&self, bound: &BoundInfo) -> String {
        let iface = match self.interfaces.get(bound.interface) {
            Some(i) => i,
            None => return "?".to_string(),
        };
        if bound.args.is_empty() {
            iface.name.clone()
        } else {
            let args: Vec<String> = bound.args.iter().map(|a| self.type_display(a)).collect();
            format!("{}<{}>", iface.name, args.join(", "))
        }
    }

    pub fn find_fn_instance(&self, sig_idx: usize, args: &[Type]) -> Option<usize> {
        self.fn_instances
            .iter()
            .position(|i| i.sig_idx == sig_idx && i.type_args.as_slice() == args)
    }

    pub fn type_display_for_args(&self, base: &str, args: &[Type]) -> String {
        if args.is_empty() {
            base.to_string()
        } else {
            let parts: Vec<String> = args.iter().map(|a| self.type_display(a)).collect();
            format!("{}<{}>", base, parts.join(", "))
        }
    }
}

pub struct CheckOutput {
    pub errors: Vec<Error>,
    pub type_defs: Vec<TypeDef>,
    pub fn_sigs: Vec<FnSig>,
    pub infos: Vec<ModuleInfo>,
    pub fn_instances: Vec<FnInstance>,
    /// For each lambda expression id: the captured binding ids (free local
    /// bindings), in stable order. Codegen builds the closure env from this.
    pub lambda_captures: HashMap<u32, Vec<u32>>,
    /// Bindings captured by at least one lambda. The declaring function boxes
    /// these in shared heap cells.
    pub captured_bindings: HashSet<u32>,
}
