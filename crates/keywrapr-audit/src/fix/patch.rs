//! Diff unifié et application de patchs ligne à ligne.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct LineReplace {
    pub line: u32,
    pub before: String,
    pub after: String,
}

/// Diff unifié `git apply` à partir du contenu avant / après.
pub fn unified_diff(rel_path: &str, before: &str, after: &str) -> String {
    if before == after {
        return String::new();
    }
    let old_count = before.lines().count().max(1);
    let new_count = after.lines().count().max(1);
    let mut body = String::new();
    for line in before.lines() {
        body.push('-');
        body.push_str(line);
        body.push('\n');
    }
    for line in after.lines() {
        body.push('+');
        body.push_str(line);
        body.push('\n');
    }
    format!(
        "--- a/{rel_path}\n+++ b/{rel_path}\n@@ -1,{old_count} +1,{new_count} @@\n{body}"
    )
}

pub fn apply_line_replaces(content: &str, mut replaces: Vec<LineReplace>) -> String {
    replaces.sort_by_key(|b| std::cmp::Reverse(b.line));
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    for rep in replaces {
        let idx = rep.line.saturating_sub(1) as usize;
        if idx < lines.len() && lines[idx] == rep.before {
            lines[idx] = rep.after.clone();
        }
    }
    let mut out = lines.join("\n");
    if content.ends_with('\n') {
        out.push('\n');
    }
    out
}

pub fn write_if_changed(path: &Path, new_content: &str) -> Result<bool, String> {
    let old = std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if old == new_content {
        return Ok(false);
    }
    std::fs::write(path, new_content.as_bytes())
        .map_err(|e| format!("write {}: {e}", path.display()))?;
    Ok(true)
}