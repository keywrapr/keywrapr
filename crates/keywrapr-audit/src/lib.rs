pub mod cli;
pub mod report;
pub mod rules;
pub mod sarif;
pub mod scan;
pub mod sign_cmd;

use report::{AuditReport, Severity};
use scan::scan_tree;
use std::path::Path;

pub const REPORT_VERSION: &str = "1.0";
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct AuditOptions {
    pub severities: Vec<Severity>,
}

pub fn audit_path(root: &Path, options: &AuditOptions) -> Result<AuditReport, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("Cannot read root {}: {e}", root.display()))?;

    let mut findings = Vec::new();
    scan_tree(&root, &mut findings)?;

    let filtered: Vec<_> = findings
        .into_iter()
        .filter(|f| options.severities.contains(&f.severity))
        .collect();

    Ok(AuditReport::new(root, filtered))
}
