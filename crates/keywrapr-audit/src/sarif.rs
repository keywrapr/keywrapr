use crate::report::{AuditReport, Finding, Severity};
use crate::rules::catalog;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize)]
struct SarifLog {
    #[serde(rename = "$schema")]
    schema: &'static str,
    version: &'static str,
    runs: Vec<SarifRun>,
}

#[derive(Serialize)]
struct SarifRun {
    tool: SarifTool,
    results: Vec<SarifResult>,
}

#[derive(Serialize)]
struct SarifTool {
    driver: SarifDriver,
}

#[derive(Serialize)]
struct SarifDriver {
    name: &'static str,
    version: String,
    information_uri: &'static str,
    rules: Vec<SarifRule>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifRule {
    id: String,
    name: String,
    short_description: SarifText,
    full_description: SarifText,
    default_configuration: SarifDefaultConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    help: Option<SarifHelp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    properties: Option<Value>,
}

#[derive(Serialize)]
struct SarifHelp {
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    markdown: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifDefaultConfig {
    level: &'static str,
}

#[derive(Serialize)]
struct SarifText {
    text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    rule_id: String,
    level: &'static str,
    message: SarifText,
    locations: Vec<SarifLocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    properties: Option<Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifLocation {
    physical_location: SarifPhysicalLocation,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifPhysicalLocation {
    artifact_location: SarifArtifactLocation,
    region: SarifRegion,
}

#[derive(Serialize)]
struct SarifArtifactLocation {
    uri: String,
}

#[derive(Serialize)]
struct SarifRegion {
    start_line: u32,
    start_column: u32,
}

fn severity_level(s: Severity) -> &'static str {
    match s {
        Severity::Critical | Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low | Severity::Info => "note",
    }
}

fn rule_properties(rule_id: &str) -> Option<Value> {
    let doc = catalog::explain(rule_id)?;
    let mut map = serde_json::Map::new();
    if let Some(deadline) = doc.deadline {
        map.insert("deadline".to_string(), json!(deadline));
    }
    if let Some(migration) = doc.migration {
        map.insert("migration".to_string(), json!(migration));
    }
    if map.is_empty() {
        None
    } else {
        Some(Value::Object(map))
    }
}

fn rule_help(rule_id: &str, remediation: &str) -> Option<SarifHelp> {
    let doc = catalog::explain(rule_id)?;
    let mut text = format!("{}\n\nRemediation: {remediation}", doc.description);
    if let Some(deadline) = doc.deadline {
        text.push_str(&format!("\nDeadline: {deadline}"));
    }
    if let Some(migration) = doc.migration {
        text.push_str(&format!("\nMigration: {migration}"));
    }
    let markdown = if rule_id.starts_with("KW-2027") {
        Some(format!(
            "**{id}** — {title}\n\n{desc}\n\n**Remediation:** {rem}",
            id = doc.id,
            title = doc.title,
            desc = doc.description,
            rem = doc.remediation
        ))
    } else {
        None
    };
    Some(SarifHelp {
        text,
        markdown,
    })
}

fn unique_rules(findings: &[Finding]) -> Vec<SarifRule> {
    let mut rules = Vec::new();
    for f in findings {
        if rules.iter().any(|r: &SarifRule| r.id == f.id) {
            continue;
        }
        rules.push(SarifRule {
            id: f.id.clone(),
            name: f.title.clone(),
            short_description: SarifText {
                text: f.title.clone(),
            },
            full_description: SarifText {
                text: f.message.clone(),
            },
            default_configuration: SarifDefaultConfig {
                level: severity_level(f.severity),
            },
            help: rule_help(&f.id, &f.remediation),
            properties: rule_properties(&f.id),
        });
    }
    rules
}

pub fn report_to_sarif(report: &AuditReport) -> Result<String, serde_json::Error> {
    let rules = unique_rules(&report.findings);
    let results: Vec<SarifResult> = report
        .findings
        .iter()
        .map(|f| SarifResult {
            rule_id: f.id.clone(),
            level: severity_level(f.severity),
            message: SarifText {
                text: format!("{} — {}", f.title, f.message),
            },
            locations: vec![SarifLocation {
                physical_location: SarifPhysicalLocation {
                    artifact_location: SarifArtifactLocation {
                        uri: f.file.clone(),
                    },
                    region: SarifRegion {
                        start_line: f.line,
                        start_column: f.column,
                    },
                },
            }],
            properties: rule_properties(&f.id),
        })
        .collect();

    let log = SarifLog {
        schema: "https://json.schemastore.org/sarif-2.1.0.json",
        version: "2.1.0",
        runs: vec![SarifRun {
            tool: SarifTool {
                driver: SarifDriver {
                    name: "keywrapr-audit",
                    version: report.version.clone(),
                    information_uri: "https://github.com/keywrapr/keywrapr",
                    rules,
                },
            },
            results,
        }],
    };
    serde_json::to_string_pretty(&log)
}