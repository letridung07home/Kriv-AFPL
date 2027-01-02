//! AST and shared source types for the Kriv compiler.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct SourceFile {
    pub display: String,
    pub path: PathBuf,
    pub text: String,
    pub line_starts: Vec<usize>,
}

impl SourceFile {
    pub fn new(display: String, path: PathBuf, text: String) -> SourceFile {
        let mut line_starts = vec![0usize];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        SourceFile { display, path, text, line_starts }
    }

    /// 1-based line and column (column in Unicode scalars).
    pub fn pos(&self, offset: usize) -> (u32, u32) {
        let offset = offset.min(self.text.len());
        let idx = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let line_start = self.line_starts[idx];
        let col = self.text[line_start..offset].chars().count() as u32 + 1;
        (idx as u32 + 1, col)
    }

    pub fn line_text(&self, line: u32) -> &str {
        let idx = (line as usize).saturating_sub(1);
        let start = *self.line_starts.get(idx).unwrap_or(&0);
        let end = self
            .line_starts
            .get(idx + 1)
            .map(|&e| e.saturating_sub(1))
            .unwrap_or(self.text.len());
        let text = &self.text[start..end.min(self.text.len())];
        text.strip_suffix('\r').unwrap_or(text)
    }
}

#[derive(Clone, Debug)]
pub struct Sources {
    pub files: Vec<SourceFile>,
}

impl Sources {
    pub fn new() -> Sources {
        Sources { files: Vec::new() }
    }
    pub fn add(&mut self, display: String, path: PathBuf, text: String) -> usize {
        self.files.push(SourceFile::new(display, path, text));
        self.files.len() - 1
    }
    pub fn file(&self, id: usize) -> &SourceFile {
        &self.files[id]
    }
    pub fn slice(&self, span: &Span) -> String {
        if span.file >= self.files.len() {
            return String::new();
        }
        let f = &self.files[span.file];
        let s = span.start.min(f.text.len());
        let e = span.end.min(f.text.len()).max(s);
        f.text[s..e].to_string()
    }
    pub fn pos(&self, span: &Span) -> (u32, u32) {
        self.files[span.file].pos(span.start)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Span {
    pub file: usize,
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(file: usize, start: usize, end: usize) -> Span {
        Span { file, start, end }
    }
}

#[derive(Clone, Debug)]
pub struct Edit {
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub old: String,
    pub new: String,
    // byte offset in the source file, for applying patches
    pub file_index: usize,
    pub start: usize,
    pub end: usize,
    pub needs_leading_newline: bool,
}

#[derive(Clone, Debug)]
pub struct Error {
    pub code: String,
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub state: String,
    pub message: String,
    pub found: String,
    pub needed: String,
    pub fix: Option<Vec<Edit>>,
}

impl Error {
    pub fn to_json(&self) -> String {
        let mut s = String::from("{");
        s.push_str(&format!("\"code\":{}", json_str(&self.code)));
        s.push_str(&format!(",\"file\":{}", json_str(&self.file)));
        s.push_str(&format!(",\"line\":{}", self.line));
        s.push_str(&format!(",\"column\":{}", self.column));
        s.push_str(&format!(",\"state\":{}", json_str(&self.state)));
        s.push_str(&format!(",\"message\":{}", json_str(&self.message)));
        s.push_str(&format!(",\"found\":{}", json_str(&self.found)));
        s.push_str(&format!(",\"needed\":{}", json_str(&self.needed)));
        if let Some(edits) = &self.fix {
            s.push_str(",\"fix\":[");
            for (i, e) in edits.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                s.push_str("{");
                s.push_str(&format!("\"file\":{}", json_str(&e.file)));
                s.push_str(&format!(",\"line\":{}", e.line));
                s.push_str(&format!(",\"column\":{}", e.column));
                s.push_str(&format!(",\"old\":{}", json_str(&e.old)));
                s.push_str(&format!(",\"new\":{}", json_str(&e.new)));
                s.push_str("}");
            }
            s.push(']');
        }
        s.push('}');
        s
    }

    pub fn text(&self) -> String {
        let state = self.state.clone();
        let mut s = format!("{}  {}:{}:{}  state: {}\n", self.code, self.file, self.line, self.column, state);
        s.push_str(&format!("  {}\n", self.message));
        s.push_str(&format!("  found: {}\n", self.found));
        s.push_str(&format!("  needed: {}\n", self.needed));
        if let Some(edits) = &self.fix {
            for e in edits {
                if e.new.is_empty() {
                    s.push_str(&format!("  fix:    {}:{}:{}  delete `{}`\n", e.file, e.line, e.column, e.old));
                } else {
                    s.push_str(&format!(
                        "  fix:    {}:{}:{}  replace `{}` with `{}`\n",
                        e.file, e.line, e.column, e.old, e.new
                    ));
                }
            }
        }
        s
    }
}

pub fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnType {
    pub params: Vec<Type>,
    pub ret: Option<Box<Type>>,
    /// Canonical order, empty when pure.
    pub needs: Vec<String>,
}

impl FnType {
    pub fn display(&self, names: &dyn Fn(i32) -> String) -> String {
        self.display_ext(names, &|p| format!("T{}", p))
    }

    pub fn display_ext(&self, names: &dyn Fn(i32) -> String, pnames: &dyn Fn(u32) -> String) -> String {
        let ps: Vec<String> = self.params.iter().map(|p| p.display_ext(names, pnames)).collect();
        let mut s = format!("fn({})", ps.join(", "));
        if let Some(r) = &self.ret {
            let rs = match r.as_ref() {
                Type::Fn(_) if !self.needs.is_empty() => format!("({})", r.display_ext(names, pnames)),
                _ => r.display_ext(names, pnames),
            };
            s.push_str(" -> ");
            s.push_str(&rs);
        }
        if !self.needs.is_empty() {
            s.push_str(&format!(" needs {{ {} }}", self.needs.join(", ")));
        }
        s
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Error,
    Int,
    Float,
    Bool,
    String,
    Null,
    Json,
    List(Box<Type>),
    Map(Box<Type>),
    Struct(i32),
    Union(i32),
    HttpRequest,
    HttpResponse,
    Tcp,
    Nullable(Box<Type>),
    Fn(FnType),
    /// Symbolic type parameter (generic body checking and templates).
    Param(u32),
}

impl Type {
    pub fn display(&self, names: &dyn Fn(i32) -> String) -> String {
        self.display_ext(names, &|p| format!("T{}", p))
    }

    pub fn display_ext(&self, names: &dyn Fn(i32) -> String, pnames: &dyn Fn(u32) -> String) -> String {
        match self {
            Type::Error => "?".to_string(),
            Type::Int => "Int".to_string(),
            Type::Float => "Float".to_string(),
            Type::Bool => "Bool".to_string(),
            Type::String => "String".to_string(),
            Type::Null => "Null".to_string(),
            Type::Json => "Json".to_string(),
            Type::List(t) => format!("[{}]", t.display_ext(names, pnames)),
            Type::Map(t) => format!("Map<{}>", t.display_ext(names, pnames)),
            Type::Struct(id) | Type::Union(id) => names(*id),
            Type::HttpRequest => "HttpRequest".to_string(),
            Type::HttpResponse => "HttpResponse".to_string(),
            Type::Tcp => "Tcp".to_string(),
            Type::Nullable(t) => match t.as_ref() {
                Type::Fn(f) if f.ret.is_some() => format!("({}) | Null", f.display_ext(names, pnames)),
                _ => format!("{} | Null", t.display_ext(names, pnames)),
            },
            Type::Fn(f) => f.display_ext(names, pnames),
            Type::Param(p) => pnames(*p),
        }
    }
}

pub fn unwrap_nullable(t: &Type) -> Option<&Type> {
    match t {
        Type::Nullable(inner) => Some(inner),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct Program {
    pub file: usize,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug)]
pub enum Item {
    Import(ImportDecl),
    Type(TypeDecl),
    Interface(InterfaceDecl),
    Fn(FnDecl),
    Test(TestDecl),
}

#[derive(Clone, Debug)]
pub struct ImportDecl {
    pub names: Vec<NameRef>,
    pub path: String,
    pub path_raw: String,
    pub path_span: Span,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct NameRef {
    pub name: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeParamDecl {
    pub name: String,
    pub name_span: Span,
    pub bound: Option<BoundDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundDecl {
    pub name: String,
    pub name_span: Span,
    pub args: Vec<TypeExpr>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct TypeDecl {
    pub name: String,
    pub name_span: Span,
    pub type_params: Vec<TypeParamDecl>,
    pub span: Span,
    pub kind: TypeDeclKind,
}

#[derive(Clone, Debug)]
pub struct InterfaceDecl {
    pub name: String,
    pub name_span: Span,
    pub type_params: Vec<TypeParamDecl>,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum TypeDeclKind {
    Struct(Vec<FieldDecl>),
    Union(Vec<VariantDecl>),
    Alias(TypeExpr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldDecl {
    pub name: String,
    pub name_span: Span,
    pub ty: TypeExpr,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct VariantDecl {
    pub name: String,
    pub name_span: Span,
    pub payload: PayloadDecl,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PayloadDecl {
    Unit,
    Tuple(Vec<TypeExpr>),
    Named(Vec<FieldDecl>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeExpr {
    pub kind: TypeExprKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeExprKind {
    Named(String),
    Generic { name: String, name_span: Span, args: Vec<TypeExpr> },
    List(Box<TypeExpr>),
    Map(Vec<TypeExpr>),
    Nullable(Box<TypeExpr>),
    Union(Vec<TypeExpr>),
    Fn { params: Vec<TypeExpr>, ret: Option<Box<TypeExpr>>, needs: Option<NeedsClause> },
    Error,
}

#[derive(Clone, Debug)]
pub struct FnDecl {
    pub name: String,
    pub name_span: Span,
    pub type_params: Vec<TypeParamDecl>,
    pub params: Vec<Param>,
    pub ret: Option<TypeExpr>,
    pub needs: Option<NeedsClause>,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub span: Span,
    pub ty: TypeExpr,
    pub binding: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NeedsClause {
    pub caps: Vec<CapRef>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CapRef {
    pub name: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct TestDecl {
    pub name: String,
    pub name_span: Span,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
    pub lbrace: Span,
    pub rbrace: Span,
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    Let {
        name: String,
        name_span: Span,
        binding: u32,
        ty: Option<TypeExpr>,
        init: Expr,
    },
    Assign {
        target: Expr,
        value: Expr,
    },
    Expr(Expr),
    If {
        cond: Expr,
        then_block: Block,
        else_branch: Option<ElseBranch>,
    },
    For {
        var: Option<(String, Span, u32)>,
        iter: ForIter,
        body: Block,
    },
    While {
        cond: Expr,
        body: Block,
    },
    Break,
    Continue,
    Return(Option<Expr>),
    Fail(Expr),
    Match {
        scrutinee: Expr,
        arms: Vec<MatchArm>,
    },
    Expect {
        expr: Expr,
    },
    ExpectFail {
        expr: Expr,
        msg: Expr,
    },
}

#[derive(Clone, Debug)]
pub enum ElseBranch {
    Block(Block),
    If(Box<Stmt>),
}

#[derive(Clone, Debug)]
pub enum ForIter {
    Range { start: Expr, end: Expr, op_span: Span },
    List(Expr),
}

#[derive(Clone, Debug)]
pub struct MatchArm {
    pub pat: Pat,
    pub body: ArmBody,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum ArmBody {
    Expr(Expr),
    Block(Block),
}

#[derive(Clone, Debug)]
pub struct Pat {
    pub kind: PatKind,
    pub span: Span,
}

#[derive(Clone, Debug, Default)]
pub struct PatRes {
    pub type_id: i32,
    pub variant: i32,
    pub field_order: Vec<usize>,
    pub named: bool,
}

#[derive(Clone, Debug)]
pub enum PatKind {
    Wildcard,
    Binding { name: String, binding: u32 },
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Null,
    Variant {
        ty: String,
        ty_span: Span,
        variant: String,
        variant_span: Span,
        payload: PatPayload,
        res: PatRes,
    },
}

#[derive(Clone, Debug)]
pub enum PatPayload {
    Unit,
    Tuple(Vec<Pat>),
    Named(Vec<(String, Span, Pat)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Res {
    None,
    Local(u32),
    FnRef(usize, String),
    BuiltinFn(String),
    Stdlib(String),
    Namespace(String),
    TypeName(String),
    VariantUnit(i32, i32),
    VariantCall(i32, i32, String), // type_id, variant, form: "unit" | "tuple" | "named"
    FieldGet(i32, bool),           // index, is_variant
    BoundField(String),            // interface bound field by name
    GenericCall { sig_idx: usize, type_args: Vec<Type> },
    GenericFnRef { sig_idx: usize, type_args: Vec<Type> },
    Method(String),
    FnCall,
    SafeFieldFnCall(i32),
    StructLit { type_id: i32, order: Vec<usize> },
    VariantLit { type_id: i32, variant: i32, order: Vec<usize> },
    Fake(String),
    ListGet,
    StrIndex,
    /// `try expr`: the id is the enclosing boundary's declared Result type.
    Try(i32),
    Error,
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub id: u32,
    pub kind: ExprKind,
    pub span: Span,
    pub ty: Type,
    pub res: Res,
}

#[derive(Clone, Debug)]
pub struct VariantLitPayload {
    pub kind: VariantLitKind,
    pub order: Vec<usize>,
}

#[derive(Clone, Debug)]
pub enum VariantLitKind {
    Unit,
    Tuple(Vec<Expr>),
    Named(Vec<(String, Span, Expr)>),
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Int(i64),
    IntBad,
    Float(f64),
    Str(String),
    Bool(bool),
    Null,
    List(Vec<Expr>),
    Map(Vec<(String, Span, Expr)>),
    Name(String),
    Try { kw_span: Span, expr: Box<Expr> },
    Unary { op: UnOp, expr: Box<Expr> },
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> },
    Call { callee: Box<Expr>, args: Vec<Expr> },
    Index { base: Box<Expr>, index: Box<Expr> },
    Field { base: Box<Expr>, name: String, member_span: Span },
    SafeField { base: Box<Expr>, name: String, member_span: Span },
    SafeIndex { base: Box<Expr>, index: Box<Expr> },
    SafeCall { base: Box<Expr>, name: String, member_span: Span, args: Vec<Expr> },
    Coalesce { left: Box<Expr>, right: Box<Expr> },
    Cond { cond: Box<Expr>, then_expr: Box<Expr>, else_expr: Box<Expr> },
    GenericName { name: String, name_span: Span, type_args: Vec<TypeExpr> },
    StructLit { name: String, name_span: Span, type_args: Vec<TypeExpr>, fields: Vec<(String, Span, Expr)> },
    VariantLit { ty: String, ty_span: Span, type_args: Vec<TypeExpr>, variant: String, variant_span: Span, payload: VariantLitPayload },
    Match { scrutinee: Box<Expr>, arms: Vec<MatchArm> },
    Lambda(LambdaExpr),
    Paren(Box<Expr>),
    Error,
}

#[derive(Clone, Debug)]
pub struct LambdaParam {
    pub name: String,
    pub name_span: Span,
    pub ty: TypeExpr,
    pub binding: u32,
}

#[derive(Clone, Debug)]
pub struct LambdaExpr {
    pub params: Vec<LambdaParam>,
    pub ret: Option<TypeExpr>,
    pub body: Block,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinOp {
    pub fn text(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "and",
            BinOp::Or => "or",
        }
    }
}
