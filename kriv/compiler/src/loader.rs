//! Module loader: resolves imports, reads files, detects import cycles and duplicates.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use crate::formatter;
use crate::lexer::Comment;
use crate::parser;

pub struct Module {
    pub file: usize,
    pub path: PathBuf,
    pub display: String,
    pub program: Program,
    pub resolved_imports: Vec<Option<usize>>,
    pub comments: Vec<Comment>,
}

pub struct LoadResult {
    pub sources: Sources,
    pub modules: Vec<Module>,
    pub errors: Vec<Error>,
}

pub fn load_entry(entry: &str) -> Result<LoadResult, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let entry_path = PathBuf::from(entry);
    let joined = if entry_path.is_absolute() { entry_path.clone() } else { cwd.join(&entry_path) };
    let abs = normalize(&joined);
    if !abs.is_file() {
        return Err(format!("cannot read {}", entry));
    }
    let text = std::fs::read_to_string(&abs).map_err(|e| format!("cannot read {}: {}", entry, e))?;
    let mut loader = Loader {
        cwd,
        sources: Sources::new(),
        modules: Vec::new(),
        by_path: HashMap::new(),
        stack: Vec::new(),
        errors: Vec::new(),
    };
    let idx = loader.load_module(entry.to_string(), abs.clone(), text, true);
    let _ = idx;
    Ok(LoadResult { sources: loader.sources, modules: loader.modules, errors: loader.errors })
}

pub fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn display_path(cwd: &Path, abs: &Path) -> String {
    if let Ok(rel) = abs.strip_prefix(cwd) {
        rel.to_string_lossy().replace('\\', "/")
    } else {
        abs.to_string_lossy().replace('\\', "/")
    }
}

/// Add a missing `./` prefix and/or `.kriv` suffix when the result names an
/// existing file next to the importing module.
fn fix_import_path(parent: &Path, p: &str) -> Option<String> {
    if p.is_empty() || p.starts_with('/') {
        return None;
    }
    let mut fixed = if p.starts_with("./") || p.starts_with("../") {
        p.to_string()
    } else {
        format!("./{}", p)
    };
    if !fixed.ends_with(".kriv") {
        fixed.push_str(".kriv");
    }
    normalize(&parent.join(&fixed)).is_file().then_some(fixed)
}

struct Loader {
    cwd: PathBuf,
    sources: Sources,
    modules: Vec<Module>,
    by_path: HashMap<PathBuf, usize>,
    stack: Vec<PathBuf>,
    errors: Vec<Error>,
}

impl Loader {
    fn load_module(&mut self, display: String, abs: PathBuf, text: String, is_entry: bool) -> usize {
        let file = self.sources.add(display.clone(), abs.clone(), text);
        let parsed = parser::parse(&self.sources, file);
        self.errors.extend(parsed.errors.clone());
        let mut resolved = vec![None; parsed.program.items.len()];
        let mod_idx = self.modules.len();
        self.by_path.insert(abs.clone(), mod_idx);
        self.modules.push(Module {
            file,
            path: abs.clone(),
            display: display.clone(),
            program: parsed.program,
            resolved_imports: resolved.clone(),
            comments: parsed.comments,
        });
        if !is_entry {
            // already created; nothing else
        }
        self.stack.push(abs.clone());
        let items_len = self.modules[mod_idx].program.items.len();
        let mut first_by_target: HashMap<PathBuf, usize> = HashMap::new();
        for ii in 0..items_len {
            let imp = match &self.modules[mod_idx].program.items[ii] {
                Item::Import(i) => i.clone(),
                _ => continue,
            };
            let valid_syntax = (imp.path.starts_with("./") || imp.path.starts_with("../")) && imp.path.ends_with(".kriv");
            let parent = abs.parent().unwrap_or(Path::new("/")).to_path_buf();
            let candidate = normalize(&parent.join(&imp.path));
            if !valid_syntax || !candidate.is_file() {
                if let Some(fixed_path) = fix_import_path(&parent, &imp.path) {
                    let needed = formatter::quote_string(&fixed_path);
                    let err = make_error(
                        &self.sources,
                        "KRV-E342",
                        &imp.path_span,
                        &imp.path_raw,
                        &needed,
                        &[("path", &imp.path), ("needed", &fixed_path)],
                    );
                    let edit = make_edit(&self.sources, self.modules[mod_idx].file, imp.path_span.start, imp.path_span.end, &needed);
                    self.errors.push(with_fix(err, vec![edit]));
                } else {
                    let err = make_error(
                        &self.sources,
                        "KRV-E104",
                        &imp.path_span,
                        &imp.path_raw,
                        "relative `.kriv` path to an existing file",
                        &[("path", &imp.path)],
                    );
                    self.errors.push(err);
                }
                continue;
            }
            if let Some(&first_ii) = first_by_target.get(&candidate) {
                let first_imp = match &self.modules[mod_idx].program.items[first_ii] {
                    Item::Import(i) => i.clone(),
                    _ => continue,
                };
                let mut names: Vec<String> = first_imp.names.iter().map(|n| n.name.clone()).collect();
                for n in &imp.names {
                    if !names.contains(&n.name) {
                        names.push(n.name.clone());
                    }
                }
                names.sort();
                let new_first = format!("import {{ {} }} from {}", names.join(", "), first_imp.path_raw);
                let file = self.modules[mod_idx].file;
                let src_text = self.sources.file(file).text.clone();
                let line_starts = self.sources.file(file).line_starts.clone();
                let (line, col) = self.sources.file(file).pos(imp.span.start);
                let line_idx = (line as usize).saturating_sub(1);
                let line_start = *line_starts.get(line_idx).unwrap_or(&0);
                let line_end = line_starts.get(line_idx + 1).copied().unwrap_or(src_text.len());
                let found = self.sources.slice(&imp.span);
                let needed = String::new();
                let mut err = make_error(
                    &self.sources,
                    "KRV-E109",
                    &imp.span,
                    &found,
                    &needed,
                    &[("path", &imp.path)],
                );
                err.file = self.sources.file(file).display.clone();
                err.line = line;
                err.column = col;
                let edit1 = make_edit(&self.sources, file, first_imp.span.start, first_imp.span.end, &new_first);
                let edit2 = make_edit(&self.sources, file, line_start, line_end, "");
                err = with_fix(err, vec![edit1, edit2]);
                self.errors.push(err);
                resolved[ii] = self.modules[mod_idx].resolved_imports[first_ii];
                self.modules[mod_idx].resolved_imports[ii] = resolved[ii];
                continue;
            }
            if self.stack.contains(&candidate) {
                let mut chain: Vec<String> = Vec::new();
                let mut started = false;
                let cand_disp = display_path(&self.cwd, &candidate);
                for p in self.stack.iter() {
                    if *p == candidate {
                        started = true;
                    }
                    if started {
                        chain.push(display_path(&self.cwd, p));
                    }
                }
                chain.push(cand_disp);
                let chain_s = chain.join(" -> ");
                let err = make_error(
                    &self.sources,
                    "KRV-E106",
                    &imp.path_span,
                    &chain_s,
                    "acyclic imports",
                    &[("chain", &chain_s)],
                );
                self.errors.push(err);
                continue;
            }
            let target = if let Some(&m) = self.by_path.get(&candidate) {
                m
            } else {
                let disp = display_path(&self.cwd, &candidate);
                let text = match std::fs::read_to_string(&candidate) {
                    Ok(t) => t,
                    Err(_) => {
                        let err = make_error(
                            &self.sources,
                            "KRV-E104",
                            &imp.path_span,
                            &imp.path_raw,
                            "relative `.kriv` path to an existing file",
                            &[("path", &imp.path)],
                        );
                        self.errors.push(err);
                        continue;
                    }
                };
                self.load_module(disp, candidate.clone(), text, false)
            };
            first_by_target.entry(candidate).or_insert(ii);
            resolved[ii] = Some(target);
            self.modules[mod_idx].resolved_imports[ii] = Some(target);
        }
        self.stack.pop();
        mod_idx
    }
}
