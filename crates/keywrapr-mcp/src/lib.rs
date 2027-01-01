//! Logique MCP exposée pour tests et binaire `keywrapr-mcp`.

use keywrapr_audit::fix::{fix_plan_path, FixPlan};
use keywrapr_audit::profile::AuditProfile;
use keywrapr_audit::report::Severity;
use keywrapr_audit::rules::catalog;
use keywrapr_audit::sarif;
use keywrapr_audit::{audit_path, AuditOptions};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
pub struct AuditParams {
    pub path: String,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_severity")]
    pub severity: String,
    #[serde(default = "default_audit_profile")]
    pub profile: String,
}

#[derive(Debug, Deserialize)]
pub struct FixPlanParams {
    pub path: String,
    #[serde(default = "default_fix_profile")]
    pub profile: String,
}

pub fn default_format() -> String {
    "json".to_string()
}

pub fn default_severity() -> String {
    "critical,high,medium,low,info".to_string()
}

pub fn default_audit_profile() -> String {
    "default".to_string()
}

pub fn default_fix_profile() -> String {
    "nist-2027".to_string()
}

pub fn parse_profile(s: &str) -> Result<AuditProfile, String> {
    AuditProfile::parse(s)
}

pub fn list_rules_json() -> String {
    let rows: Vec<_> = catalog::RULES.iter().map(catalog::rule_to_json).collect();
    serde_json::to_string_pretty(&rows).unwrap_or_else(|_| "[]".to_string())
}

pub fn explain_rule_json(rule_id: &str) -> Result<String, String> {
    let doc = catalog::explain(rule_id)
        .ok_or_else(|| format!("Unknown rule {rule_id}. Use list_rules."))?;
    serde_json::to_string_pretty(&catalog::rule_to_json(doc)).map_err(|e| e.to_string())
}

pub fn audit_repo(params: &AuditParams) -> Result<String, String> {
    let profile = parse_profile(&params.profile)?;
    let path = PathBuf::from(&params.path);
    let options = AuditOptions {
        severities: Severity::parse_list(&params.severity),
        profile,
    };
    let report = audit_path(&path, &options)?;
    match params.format.to_lowercase().as_str() {
        "text" => Ok(report.to_text()),
        "sarif" => sarif::report_to_sarif(&report).map_err(|e| e.to_string()),
        "json" => report.to_json_pretty().map_err(|e| e.to_string()),
        other => Err(format!("Unknown format '{other}': use json, text, or sarif")),
    }
}

pub fn keywrapr_fix_plan(params: &FixPlanParams) -> Result<FixPlan, String> {
    let profile = parse_profile(&params.profile)?;
    let path = PathBuf::from(&params.path);
    fix_plan_path(&path, profile)
}

pub fn keywrapr_fix_plan_json(params: &FixPlanParams) -> Result<String, String> {
    let plan = keywrapr_fix_plan(params)?;
    serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())
}