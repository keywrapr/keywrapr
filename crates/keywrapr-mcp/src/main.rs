use rmcp::{
    handler::server::wrapper::Parameters,
    schemars,
    tool,
    tool_router,
    ServiceExt,
    transport::stdio,
};
use serde::Deserialize;
use std::path::PathBuf;
use keywrapr_audit::report::Severity;
use keywrapr_audit::rules::catalog;
use keywrapr_audit::sarif;
use keywrapr_audit::profile::AuditProfile;
use keywrapr_audit::{audit_path, AuditOptions};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct AuditParams {
    /// Directory to scan (read-only).
    path: String,
    /// Output: json (default), text, or sarif.
    #[serde(default = "default_format")]
    format: String,
    /// Comma-separated severities: critical,high,medium,low,info
    #[serde(default = "default_severity")]
    severity: String,
}

fn default_format() -> String {
    "json".to_string()
}

fn default_severity() -> String {
    "critical,high,medium,low,info".to_string()
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ExplainParams {
    /// Rule ID, e.g. CRYPTO-001
    rule_id: String,
}

#[derive(Clone, Default)]
struct KeywraprMcp;

#[tool_router(server_handler)]
impl KeywraprMcp {
    #[tool(description = "List all Keywrapr audit rule IDs with titles")]
    fn list_rules(&self) -> String {
        let rows: Vec<_> = catalog::RULES
            .iter()
            .map(|r| serde_json::json!({ "id": r.id, "title": r.title, "severity": r.severity }))
            .collect();
        serde_json::to_string_pretty(&rows).unwrap_or_else(|_| "[]".to_string())
    }

    #[tool(description = "Explain a Keywrapr audit rule (remediation for agents)")]
    fn explain_rule(&self, Parameters(p): Parameters<ExplainParams>) -> Result<String, String> {
        let doc = catalog::explain(&p.rule_id).ok_or_else(|| {
            format!("Unknown rule {}. Use list_rules.", p.rule_id)
        })?;
        Ok(format!(
            "# {} — {}\nSeverity: {}\n\n{}\n\nRemediation: {}",
            doc.id, doc.title, doc.severity, doc.description, doc.remediation
        ))
    }

    #[tool(description = "Run Keywrapr crypto hygiene audit on a directory (read-only)")]
    fn audit_repo(&self, Parameters(p): Parameters<AuditParams>) -> Result<String, String> {
        let path = PathBuf::from(&p.path);
        let options = AuditOptions {
            severities: Severity::parse_list(&p.severity),
            profile: AuditProfile::Default,
        };
        let report = audit_path(&path, &options).map_err(|e| e.to_string())?;
        match p.format.to_lowercase().as_str() {
            "text" => Ok(report.to_text()),
            "sarif" => sarif::report_to_sarif(&report).map_err(|e| e.to_string()),
            "json" => report.to_json_pretty().map_err(|e| e.to_string()),
            other => Err(format!("Unknown format '{other}': use json, text, or sarif")),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    eprintln!("keywrapr-mcp: audit tools over stdio");
    let service = KeywraprMcp
        .serve(stdio())
        .await
        .inspect_err(|e| eprintln!("keywrapr-mcp serve error: {e:?}"))?;
    service.waiting().await?;
    Ok(())
}