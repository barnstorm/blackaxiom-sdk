//! What the documents say, held to what exists: every relative link resolves, every fenced JSON block parses, every
//! `core:` name is in a built-in vocabulary and every `Session::method` is one of the host library's.

use crate::Report;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
        let name = e.file_name().unwrap_or_default().to_string_lossy().to_string();
        if e.is_dir() && !matches!(name.as_str(), "target" | ".work" | ".git" | ".godot" | "dist") {
            markdown(&e, out);
        } else if name.ends_with(".md") {
            out.push(e);
        }
    }
}

/// Every piece of `text` that follows `start` and is made of `allowed` characters.
fn after<'a>(text: &'a str, start: &str, allowed: fn(char) -> bool) -> Vec<&'a str> {
    text.match_indices(start)
        .map(|(i, _)| {
            let rest = &text[i + start.len()..];
            &rest[..rest.find(|c| !allowed(c)).unwrap_or(rest.len())]
        })
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn check(r: &mut Report, sdk: &Path, workspace: &Path) {
    let mut files = Vec::new();
    markdown(sdk, &mut files);
    files.sort();
    let mut checked = 0;
    let names: BTreeSet<String> = [nexus::vocabulary::builtin_vocabulary(), edict::builtin_vocabulary(), animus::builtin_vocabulary(), omen::builtin_vocabulary()]
        .iter()
        .flat_map(|v| v.symbols().map(|s| s.id.as_str().to_string()).collect::<Vec<_>>())
        .collect();
    let session = std::fs::read_to_string(workspace.join("blackaxiom-host/src/session.rs")).unwrap_or_default();
    let mut wrong = Vec::new();
    for f in &files {
        // A pinned specification can require names absent from the implementation.
        // specs::check verifies those originals. Continue checking our own index.
        if f.starts_with(sdk.join("specs")) && f.parent() != Some(sdk.join("specs").as_path()) {
            continue;
        }
        checked += 1;
        let text = std::fs::read_to_string(f).unwrap_or_default().replace("\r\n", "\n");
        let at = f.strip_prefix(sdk).unwrap_or(f).display().to_string();
        for link in after(&text, "](", |c| c != ')' && c != '\n') {
            let path = link.split('#').next().unwrap_or("");
            if path.is_empty() || path.contains("://") {
                continue;
            }
            if !f.parent().unwrap().join(path).exists() {
                wrong.push(format!("{at}: no such file {path}"));
            }
        }
        for block in text.split("```json\n").skip(1) {
            if let Err(e) = nexus::json::parse(block.split("```").next().unwrap_or("")) {
                wrong.push(format!("{at}: a JSON block does not parse: {}", e.message));
            }
        }
        for n in after(&text, "core:", |c| c.is_ascii_lowercase() || c == '_' || c == '.') {
            let full = format!("core:{}", n.trim_end_matches('.'));
            if !names.contains(&full) {
                wrong.push(format!("{at}: {full} is in no built-in vocabulary"));
            }
        }
        for m in after(&text, "Session::", |c| c.is_ascii_lowercase() || c == '_') {
            if !session.contains(&format!("pub fn {m}(")) {
                wrong.push(format!("{at}: the host library has no Session::{m}"));
            }
        }
    }
    r.check(wrong.is_empty(), &format!("{checked} SDK documents name only what exists"), &wrong.join("\n"));
}
