use crate::profile::AuditProfile;
use crate::report::Finding;
use crate::rules;
use crate::AuditOptions;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const SCAN_EXTENSIONS: &[&str] = &[
    "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "rs", "env",
];
const MAX_SCAN_BYTES: u64 = 1_048_576;

pub fn scan_tree(
    root: &Path,
    options: &AuditOptions,
    findings: &mut Vec<Finding>,
) -> Result<(), String> {
    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !should_skip_dir(e.path()))
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if should_skip_file(path) {
            continue;
        }
        if !is_scannable(path) {
            continue;
        }
        scan_file(root, path, options.profile, findings)?;
    }
    Ok(())
}

fn should_skip_dir(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    matches!(
        name,
        ".git" | "node_modules" | "target" | "dist" | "build" | ".next" | "coverage"
    )
}

fn should_skip_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name.ends_with(".min.js") {
        return true;
    }
    false
}

fn is_scannable(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if name == ".env" || name.starts_with(".env.") {
        return !name.ends_with(".example") && !name.contains(".example.");
    }
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| SCAN_EXTENSIONS.contains(&ext))
        .unwrap_or(false)
}

fn scan_file(
    root: &Path,
    path: &Path,
    profile: AuditProfile,
    findings: &mut Vec<Finding>,
) -> Result<(), String> {
    if path
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == ".env" || (n.starts_with(".env.") && !n.contains("example")))
    {
        rules::secret_env_committed(path, findings);
        return Ok(());
    }

    let len = fs::metadata(path)
        .map_err(|e| format!("stat {}: {e}", path.display()))?
        .len();
    let rel = path.strip_prefix(root).unwrap_or(path).to_path_buf();
    if len > MAX_SCAN_BYTES {
        findings.push(Finding {
            id: "SCAN-001".to_string(),
            severity: crate::report::Severity::Info,
            title: "Fichier trop volumineux ignoré".to_string(),
            file: rel.display().to_string(),
            line: 1,
            column: 1,
            message: format!("Fichier de {len} octets ignoré (plafond {MAX_SCAN_BYTES})."),
            remediation: "Découper le fichier ou l'exclure du dépôt scanné.".to_string(),
            docs_url: Some("docs/AUDIT_RULES.md#scan-001".to_string()),
        });
        return Ok(());
    }

    let content = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    rules::scan_source(&rel, &content, profile, findings);
    Ok(())
}

/// Helper for integration tests and fixtures.
#[doc(hidden)]
pub fn scan_source_for_test(rel: PathBuf, content: &str, profile: AuditProfile) -> Vec<Finding> {
    let mut findings = Vec::new();
    rules::scan_source(&rel, content, profile, &mut findings);
    findings
}
