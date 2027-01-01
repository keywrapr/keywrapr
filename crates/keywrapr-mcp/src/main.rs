use keywrapr_mcp::{AuditParams, FixPlanParams};
use rmcp::{
    handler::server::wrapper::Parameters,
    schemars,
    tool,
    tool_router,
    ServiceExt,
    transport::stdio,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct AuditParamsSchema {
    path: String,
    #[serde(default = "keywrapr_mcp::default_format")]
    format: String,
    #[serde(default = "keywrapr_mcp::default_severity")]
    severity: String,
    #[serde(default = "keywrapr_mcp::default_audit_profile")]
    profile: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct FixPlanParamsSchema {
    path: String,
    #[serde(default = "keywrapr_mcp::default_fix_profile")]
    profile: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ExplainParams {
    rule_id: String,
}

#[derive(Clone, Default)]
struct KeywraprMcp;

#[tool_router(server_handler)]
impl KeywraprMcp {
    #[tool(description = "List all Keywrapr audit rule IDs with structured metadata")]
    fn list_rules(&self) -> String {
        keywrapr_mcp::list_rules_json()
    }

    #[tool(description = "Explain a Keywrapr audit rule (JSON: deadline, references, migration)")]
    fn explain_rule(&self, Parameters(p): Parameters<ExplainParams>) -> Result<String, String> {
        keywrapr_mcp::explain_rule_json(&p.rule_id)
    }

    #[tool(description = "Run Keywrapr crypto hygiene audit on a directory (read-only)")]
    fn audit_repo(&self, Parameters(p): Parameters<AuditParamsSchema>) -> Result<String, String> {
        keywrapr_mcp::audit_repo(&AuditParams {
            path: p.path,
            format: p.format,
            severity: p.severity,
            profile: p.profile,
        })
    }

    #[tool(
        description = "Dry-run fix plan: Level A diffs + Level B snippets (never writes disk)"
    )]
    fn keywrapr_fix_plan(
        &self,
        Parameters(p): Parameters<FixPlanParamsSchema>,
    ) -> Result<String, String> {
        keywrapr_mcp::keywrapr_fix_plan_json(&FixPlanParams {
            path: p.path,
            profile: p.profile,
        })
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