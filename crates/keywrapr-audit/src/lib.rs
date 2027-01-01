pub mod cli;
pub mod fix;
pub mod profile;
pub mod report;
pub mod rules;
pub mod sarif;
pub mod scan;
pub mod sign_cmd;

use profile::{rules_evaluated_for, AuditProfile};
use report::{AuditReport, Severity};
use scan::scan_tree;
use std::path::Path;

pub const REPORT_VERSION: &str = "1.0";
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct AuditOptions {
    pub severities: Vec<Severity>,
    pub profile: AuditProfile,
}

pub fn audit_path(root: &Path, options: &AuditOptions) -> Result<AuditReport, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("Cannot read root {}: {e}", root.display()))?;

    let mut findings = Vec::new();
    scan_tree(&root, options, &mut findings)?;

    let filtered: Vec<_> = findings
        .into_iter()
        .filter(|f| options.severities.contains(&f.severity))
        .collect();

    let profile_str = options.profile.as_report_str().to_string();
    let rules_evaluated = rules_evaluated_for(options.profile);

    Ok(AuditReport::new(
        root,
        filtered,
        Some(profile_str),
        Some(rules_evaluated),
    ))
}
