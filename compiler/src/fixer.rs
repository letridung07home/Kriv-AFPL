//! Apply one-patch fixes from compile errors to source files.

use std::collections::HashMap;

use crate::ast::{Error, Sources};

pub struct AppliedFix {
    pub code: String,
    pub file: String,
    pub edits: usize,
}

struct CandidateEdit {
    start: usize,
    end: usize,
    old: String,
    new: String,
}

struct PendingFix {
    code: String,
    file: String,
    edits: Vec<CandidateEdit>,
}

/// Apply safe fixes from the given errors to the files on disk.
///
/// Patches whose edits overlap an already chosen patch in the same file are
/// skipped; the caller re-checks and can run another round. A fix is reported
/// as applied only when its file was written.
pub fn apply_fixes(sources: &Sources, errors: &[Error]) -> (Vec<AppliedFix>, Vec<String>) {
    let mut problems: Vec<String> = Vec::new();
    let mut file_order: Vec<String> = Vec::new();
    let mut original_by_file: HashMap<String, String> = HashMap::new();

    // Read the original text of each touched file once.
    for err in errors {
        let Some(edits) = &err.fix else { continue };
        for e in edits {
            if original_by_file.contains_key(&e.file) {
                continue;
            }
            let text = match std::fs::read_to_string(&e.file) {
                Ok(t) => t,
                Err(_) => match sources.files.iter().find(|f| f.display == e.file) {
                    Some(f) => f.text.clone(),
                    None => {
                        problems.push(format!("cannot read {}", e.file));
                        continue;
                    }
                },
            };
            file_order.push(e.file.clone());
            original_by_file.insert(e.file.clone(), text);
        }
    }

    // Choose non-overlapping patches in error order, per file.
    let mut accepted_by_file: HashMap<String, Vec<(usize, usize, String)>> = HashMap::new();
    let mut pending: Vec<PendingFix> = Vec::new();
    for err in errors {
        let Some(edits) = &err.fix else { continue };
        if edits.is_empty() {
            continue;
        }
        let file = edits[0].file.clone();
        let Some(original) = original_by_file.get(&file) else { continue };
        let mut cand = Vec::new();
        let mut valid = true;
        for e in edits {
            if e.file != file {
                valid = false;
                break;
            }
            if e.start + e.old.len() > original.len()
                || original.get(e.start..e.start + e.old.len()) != Some(e.old.as_str())
            {
                problems.push(format!("fix text mismatch at {}:{}:{}", e.file, e.line, e.column));
                valid = false;
                break;
            }
            let (start, end) = (e.start, e.start + e.old.len());
            let overlaps_taken = accepted_by_file
                .get(&file)
                .map(|taken| taken.iter().any(|(s, en, _)| start < *en && *s < end))
                .unwrap_or(false);
            let overlaps_cand = cand
                .iter()
                .any(|c: &CandidateEdit| start < c.end && c.start < end);
            if overlaps_taken || overlaps_cand {
                valid = false;
                break;
            }
            cand.push(CandidateEdit { start, end, old: e.old.clone(), new: e.new.clone() });
        }
        if valid && !cand.is_empty() {
            let entry = accepted_by_file.entry(file.clone()).or_default();
            for c in &cand {
                entry.push((c.start, c.end, c.new.clone()));
            }
            pending.push(PendingFix { code: err.code.clone(), file, edits: cand });
        }
    }

    // Apply accepted edits to each file and report only written fixes.
    let mut written_ok: HashMap<String, bool> = HashMap::new();
    for file in &file_order {
        let Some(taken) = accepted_by_file.get(file) else {
            written_ok.insert(file.clone(), false);
            continue;
        };
        let original = original_by_file.get(file).cloned().unwrap_or_default();
        let mut sorted: Vec<(usize, usize, String)> = taken.clone();
        sorted.sort_by(|a, b| b.0.cmp(&a.0));
        let mut text = original;
        let mut ok = true;
        for (start, end, new) in sorted {
            text.replace_range(start..end, &new);
        }
        if ok {
            if let Err(e) = std::fs::write(file, text) {
                problems.push(format!("cannot write {}: {}", file, e));
                ok = false;
            }
        }
        written_ok.insert(file.clone(), ok);
    }

    let mut applied = Vec::new();
    for p in pending {
        if written_ok.get(&p.file).copied().unwrap_or(false) {
            applied.push(AppliedFix { code: p.code, file: p.file, edits: p.edits.len() });
        }
    }
    (applied, problems)
}
