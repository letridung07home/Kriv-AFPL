use std::collections::{HashMap, HashSet};

use crate::ast::{Error, Span, Type};

pub const JSON_TYPE_ID: i32 = 1;
pub const HTTP_REQUEST_ID: i32 = 2;
pub const HTTP_RESPONSE_ID: i32 = 3;
pub const FIRST_USER_TYPE_ID: i32 = 4;
pub const CAPS: [&str; 6] = ["console", "fs", "http", "net", "random", "time"];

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
    /// For each lambda expression id: the captured binding ids (free local
    /// bindings), in stable order. Codegen builds the closure env from this.
    pub lambda_captures: HashMap<u32, Vec<u32>>,
    /// Bindings captured by at least one lambda. The declaring function boxes
    /// these in shared heap cells.
    pub captured_bindings: HashSet<u32>,
}

impl TopItem {
    pub(super) fn is_type(&self) -> bool {
        matches!(self, TopItem::Type(_))
    }
}
