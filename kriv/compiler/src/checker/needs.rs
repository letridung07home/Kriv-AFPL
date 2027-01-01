use std::collections::{HashMap, HashSet};

use crate::ast::*;
use crate::diagnostics::{make_edit, make_error, with_fix};
use crate::loader::Module;
use super::context::Uses;
use super::model::*;

/// Validate a function-type `needs` clause (KRV-E201 unknown, KRV-E202
/// duplicate with fix, KRV-E203 order with fix). Returns the known capability
/// names in canonical order. There is no unused-capability check on types.
pub(super) fn validate_needs_clause(sources: &Sources, clause: &NeedsClause, errors: &mut Vec<Error>) -> Vec<String> {
    let file = clause.span.file;
    let clause_src = sources.slice(&clause.span);
    let token_caps = &clause.caps;
    let mut known: Vec<(String, Span)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut dup_positions: Vec<usize> = Vec::new();
    for (idx, c) in token_caps.iter().enumerate() {
        if !CAPS.contains(&c.name.as_str()) {
            errors.push(make_error(
                sources,
                "KRV-E201",
                &c.span,
                &c.name,
                "one of console, fs, http, net, random, time",
                &[("cap", c.name.as_str())],
            ));
            continue;
        }
        if seen.contains(&c.name) {
            dup_positions.push(idx);
        } else {
            seen.insert(c.name.clone());
            known.push((c.name.clone(), c.span.clone()));
        }
    }
    if !dup_positions.is_empty() {
        for idx in dup_positions {
            let c = &token_caps[idx];
            let mut edits: Vec<Edit> = Vec::new();
            let prev_end = token_caps[idx - 1].span.end;
            let text = &sources.file(file).text.as_bytes();
            let mut comma = None;
            for p in prev_end..c.span.start {
                if text.get(p) == Some(&b',') {
                    comma = Some(p);
                    break;
                }
            }
            if let Some(cs) = comma {
                edits.push(make_edit(sources, file, cs, c.span.end, ""));
            }
            let mut remaining: Vec<String> = Vec::new();
            let mut seen2: HashSet<String> = HashSet::new();
            for t in token_caps {
                if CAPS.contains(&t.name.as_str()) && seen2.insert(t.name.clone()) {
                    remaining.push(t.name.clone());
                }
            }
            let needed = if remaining.is_empty() {
                String::new()
            } else {
                format!("needs {{ {} }}", remaining.join(", "))
            };
            let err = make_error(sources, "KRV-E202", &clause.span, &clause_src, &needed, &[("cap", c.name.as_str())]);
            errors.push(with_fix(err, edits));
        }
    } else {
        let names: Vec<String> = known.iter().map(|(c, _)| c.clone()).collect();
        let mut sorted = names.clone();
        sorted.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
        if names != sorted {
            let needed = format!("needs {{ {} }}", sorted.join(", "));
            let err = make_error(sources, "KRV-E203", &clause.span, &clause_src, &needed, &[]);
            let edit = make_edit(sources, file, clause.span.start, clause.span.end, &needed);
            errors.push(with_fix(err, vec![edit]));
        }
    }
    let mut caps: Vec<String> = known.iter().map(|(c, _)| c.clone()).collect();
    caps.sort_by(|a, b| cap_rank(a).cmp(&cap_rank(b)));
    caps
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
