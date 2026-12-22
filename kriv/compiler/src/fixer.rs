//! Apply one-patch fixes from compile errors to source files.

use std::collections::{HashMap, HashSet};

use crate::ast::{Error, Sources};

pub struct AppliedFix {
    pub code: String,
    pub file: String,
    pub edits: usize,
}

struct CandidateEdit {
    file: String,
    start: usize,
    end: usize,
    new: String,
}

struct PendingFix {
    code: String,
    edits: usize,
    files: Vec<String>,
}

/// Apply safe fixes from the given errors to the files on disk.
///
/// Patches whose edits overlap an already chosen patch in the same file are
/// skipped; the caller re-checks and can run another round. One patch may hold
/// edits in several files; it counts as applied only when each of its files is
/// written.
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
        let mut cand: Vec<CandidateEdit> = Vec::new();
        let mut valid = true;
        for e in edits {
            let Some(original) = original_by_file.get(&e.file) else {
                valid = false;
                break;
            };
            if original.get(e.start..e.start + e.old.len()) != Some(e.old.as_str()) {
                problems.push(format!("fix text mismatch at {}:{}:{}", e.file, e.line, e.column));
                valid = false;
                break;
            }
            let (start, end) = (e.start, e.start + e.old.len());
            let overlaps_taken = accepted_by_file
                .get(&e.file)
                .map(|taken| taken.iter().any(|(s, en, _)| start < *en && *s < end))
                .unwrap_or(false);
            let overlaps_cand = cand
                .iter()
                .any(|c| c.file == e.file && start < c.end && c.start < end);
            if overlaps_taken || overlaps_cand {
                valid = false;
                break;
            }
            cand.push(CandidateEdit { file: e.file.clone(), start, end, new: e.new.clone() });
        }
        if !valid {
            continue;
        }
        let mut files: Vec<String> = Vec::new();
        for c in &cand {
            accepted_by_file
                .entry(c.file.clone())
                .or_default()
                .push((c.start, c.end, c.new.clone()));
            if !files.contains(&c.file) {
                files.push(c.file.clone());
            }
        }
        pending.push(PendingFix { code: err.code.clone(), edits: cand.len(), files });
    }

    // Write each touched file once, last edit first, and report only patches
    // whose files were all written.
    let mut failed: HashSet<String> = HashSet::new();
    for file in &file_order {
        let Some(taken) = accepted_by_file.get(file) else {
            continue;
        };
        let mut sorted: Vec<(usize, usize, String)> = taken.clone();
        sorted.sort_by(|a, b| b.0.cmp(&a.0));
        let mut text = original_by_file[file].clone();
        for (start, end, new) in sorted {
            text.replace_range(start..end, &new);
        }
        if let Err(e) = std::fs::write(file, text) {
            problems.push(format!("cannot write {}: {}", file, e));
            failed.insert(file.clone());
        }
    }
    let mut applied = Vec::new();
    for p in pending {
        if p.files.iter().all(|f| !failed.contains(f)) {
            applied.push(AppliedFix { code: p.code, file: p.files[0].clone(), edits: p.edits });
        }
    }
    (applied, problems)
}
