//! C code generator. Emits C11 that links against the Kriv runtime static library.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::ast::*;
use crate::checker::{FnSig, TypeDef};
use crate::loader::Module;

pub enum GenMode<'a> {
    Run,
    Test(&'a [(usize, usize, String, String, u32)]), // module, item index, name, file, line
}

struct Cg<'a> {
    sources: &'a Sources,
    modules: &'a [Module],
    fn_sigs: &'a [FnSig],
    type_defs: &'a [TypeDef],
    sig_by_key: HashMap<(usize, String), usize>,
    tmp: u32,
    out: String,
}

pub fn generate(sources: &Sources, modules: &[Module], fn_sigs: &[FnSig], type_defs: &[TypeDef], mode: &GenMode) -> Result<String, String> {
    let mut sig_by_key = HashMap::new();
    for (i, s) in fn_sigs.iter().enumerate() {
        sig_by_key.insert((s.module, s.name.clone()), i);
    }
    let mut cg = Cg {
        sources,
        modules,
        fn_sigs,
        type_defs,
        sig_by_key,
        tmp: 0,
        out: String::new(),
    };
    cg.emit_all(mode);
    Ok(cg.out)
}

fn c_string(s: &str) -> String {
    let mut out = String::from("\"");
    for b in s.bytes() {
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            0x20..=0x7e => out.push(b as char),
            _ => {
                out.push_str(&format!("\\{:03o}", b));
            }
        }
    }
    out.push('"');
    out
}

fn c_fn_name(module: usize, name: &str) -> String {
    format!("kfn_m{}_{}", module, name)
}

fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

impl<'a> Cg<'a> {
    fn line(&self, span: &Span) -> u32 {
        if span.file < self.sources.files.len() {
            self.sources.pos(span).0
        } else {
            0
        }
    }

    fn new_tmp(&mut self) -> String {
        let t = format!("_t{}", self.tmp);
        self.tmp += 1;
        t
    }

    fn keep(&self, expr: &str) -> String {
        format!("kriv_keep(&_t, {})", expr)
    }

    fn sig_of(&self, module: usize, name: &str) -> Option<&FnSig> {
        self.sig_by_key.get(&(module, name.to_string())).map(|i| &self.fn_sigs[*i])
    }

    fn emit_all(&mut self, mode: &GenMode) {
        self.out.push_str("#include \"kriv_runtime.h\"\n#include <string.h>\n#include <stdio.h>\n\n");
        self.emit_type_info();
        // Prototypes
        for (mi, module) in self.modules.iter().enumerate() {
            if matches!(mode, GenMode::Test(_)) {
                for (ti, _) in module.program.items.iter().enumerate() {
                    if let Item::Test(_) = module.program.items[ti] {
                        let _ = ti;
                    }
                }
            }
            for (sig_idx, sig) in self.fn_sigs.iter().enumerate() {
                let _ = sig_idx;
                if sig.module == mi {
                    let cname = c_fn_name(mi, &sig.name);
                    let params: Vec<String> = sig.params.iter().map(|_| "KVal".to_string()).collect();
                    let ps = if params.is_empty() { "void".to_string() } else { params.join(", ") };
                    if sig.ret.is_some() {
                        self.out.push_str(&format!("static KVal {}({});\n", cname, ps));
                    } else {
                        self.out.push_str(&format!("static void {}({});\n", cname, ps));
                    }
                }
            }
        }
        self.out.push('\n');
        if let GenMode::Test(tests) = mode {
            for (mi, ii, _, _, _) in tests.iter() {
                self.out.push_str(&format!("static void ktest_m{}_i{}(void);\n", mi, ii));
            }
            self.out.push('\n');
        }
        // Function definitions
        for (mi, module) in self.modules.iter().enumerate() {
            for item in module.program.items.iter() {
                if let Item::Fn(fd) = item {
                    self.emit_fn(mi, fd);
                }
            }
        }
        if let GenMode::Test(tests) = mode {
            for (mi, ii, _, _, _) in tests.iter() {
                if let Item::Test(td) = &self.modules[*mi].program.items[*ii] {
                    self.emit_test_fn(*mi, *ii, td);
                }
            }
            self.emit_test_main(tests);
        } else {
            self.emit_run_main();
        }
    }

    fn emit_type_info(&mut self) {
        let defs = self.type_defs;
        let mut rows: Vec<String> = Vec::new();
        for def in defs.iter().skip(1) {
            let pfx = format!("kt{}", def.id);
            let dname = format!("{}{}", pfx, sanitize(&def.name));
            let name_s = c_string(&def.name);
            if def.kind == crate::checker::TypeKind::Struct {
                let fields_ptr = if def.fields.is_empty() {
                    "NULL".to_string()
                } else {
                    let items: Vec<String> = def.fields.iter().map(|(n, _)| c_string(n)).collect();
                    self.out.push_str(&format!("static const char* const kf_{}[] = {{ {} }};\n", dname, items.join(", ")));
                    format!("kf_{}", dname)
                };
                rows.push(format!("{{ {}, {}, {}, {}, 0, NULL, NULL, NULL, NULL }}", def.id, name_s, def.fields.len(), fields_ptr));
            } else {
                let variants_ptr = if def.variants.is_empty() {
                    "NULL".to_string()
                } else {
                    let items: Vec<String> = def.variants.iter().map(|v| c_string(&v.name)).collect();
                    self.out.push_str(&format!("static const char* const kv_{}[] = {{ {} }};\n", dname, items.join(", ")));
                    format!("kv_{}", dname)
                };
                let kinds: Vec<String> = def.variants.iter().map(|v| v.payload.to_string()).collect();
                self.out.push_str(&format!("static const int32_t kk_{}[] = {{ {} }};\n", dname, kinds.join(", ")));
                let nfs: Vec<String> = def.variants.iter().map(|v| v.fields.len().to_string()).collect();
                self.out.push_str(&format!("static const int32_t kn_{}[] = {{ {} }};\n", dname, nfs.join(", ")));
                let mut arr_names: Vec<String> = Vec::new();
                for (vi, v) in def.variants.iter().enumerate() {
                    if v.fields.is_empty() {
                        arr_names.push("NULL".to_string());
                    } else {
                        let items: Vec<String> = v.fields.iter().map(|(n, _)| c_string(n)).collect();
                        let arrn = format!("kvf_{}_{}", dname, vi);
                        self.out.push_str(&format!("static const char* const {}[] = {{ {} }};\n", arrn, items.join(", ")));
                        arr_names.push(arrn);
                    }
                }
                self.out.push_str(&format!("static const char* const* const kvfs_{}[] = {{ {} }};\n", dname, arr_names.join(", ")));
                rows.push(format!(
                    "{{ {}, {}, 0, NULL, {}, {}, kk_{}, kn_{}, kvfs_{} }}",
                    def.id,
                    name_s,
                    def.variants.len(),
                    variants_ptr,
                    dname,
                    dname,
                    dname
                ));
            }
        }
        self.out.push_str("static const KTypeInfo ktypes[] = {\n");
        for r in rows {
            self.out.push_str("  ");
            self.out.push_str(&r);
            self.out.push_str(",\n");
        }
        self.out.push_str("};\n");
        let ntypes = defs.len() - 1;
        self.out
            .push_str(&format!("const KProgramInfo kriv_program_info = {{ {}, ktypes }};\n\n", ntypes));
    }

    fn emit_fn(&mut self, mi: usize, fd: &FnDecl) {
        let sig = match self.sig_of(mi, &fd.name) {
            Some(s) => s.clone(),
            None => return,
        };
        let cname = c_fn_name(mi, &fd.name);
        let params: Vec<String> = fd.params.iter().map(|p| format!("KVal v{}", p.binding)).collect();
        let ps = if params.is_empty() { "void".to_string() } else { params.join(", ") };
        let ret_c = if sig.ret.is_some() { "KVal" } else { "void" };
        self.out.push_str(&format!("static {} {}({}) {{\n", ret_c, cname, ps));
        self.out.push_str("  KTemps _t = {0};\n");
        self.out.push_str(&format!("  kriv_enter({});\n", c_string(&fd.name)));
        if sig.ret.is_some() {
            self.out.push_str("  KVal _r = KNull();\n");
        }
        let mut body = String::new();
        for stmt in &fd.body.stmts {
            self.emit_stmt(stmt, &mut body);
        }
        self.out.push_str(&body);
        self.out.push_str("_exit:\n");
        self.out.push_str("  kriv_leave();\n");
        if sig.ret.is_some() {
            self.out.push_str("  kriv_retain(_r);\n");
        }
        self.out.push_str("  kriv_temps_release(&_t);\n");
        if sig.ret.is_some() {
            self.out.push_str("  return _r;\n");
        }
        self.out.push_str("}\n\n");
    }

    fn emit_test_fn(&mut self, mi: usize, ii: usize, td: &TestDecl) {
        let cname = format!("ktest_m{}_i{}", mi, ii);
        self.out.push_str(&format!("static void {}(void) {{\n", cname));
        self.out.push_str("  KTemps _t = {0};\n");
        self.out.push_str(&format!("  kriv_enter({});\n", c_string(&td.name)));
        let mut body = String::new();
        for stmt in &td.body.stmts {
            self.emit_stmt(stmt, &mut body);
        }
        self.out.push_str(&body);
        self.out.push_str("_exit:\n");
        self.out.push_str("  kriv_leave();\n");
        self.out.push_str("  kriv_temps_release(&_t);\n");
        self.out.push_str("}\n\n");
    }

    fn emit_run_main(&mut self) {
        let main_sig = self.sig_of(0, "main");
        let cname = match main_sig {
            Some(s) if s.ret.is_none() => c_fn_name(0, "main"),
            _ => "NULL".to_string(),
        };
        self.out.push_str("int main(void) {\n");
        self.out.push_str("  jmp_buf jb;\n");
        self.out.push_str("  kriv_push_handler(&jb);\n");
        self.out.push_str("  if (setjmp(jb) == 0) {\n");
        self.out.push_str(&format!("    {}();\n", cname));
        self.out.push_str("    kriv_pop_handler();\n");
        self.out.push_str("    return 0;\n");
        self.out.push_str("  }\n");
        self.out.push_str("  kriv_pop_handler();\n");
        self.out.push_str("  return kriv_report_runtime_error();\n");
        self.out.push_str("}\n");
    }

    fn emit_test_main(&mut self, tests: &[(usize, usize, String, String, u32)]) {
        if tests.is_empty() {
            self.out.push_str("static const KTestDesc ktests[1] = {{ \"\", \"\", 0, NULL }};\n");
            self.out.push_str("static const int ktest_count = 0;\n");
        } else {
            self.out.push_str("static const KTestDesc ktests[] = {\n");
            for (mi, ii, name, file, line) in tests {
                self.out.push_str(&format!(
                    "  {{ {}, {}, {}, ktest_m{}_i{} }},\n",
                    c_string(name),
                    c_string(file),
                    line,
                    mi,
                    ii
                ));
            }
            self.out.push_str("};\n");
            self.out.push_str(&format!("static const int ktest_count = {};\n", tests.len()));
        }
        self.out.push_str(
            r#"int main(int argc, char** argv) {
  int json = (argc > 1 && strcmp(argv[1], "--json") == 0);
  return kriv_run_tests(ktests, ktest_count, json);
}
"#,
        );
    }
}

fn bin_op_c(op: BinOp) -> &'static str {
    match op {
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
        BinOp::And => "&&",
        BinOp::Or => "||",
    }
}

impl<'a> Cg<'a> {
    fn emit_stmt(&mut self, stmt: &Stmt, out: &mut String) {
        match &stmt.kind {
            StmtKind::Let { binding, init, .. } => {
                let v = self.emit_expr(init, out);
                let _ = writeln!(out, "  KVal v{} = {};", binding, v);
            }
            StmtKind::Assign { target, value } => {
                match &target.kind {
                    ExprKind::Name(_) => {
                        let v = self.emit_expr(value, out);
                        if let Res::Local(b) = target.res {
                            let _ = writeln!(out, "  v{} = {};", b, v);
                        }
                    }
                    ExprKind::Field { base, .. } => {
                        let b = self.emit_expr(base, out);
                        let v = self.emit_expr(value, out);
                        if let Res::FieldGet(idx, _) = target.res {
                            let _ = writeln!(out, "  kriv_struct_set({}, {}, {});", b, idx, v);
                        }
                    }
                    ExprKind::Index { base, index } => {
                        let b = self.emit_expr(base, out);
                        let i = self.emit_expr(index, out);
                        let v = self.emit_expr(value, out);
                        let line = self.line(&target.span);
                        let _ = writeln!(out, "  kriv_list_set({}, {}, {}, {});", b, i, v, line);
                    }
                    _ => {
                        let _ = self.emit_expr(value, out);
                    }
                }
            }
            StmtKind::Expr(e) => {
                if let ExprKind::Match { scrutinee, arms } = &e.kind {
                    self.emit_match(scrutinee, arms, None, false, out);
                } else {
                    let _ = self.emit_expr(e, out);
                }
            }
            StmtKind::If { cond, then_block, else_branch } => {
                let c = self.emit_expr(cond, out);
                let _ = writeln!(out, "  if (k_b({})) {{", c);
                for s in &then_block.stmts {
                    self.emit_stmt(s, out);
                }
                self.emit_else(else_branch, out);
                out.push_str("  }\n");
            }
            StmtKind::For { var, iter, body } => {
                let line = self.line(&stmt.span);
                match iter {
                    ForIter::Range { start, end, .. } => {
                        let sv = self.emit_expr(start, out);
                        let ev = self.emit_expr(end, out);
                        let s = self.new_tmp();
                        let e = self.new_tmp();
                        let ix = self.new_tmp();
                        let _ = writeln!(out, "  KVal {} = {};", s, sv);
                        let _ = writeln!(out, "  KVal {} = {};", e, ev);
                        let _ = writeln!(out, "  for (int64_t {} = k_i({}); {} < k_i({}); {}++) {{", ix, s, ix, e, ix);
                        if let Some((_, _, b)) = var {
                            let _ = writeln!(out, "    KVal v{} = KInt({});", b, ix);
                        }
                        for st in &body.stmts {
                            let mut inner = String::new();
                            self.emit_stmt(st, &mut inner);
                            for l in inner.lines() {
                                out.push_str("  ");
                                out.push_str(l);
                                out.push('\n');
                            }
                        }
                        out.push_str("  }\n");
                    }
                    ForIter::List(lst) => {
                        let lv = self.emit_expr(lst, out);
                        let l = self.new_tmp();
                        let n = self.new_tmp();
                        let ix = self.new_tmp();
                        let _ = writeln!(out, "  KVal {} = {};", l, lv);
                        let _ = writeln!(out, "  int64_t {} = k_i(kriv_list_len({}));", n, l);
                        let _ = writeln!(out, "  for (int64_t {} = 0; {} < {}; {}++) {{", ix, ix, n, ix);
                        if let Some((_, _, b)) = var {
                            let _ = writeln!(out, "    KVal v{} = {};", b, self.keep(&format!("kriv_list_get({}, KInt({}), {})", l, ix, line)));
                        }
                        for st in &body.stmts {
                            let mut inner = String::new();
                            self.emit_stmt(st, &mut inner);
                            for l in inner.lines() {
                                out.push_str("  ");
                                out.push_str(l);
                                out.push('\n');
                            }
                        }
                        out.push_str("  }\n");
                    }
                }
            }
            StmtKind::While { cond, body } => {
                out.push_str("  for (;;) {\n");
                let mut cond_code = String::new();
                let c = self.emit_expr(cond, &mut cond_code);
                for l in cond_code.lines() {
                    out.push_str("    ");
                    out.push_str(l);
                    out.push('\n');
                }
                let _ = writeln!(out, "    if (!k_b({})) {{ break; }}", c);
                for st in &body.stmts {
                    let mut inner = String::new();
                    self.emit_stmt(st, &mut inner);
                    for l in inner.lines() {
                        out.push_str("    ");
                        out.push_str(l);
                        out.push('\n');
                    }
                }
                out.push_str("  }\n");
            }
            StmtKind::Break => out.push_str("  break;\n"),
            StmtKind::Continue => out.push_str("  continue;\n"),
            StmtKind::Return(v) => {
                if let Some(e) = v {
                    let c = self.emit_expr(e, out);
                    let _ = writeln!(out, "  _r = {};", c);
                }
                out.push_str("  goto _exit;\n");
            }
            StmtKind::Fail(e) => {
                let c = self.emit_expr(e, out);
                let line = self.line(&stmt.span);
                let _ = writeln!(out, "  kriv_fail_msg({}, {});", c, line);
            }
            StmtKind::Match { scrutinee, arms } => {
                self.emit_match(scrutinee, arms, None, false, out);
            }
            StmtKind::Expect { expr } => {
                self.emit_expect(expr, &stmt.span, out);
            }
            StmtKind::ExpectFail { expr, msg } => {
                let line = self.line(&stmt.span);
                let msg_text = match &msg.kind {
                    ExprKind::Str(s) => s.clone(),
                    _ => String::new(),
                };
                let id = self.new_tmp();
                let _ = writeln!(out, "  {{ jmp_buf _fb{}; kriv_push_handler(&_fb{});", id, id);
                let _ = writeln!(out, "    if (setjmp(_fb{}) == 0) {{", id);
                let v = self.emit_expr(expr, out);
                let _ = writeln!(out, "      kriv_pop_handler();");
                let _ = writeln!(out, "      kriv_t_fail_none({}, {}, {});", v, line, c_string(&msg_text));
                let _ = writeln!(out, "    }} else {{");
                let _ = writeln!(out, "      kriv_pop_handler();");
                let _ = writeln!(out, "      kriv_t_check_fail({}, {});", line, c_string(&msg_text));
                let _ = writeln!(out, "    }}");
                let _ = writeln!(out, "  }}");
            }
        }
    }

    fn emit_else(&mut self, eb: &Option<ElseBranch>, out: &mut String) {
        match eb {
            None => {}
            Some(ElseBranch::Block(b)) => {
                out.push_str("  } else {\n");
                for s in &b.stmts {
                    self.emit_stmt(s, out);
                }
            }
            Some(ElseBranch::If(inner)) => {
                // Emit the nested `if` inside an `else` block, not as a C
                // `else if`. A condition can declare temporaries (calls,
                // string literals, short-circuit `and`/`or`); those must be
                // declared in the else block so they stay in scope for the
                // condition and its branches.
                out.push_str("  } else {\n");
                self.emit_stmt(inner, out);
            }
        }
    }

    fn emit_expect(&mut self, expr: &Expr, stmt_span: &Span, out: &mut String) {
        let line = self.line(stmt_span);
        let target = match &expr.kind {
            ExprKind::Paren(inner) => inner.as_ref(),
            _ => expr,
        };
        if let ExprKind::Binary { op: BinOp::Eq, left, right } = &target.kind {
            let l = self.emit_expr(left, out);
            let r = self.emit_expr(right, out);
            let _ = writeln!(out, "  kriv_t_expect_eq({}, {}, {});", l, r, line);
        } else if let ExprKind::Binary { op: BinOp::Ne, left, right } = &target.kind {
            let l = self.emit_expr(left, out);
            let r = self.emit_expr(right, out);
            let _ = writeln!(out, "  kriv_t_expect_ne({}, {}, {});", l, r, line);
        } else {
            let c = self.emit_expr(expr, out);
            let _ = writeln!(out, "  kriv_t_expect_bool({}, {});", c, line);
        }
    }

    fn pat_cond(&mut self, pat: &Pat, val: &str, out: &mut String) -> String {
        match &pat.kind {
            PatKind::Wildcard | PatKind::Binding { .. } => "1".to_string(),
            PatKind::Int(n) => format!("({}.tag == K_INT && k_i({}) == {})", val, val, n),
            PatKind::Str(s) => {
                let k = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = {};", k, self.keep(&format!("kriv_str_lit({})", c_string(s))));
                format!("({}.tag == K_STR && k_i(kriv_str_cmp({}, {})) == 0)", val, val, k)
            }
            PatKind::Bool(b) => format!("({}.tag == K_BOOL && k_b({}) == {})", val, val, if *b { 1 } else { 0 }),
            PatKind::Null => format!("({}.tag == K_NULL)", val),
            PatKind::Variant { payload, res, .. } => {
                let mut cond = format!("({}.tag == K_VARIANT && kriv_variant_tag({}) == {})", val, val, res.variant);
                match payload {
                    PatPayload::Unit => {}
                    PatPayload::Tuple(ps) => {
                        for (i, p) in ps.iter().enumerate() {
                            let sub_val = self.keep(&format!("kriv_variant_get({}, {})", val, i));
                            let sub = self.pat_cond(p, &sub_val, out);
                            if sub != "1" {
                                let _ = write!(cond, " && {}", sub);
                            }
                        }
                    }
                    PatPayload::Named(fs) => {
                        for (decl_pos, pat_idx) in res.field_order.iter().enumerate() {
                            if *pat_idx == usize::MAX || *pat_idx >= fs.len() {
                                continue;
                            }
                            let p = &fs[*pat_idx].2;
                            let sub_val = self.keep(&format!("kriv_variant_get({}, {})", val, decl_pos));
                            let sub = self.pat_cond(p, &sub_val, out);
                            if sub != "1" {
                                let _ = write!(cond, " && {}", sub);
                            }
                        }
                    }
                }
                cond
            }
        }
    }

    fn bind_pat(&mut self, pat: &Pat, val: &str, out: &mut String) {
        match &pat.kind {
            PatKind::Wildcard => {}
            PatKind::Binding { binding, .. } => {
                let _ = writeln!(out, "  KVal v{} = {};", binding, val);
            }
            PatKind::Int(_) | PatKind::Str(_) | PatKind::Bool(_) | PatKind::Null => {}
            PatKind::Variant { payload, res, .. } => {
                match payload {
                    PatPayload::Unit => {}
                    PatPayload::Tuple(ps) => {
                        for (i, p) in ps.iter().enumerate() {
                            let tmp = self.new_tmp();
                            let _ = writeln!(out, "  KVal {} = {};", tmp, self.keep(&format!("kriv_variant_get({}, {})", val, i)));
                            self.bind_pat(p, &tmp, out);
                        }
                    }
                    PatPayload::Named(fs) => {
                        for (decl_pos, pat_idx) in res.field_order.iter().enumerate() {
                            if *pat_idx == usize::MAX || *pat_idx >= fs.len() {
                                continue;
                            }
                            let p = &fs[*pat_idx].2;
                            let tmp = self.new_tmp();
                            let _ = writeln!(out, "  KVal {} = {};", tmp, self.keep(&format!("kriv_variant_get({}, {})", val, decl_pos)));
                            self.bind_pat(p, &tmp, out);
                        }
                    }
                }
            }
        }
    }

    /// Emits a match. When `dest` is Some(name), value-position arms assign to that C variable.
    fn emit_match(&mut self, scrutinee: &Expr, arms: &[MatchArm], dest: Option<&str>, _is_stmt: bool, out: &mut String) {
        let sv = self.emit_expr(scrutinee, out);
        let s = self.new_tmp();
        let _ = writeln!(out, "  KVal {} = {};", s, sv);
        let dest = dest.unwrap_or("");
        let mut conds: Vec<String> = Vec::new();
        for arm in arms.iter() {
            let mut pre = String::new();
            let cond = self.pat_cond(&arm.pat, &s, &mut pre);
            out.push_str(&pre);
            conds.push(cond);
        }
        for (i, arm) in arms.iter().enumerate() {
            let cond = &conds[i];
            if i == 0 {
                let _ = writeln!(out, "  if ({}) {{", cond);
            } else {
                let _ = writeln!(out, "  }} else if ({}) {{", cond);
            }
            self.bind_pat(&arm.pat, &s, out);
            match &arm.body {
                ArmBody::Expr(e) => {
                    let v = self.emit_expr(e, out);
                    if !dest.is_empty() {
                        let _ = writeln!(out, "  {} = {};", dest, v);
                    }
                }
                ArmBody::Block(b) => {
                    for st in &b.stmts {
                        self.emit_stmt(st, out);
                    }
                }
            }
        }
        if !arms.is_empty() {
            out.push_str("  }\n");
        }
    }
}

impl<'a> Cg<'a> {
    fn temp_keep(&mut self, out: &mut String, expr: &str) -> String {
        let t = self.new_tmp();
        let _ = writeln!(out, "  KVal {} = {};", t, self.keep(expr));
        t
    }

    fn emit_expr(&mut self, e: &Expr, out: &mut String) -> String {
        let line = self.line(&e.span);
        match &e.kind {
            ExprKind::Error | ExprKind::IntBad => "KNull()".to_string(),
            ExprKind::Int(n) => {
                if *n == i64::MIN {
                    "KInt(INT64_MIN)".to_string()
                } else {
                    format!("KInt({})", n)
                }
            }
            ExprKind::Str(s) => self.temp_keep(out, &format!("kriv_str_lit({})", c_string(s))),
            ExprKind::Bool(b) => format!("KBool({})", if *b { 1 } else { 0 }),
            ExprKind::Null => "KNull()".to_string(),
            ExprKind::Paren(inner) => self.emit_expr(inner, out),
            ExprKind::Name(_) => match &e.res {
                Res::Local(b) => format!("v{}", b),
                Res::VariantUnit(id, vidx) => {
                    let t = self.new_tmp();
                    let _ = writeln!(out, "  KVal {} = {};", t, self.keep(&format!("kriv_variant_new({}, {}, 0, NULL)", id, vidx)));
                    t
                }
                _ => "KNull()".to_string(),
            },
            ExprKind::List(items) => {
                let mut vals = Vec::new();
                for it in items {
                    vals.push(self.emit_expr(it, out));
                }
                if vals.is_empty() {
                    self.temp_keep(out, "kriv_list_new(0, NULL)")
                } else {
                    let arr = self.new_tmp();
                    let _ = writeln!(out, "  KVal {}[] = {{ {} }};", arr, vals.join(", "));
                    self.temp_keep(out, &format!("kriv_list_new({}, {})", vals.len(), arr))
                }
            }
            ExprKind::Map(entries) => {
                if entries.is_empty() {
                    return self.temp_keep(out, "kriv_map_new(0, NULL, NULL)");
                }
                let mut keys = Vec::new();
                let mut vals = Vec::new();
                for (k, _, v) in entries {
                    keys.push(self.temp_keep(out, &format!("kriv_str_lit({})", c_string(k))));
                    vals.push(self.emit_expr(v, out));
                }
                let ka = self.new_tmp();
                let va = self.new_tmp();
                let _ = writeln!(out, "  KVal {}[] = {{ {} }};", ka, keys.join(", "));
                let _ = writeln!(out, "  KVal {}[] = {{ {} }};", va, vals.join(", "));
                self.temp_keep(out, &format!("kriv_map_new({}, {}, {})", keys.len(), ka, va))
            }
            ExprKind::Unary { op, expr } => {
                let x = self.emit_expr(expr, out);
                match op {
                    UnOp::Neg => format!("kriv_int_neg({})", x),
                    UnOp::Not => format!("KBool(!k_b({}))", x),
                }
            }
            ExprKind::Binary { op, left, right } => {
                if matches!(op, BinOp::And | BinOp::Or) {
                    let l = self.emit_expr(left, out);
                    let t = self.new_tmp();
                    let _ = writeln!(out, "  KVal {} = {};", t, l);
                    if matches!(op, BinOp::And) {
                        let _ = writeln!(out, "  if (k_b({})) {{", l);
                    } else {
                        let _ = writeln!(out, "  if (!k_b({})) {{", l);
                    }
                    let r = self.emit_expr(right, out);
                    let _ = writeln!(out, "    {} = {};", t, r);
                    out.push_str("  }\n");
                    return t;
                }
                let l = self.emit_expr(left, out);
                let r = self.emit_expr(right, out);
                match op {
                    BinOp::Add => {
                        if matches!(e.ty, Type::String) {
                            self.temp_keep(out, &format!("kriv_str_concat({}, {})", l, r))
                        } else {
                            format!("kriv_int_add({}, {})", l, r)
                        }
                    }
                    BinOp::Sub => format!("kriv_int_sub({}, {})", l, r),
                    BinOp::Mul => format!("kriv_int_mul({}, {})", l, r),
                    BinOp::Div => format!("kriv_int_div({}, {}, {})", l, r, line),
                    BinOp::Mod => format!("kriv_int_mod({}, {}, {})", l, r, line),
                    BinOp::Eq => format!("KBool(k_b(kriv_equal({}, {}, {})))", l, r, line),
                    BinOp::Ne => format!("KBool(!k_b(kriv_equal({}, {}, {})))", l, r, line),
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                        let cop = bin_op_c(*op);
                        if matches!(left.ty, Type::String) {
                            format!("KBool(k_i(kriv_str_cmp({}, {})) {} 0)", l, r, cop)
                        } else {
                            format!("KBool(k_i({}) {} k_i({}))", l, cop, r)
                        }
                    }
                    BinOp::And | BinOp::Or => unreachable!(),
                }
            }
            ExprKind::Index { base, index } => {
                let b = self.emit_expr(base, out);
                let i = self.emit_expr(index, out);
                match &e.res {
                    Res::ListGet => self.temp_keep(out, &format!("kriv_list_get({}, {}, {})", b, i, line)),
                    Res::StrIndex => self.temp_keep(out, &format!("kriv_str_index({}, {}, {})", b, i, line)),
                    _ => "KNull()".to_string(),
                }
            }
            ExprKind::Field { base, .. } => match &e.res {
                Res::FieldGet(idx, _) => {
                    let b = self.emit_expr(base, out);
                    self.temp_keep(out, &format!("kriv_struct_get({}, {})", b, idx))
                }
                Res::VariantUnit(id, vidx) => {
                    let t = self.new_tmp();
                    let _ = writeln!(out, "  KVal {} = {};", t, self.keep(&format!("kriv_variant_new({}, {}, 0, NULL)", id, vidx)));
                    t
                }
                Res::Method(m) if m == "len" => {
                    let b = self.emit_expr(base, out);
                    match &base.ty {
                        Type::String => format!("kriv_str_len({})", b),
                        Type::List(_) => format!("kriv_list_len({})", b),
                        Type::Map(_) => format!("kriv_map_len({})", b),
                        _ => "KInt(0)".to_string(),
                    }
                }
                _ => {
                    let _ = self.emit_expr(base, out);
                    "KNull()".to_string()
                }
            },
            ExprKind::Call { callee, args } => self.emit_call(e, callee, args, out, line),
            ExprKind::StructLit { fields, .. } => {
                let mut vals = Vec::new();
                for (_, _, v) in fields {
                    vals.push(self.emit_expr(v, out));
                }
                let (type_id, order) = match &e.res {
                    Res::StructLit { type_id, order } => (*type_id, order.clone()),
                    _ => (0, Vec::new()),
                };
                let ordered: Vec<String> = order.iter().map(|i| vals.get(*i).cloned().unwrap_or_else(|| "KNull()".to_string())).collect();
                let arr = self.new_tmp();
                if !ordered.is_empty() {
                    let _ = writeln!(out, "  KVal {}[] = {{ {} }};", arr, ordered.join(", "));
                    self.temp_keep(out, &format!("kriv_struct_new({}, {}, {})", type_id, ordered.len(), arr))
                } else {
                    self.temp_keep(out, &format!("kriv_struct_new({}, 0, NULL)", type_id))
                }
            }
            ExprKind::VariantLit { payload, .. } => {
                let (type_id, variant, order) = match &e.res {
                    Res::VariantLit { type_id, variant, order } => (*type_id, *variant, order.clone()),
                    _ => (0, 0, Vec::new()),
                };
                let ordered: Vec<String> = match &payload.kind {
                    VariantLitKind::Named(fs) => {
                        let mut vals = Vec::new();
                        for (_, _, v) in fs {
                            vals.push(self.emit_expr(v, out));
                        }
                        order.iter().map(|i| vals.get(*i).cloned().unwrap_or_else(|| "KNull()".to_string())).collect()
                    }
                    VariantLitKind::Tuple(es) => {
                        let mut vals = Vec::new();
                        for v in es {
                            vals.push(self.emit_expr(v, out));
                        }
                        vals
                    }
                    VariantLitKind::Unit => Vec::new(),
                };
                if ordered.is_empty() {
                    let t = self.new_tmp();
                    let _ = writeln!(out, "  KVal {} = {};", t, self.keep(&format!("kriv_variant_new({}, {}, 0, NULL)", type_id, variant)));
                    t
                } else {
                    let arr = self.new_tmp();
                    let _ = writeln!(out, "  KVal {}[] = {{ {} }};", arr, ordered.join(", "));
                    self.temp_keep(out, &format!("kriv_variant_new({}, {}, {}, {})", type_id, variant, ordered.len(), arr))
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                let t = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = KNull();", t);
                self.emit_match(scrutinee, arms, Some(&t.clone()), false, out);
                t
            }
            ExprKind::SafeField { base, .. } => {
                let b = self.emit_expr(base, out);
                let t = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = {};", t, b);
                let inner = match &base.ty {
                    Type::Nullable(inner) => (**inner).clone(),
                    other => other.clone(),
                };
                match &e.res {
                    Res::FieldGet(idx, _) => {
                        let _ = writeln!(out, "  if ({}.tag != K_NULL) {{", t);
                        let _ = writeln!(out, "    {} = {};", t, self.keep(&format!("kriv_struct_get({}, {})", t, idx)));
                        out.push_str("  }\n");
                    }
                    Res::Method(_) => {
                        let call = match &inner {
                            Type::String => format!("kriv_str_len({})", t),
                            Type::List(_) => format!("kriv_list_len({})", t),
                            Type::Map(_) => format!("kriv_map_len({})", t),
                            _ => "KInt(0)".to_string(),
                        };
                        let _ = writeln!(out, "  if ({}.tag != K_NULL) {{", t);
                        let _ = writeln!(out, "    {} = {};", t, call);
                        out.push_str("  }\n");
                    }
                    _ => {
                        let _ = writeln!(out, "  {} = KNull();", t);
                    }
                }
                t
            }
            ExprKind::SafeIndex { base, index } => {
                let b = self.emit_expr(base, out);
                let t = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = {};", t, b);
                let _ = writeln!(out, "  if ({}.tag != K_NULL) {{", t);
                let iv = self.emit_expr(index, out);
                match &e.res {
                    Res::ListGet => {
                        let _ = writeln!(out, "    {} = {};", t, self.keep(&format!("kriv_list_get({}, {}, {})", t, iv, line)));
                    }
                    Res::StrIndex => {
                        let _ = writeln!(out, "    {} = {};", t, self.keep(&format!("kriv_str_index({}, {}, {})", t, iv, line)));
                    }
                    _ => {
                        let _ = writeln!(out, "    {} = KNull();", t);
                    }
                }
                out.push_str("  }\n");
                t
            }
            ExprKind::SafeCall { base, name, args, .. } => {
                let b = self.emit_expr(base, out);
                let t = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = {};", t, b);
                let inner = match &base.ty {
                    Type::Nullable(inner) => (**inner).clone(),
                    other => other.clone(),
                };
                let _ = writeln!(out, "  if ({}.tag != K_NULL) {{", t);
                let mut arg_vals = Vec::new();
                for a in args {
                    arg_vals.push(self.emit_expr(a, out));
                }
                let path = match &e.res {
                    Res::Method(p) => p.clone(),
                    _ => String::new(),
                };
                let res = if path.is_empty() {
                    "KNull()".to_string()
                } else {
                    self.emit_method_on(&inner, &t, name, &path, &arg_vals, line, out)
                };
                let _ = writeln!(out, "    {} = {};", t, res);
                out.push_str("  }\n");
                t
            }
            ExprKind::Coalesce { left, right } => {
                let l = self.emit_expr(left, out);
                let t = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = {};", t, l);
                let _ = writeln!(out, "  if ({}.tag == K_NULL) {{", t);
                let r = self.emit_expr(right, out);
                let _ = writeln!(out, "    {} = {};", t, r);
                out.push_str("  }\n");
                t
            }
            ExprKind::Cond { cond, then_expr, else_expr } => {
                let c = self.emit_expr(cond, out);
                let t = self.new_tmp();
                let _ = writeln!(out, "  KVal {} = KNull();", t);
                let _ = writeln!(out, "  if (k_b({})) {{", c);
                let tv = self.emit_expr(then_expr, out);
                let _ = writeln!(out, "    {} = {};", t, tv);
                out.push_str("  } else {\n");
                let ev = self.emit_expr(else_expr, out);
                let _ = writeln!(out, "    {} = {};", t, ev);
                out.push_str("  }\n");
                t
            }
        }
    }

    fn emit_method_on(&mut self, base_ty: &Type, b: &str, mname: &str, path: &str, a: &[String], line: u32, out: &mut String) -> String {
        if mname == "len" || path == "len" {
            return match base_ty {
                Type::String => format!("kriv_str_len({})", b),
                Type::List(_) => format!("kriv_list_len({})", b),
                Type::Map(_) => format!("kriv_map_len({})", b),
                _ => "KInt(0)".to_string(),
            };
        }
        match path {
            "String.contains" => self.temp_keep(out, &format!("kriv_str_contains({}, {})", b, a[0])),
            "String.starts_with" => self.temp_keep(out, &format!("kriv_str_starts_with({}, {})", b, a[0])),
            "String.ends_with" => self.temp_keep(out, &format!("kriv_str_ends_with({}, {})", b, a[0])),
            "String.index_of" => self.temp_keep(out, &format!("kriv_str_index_of({}, {})", b, a[0])),
            "String.slice" => self.temp_keep(out, &format!("kriv_str_slice({}, {}, {}, {})", b, a[0], a[1], line)),
            "String.split" => self.temp_keep(out, &format!("kriv_str_split({}, {}, {})", b, a[0], line)),
            "String.trim" => self.temp_keep(out, &format!("kriv_str_trim({})", b)),
            "String.to_lower" => self.temp_keep(out, &format!("kriv_str_to_lower({})", b)),
            "String.to_upper" => self.temp_keep(out, &format!("kriv_str_to_upper({})", b)),
            "List.push" => {
                let _ = writeln!(out, "  kriv_list_push({}, {});", b, a[0]);
                "KNull()".to_string()
            }
            "List.pop" => self.temp_keep(out, &format!("kriv_list_pop({}, {})", b, line)),
            "List.insert" => {
                let _ = writeln!(out, "  kriv_list_insert({}, {}, {}, {});", b, a[0], a[1], line);
                "KNull()".to_string()
            }
            "List.remove" => self.temp_keep(out, &format!("kriv_list_remove({}, {}, {})", b, a[0], line)),
            "List.sort" => {
                if let Type::List(elem) = base_ty {
                    if matches!(**elem, Type::Int) {
                        let _ = writeln!(out, "  kriv_list_sort_int({});", b);
                    } else {
                        let _ = writeln!(out, "  kriv_list_sort_str({});", b);
                    }
                }
                "KNull()".to_string()
            }
            "List.join" => self.temp_keep(out, &format!("kriv_list_join({}, {})", b, a[0])),
            "Map.get" => self.temp_keep(out, &format!("kriv_map_get({}, {})", b, a[0])),
            "Map.set" => {
                let _ = writeln!(out, "  kriv_map_set({}, {}, {});", b, a[0], a[1]);
                "KNull()".to_string()
            }
            "Map.has" => self.temp_keep(out, &format!("kriv_map_has({}, {})", b, a[0])),
            "Map.remove" => self.temp_keep(out, &format!("kriv_map_remove({}, {})", b, a[0])),
            "Map.keys" => self.temp_keep(out, &format!("kriv_map_keys({})", b)),
            "Tcp.send" => {
                let _ = writeln!(out, "  kriv_tcp_send({}, {}, {});", b, a[0], line);
                "KNull()".to_string()
            }
            "Tcp.recv_line" => self.temp_keep(out, &format!("kriv_tcp_recv_line({}, {})", b, line)),
            "Tcp.close" => {
                let _ = writeln!(out, "  kriv_tcp_close({}, {});", b, line);
                "KNull()".to_string()
            }
            other => panic!("unhandled method call {}", other),
        }
    }

    fn emit_call(&mut self, e: &Expr, callee: &Expr, args: &[Expr], out: &mut String, line: u32) -> String {
        match &e.res {
            Res::FnRef(m, name) => {
                let mut arg_vals = Vec::new();
                for a in args {
                    arg_vals.push(self.emit_expr(a, out));
                }
                let cname = c_fn_name(*m, name);
                let has_ret = self.sig_of(*m, name).map(|s| s.ret.is_some()).unwrap_or(false);
                if has_ret {
                    self.temp_keep(out, &format!("{}({})", cname, arg_vals.join(", ")))
                } else {
                    let _ = writeln!(out, "  {}({});", cname, arg_vals.join(", "));
                    "KNull()".to_string()
                }
            }
            Res::BuiltinFn(name) => {
                let mut arg_vals = Vec::new();
                for a in args {
                    arg_vals.push(self.emit_expr(a, out));
                }
                let f = if name == "min" { "kriv_min" } else { "kriv_max" };
                format!("{}({})", f, arg_vals.join(", "))
            }
            Res::VariantCall(id, vidx, _) => {
                let mut vals = Vec::new();
                for a in args {
                    vals.push(self.emit_expr(a, out));
                }
                if vals.is_empty() {
                    let t = self.new_tmp();
                    let _ = writeln!(out, "  KVal {} = {};", t, self.keep(&format!("kriv_variant_new({}, {}, 0, NULL)", id, vidx)));
                    t
                } else {
                    let arr = self.new_tmp();
                    let _ = writeln!(out, "  KVal {}[] = {{ {} }};", arr, vals.join(", "));
                    self.temp_keep(out, &format!("kriv_variant_new({}, {}, {}, {})", id, vidx, vals.len(), arr))
                }
            }
            Res::Stdlib(path) => {
                let mut arg_vals = Vec::new();
                for a in args {
                    arg_vals.push(self.emit_expr(a, out));
                }
                match path.as_str() {
                    "json.parse" => self.temp_keep(out, &format!("kriv_json_parse({}, {})", arg_vals[0], line)),
                    "json.stringify" => self.temp_keep(out, &format!("kriv_json_stringify({}, {}, {})", arg_vals[0], arg_vals[1], line)),
                    "str.from_int" => self.temp_keep(out, &format!("kriv_str_from_int({})", arg_vals[0])),
                    "str.parse_int" => self.temp_keep(out, &format!("kriv_str_parse_int({})", arg_vals[0])),
                    "console.print" => {
                        let _ = writeln!(out, "  kriv_console_print({});", arg_vals[0]);
                        "KNull()".to_string()
                    }
                    "fs.read_text" => self.temp_keep(out, &format!("kriv_fs_read_text({}, {})", arg_vals[0], line)),
                    "fs.write_text" => {
                        let _ = writeln!(out, "  kriv_fs_write_text({}, {}, {});", arg_vals[0], arg_vals[1], line);
                        "KNull()".to_string()
                    }
                    "fs.exists" => self.temp_keep(out, &format!("kriv_fs_exists({}, {})", arg_vals[0], line)),
                    "fs.list" => self.temp_keep(out, &format!("kriv_fs_list({}, {})", arg_vals[0], line)),
                    "http.request" => self.temp_keep(out, &format!("kriv_http_request({}, {})", arg_vals[0], line)),
                    "time.now_ms" => format!("kriv_time_now_ms()"),
                    "time.sleep" => {
                        let _ = writeln!(out, "  kriv_time_sleep({}, {});", arg_vals[0], line);
                        "KNull()".to_string()
                    }
                    "random.int" => self.temp_keep(out, &format!("kriv_random_int({}, {})", arg_vals[0], line)),
                    "net.connect" => self.temp_keep(out, &format!("kriv_net_connect({}, {}, {})", arg_vals[0], arg_vals[1], line)),
                    other => panic!("unhandled stdlib call {}", other),
                }
            }
            Res::Fake(name) => {
                let mut arg_vals = Vec::new();
                for a in args {
                    arg_vals.push(self.emit_expr(a, out));
                }
                match name.as_str() {
                    "clock" => {
                        let _ = writeln!(out, "  kriv_fake_clock({}, {});", arg_vals[0], line);
                        "KNull()".to_string()
                    }
                    "seed" => {
                        let _ = writeln!(out, "  kriv_fake_seed({}, {});", arg_vals[0], line);
                        "KNull()".to_string()
                    }
                    "file" => {
                        let _ = writeln!(out, "  kriv_fake_file({}, {}, {});", arg_vals[0], arg_vals[1], line);
                        "KNull()".to_string()
                    }
                    "missing_file" => {
                        let _ = writeln!(out, "  kriv_fake_missing_file({}, {});", arg_vals[0], line);
                        "KNull()".to_string()
                    }
                    "http" => {
                        let _ = writeln!(out, "  kriv_fake_http({}, {}, {}, {}, {});", arg_vals[0], arg_vals[1], arg_vals[2], arg_vals[3], line);
                        "KNull()".to_string()
                    }
                    "output" => self.temp_keep(out, "kriv_fake_output()"),
                    "requests" => self.temp_keep(out, "kriv_fake_requests()"),
                    "sleeps" => self.temp_keep(out, "kriv_fake_sleeps()"),
                    "random" => {
                        let _ = writeln!(out, "  kriv_fake_random({}, {});", arg_vals[0], line);
                        "KNull()".to_string()
                    }
                    "random_calls" => self.temp_keep(out, "kriv_fake_random_calls()"),
                    other => panic!("unhandled fake call {}", other),
                }
            }
            Res::Method(path) => {
                let (base_expr, mname) = match &callee.kind {
                    ExprKind::Field { base, name, .. } => (base.as_ref(), name.as_str()),
                    _ => return "KNull()".to_string(),
                };
                let b = self.emit_expr(base_expr, out);
                let mut a = Vec::new();
                for x in args {
                    a.push(self.emit_expr(x, out));
                }
                if mname == "len" || path == "len" {
                    return match &base_expr.ty {
                        Type::String => format!("kriv_str_len({})", b),
                        Type::List(_) => format!("kriv_list_len({})", b),
                        Type::Map(_) => format!("kriv_map_len({})", b),
                        _ => "KInt(0)".to_string(),
                    };
                }
                match path.as_str() {
                    "String.contains" => self.temp_keep(out, &format!("kriv_str_contains({}, {})", b, a[0])),
                    "String.starts_with" => self.temp_keep(out, &format!("kriv_str_starts_with({}, {})", b, a[0])),
                    "String.ends_with" => self.temp_keep(out, &format!("kriv_str_ends_with({}, {})", b, a[0])),
                    "String.index_of" => self.temp_keep(out, &format!("kriv_str_index_of({}, {})", b, a[0])),
                    "String.slice" => self.temp_keep(out, &format!("kriv_str_slice({}, {}, {}, {})", b, a[0], a[1], line)),
                    "String.split" => self.temp_keep(out, &format!("kriv_str_split({}, {}, {})", b, a[0], line)),
                    "String.trim" => self.temp_keep(out, &format!("kriv_str_trim({})", b)),
                    "String.to_lower" => self.temp_keep(out, &format!("kriv_str_to_lower({})", b)),
                    "String.to_upper" => self.temp_keep(out, &format!("kriv_str_to_upper({})", b)),
                    "List.push" => {
                        let _ = writeln!(out, "  kriv_list_push({}, {});", b, a[0]);
                        "KNull()".to_string()
                    }
                    "List.pop" => self.temp_keep(out, &format!("kriv_list_pop({}, {})", b, line)),
                    "List.insert" => {
                        let _ = writeln!(out, "  kriv_list_insert({}, {}, {}, {});", b, a[0], a[1], line);
                        "KNull()".to_string()
                    }
                    "List.remove" => self.temp_keep(out, &format!("kriv_list_remove({}, {}, {})", b, a[0], line)),
                    "List.sort" => {
                        if let Type::List(elem) = &base_expr.ty {
                            if matches!(**elem, Type::Int) {
                                let _ = writeln!(out, "  kriv_list_sort_int({});", b);
                            } else {
                                let _ = writeln!(out, "  kriv_list_sort_str({});", b);
                            }
                        }
                        "KNull()".to_string()
                    }
                    "List.join" => self.temp_keep(out, &format!("kriv_list_join({}, {})", b, a[0])),
                    "Map.get" => self.temp_keep(out, &format!("kriv_map_get({}, {})", b, a[0])),
                    "Map.set" => {
                        let _ = writeln!(out, "  kriv_map_set({}, {}, {});", b, a[0], a[1]);
                        "KNull()".to_string()
                    }
                    "Map.has" => self.temp_keep(out, &format!("kriv_map_has({}, {})", b, a[0])),
                    "Map.remove" => self.temp_keep(out, &format!("kriv_map_remove({}, {})", b, a[0])),
                    "Map.keys" => self.temp_keep(out, &format!("kriv_map_keys({})", b)),
                    "Tcp.send" => {
                        let _ = writeln!(out, "  kriv_tcp_send({}, {}, {});", b, a[0], line);
                        "KNull()".to_string()
                    }
                    "Tcp.recv_line" => self.temp_keep(out, &format!("kriv_tcp_recv_line({}, {})", b, line)),
                    "Tcp.close" => {
                        let _ = writeln!(out, "  kriv_tcp_close({}, {});", b, line);
                        "KNull()".to_string()
                    }
                    other => panic!("unhandled method call {}", other),
                }
            }
            _ => {
                let _ = self.emit_expr(callee, out);
                for a in args {
                    let _ = self.emit_expr(a, out);
                }
                "KNull()".to_string()
            }
        }
    }
}

// @@APPEND@@
