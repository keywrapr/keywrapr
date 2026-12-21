use crate::report::{AuditReport, Finding, Severity};
use serde::Serialize;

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
struct SarifRule {
    id: String,
    name: String,
    short_description: SarifText,
    full_description: SarifText,
    default_configuration: SarifDefaultConfig,
}

#[derive(Serialize)]
struct SarifDefaultConfig {
    level: &'static str,
}

#[derive(Serialize)]
struct SarifText {
    text: String,
}

#[derive(Serialize)]
struct SarifResult {
    rule_id: String,
    level: &'static str,
    message: SarifText,
    locations: Vec<SarifLocation>,
}

#[derive(Serialize)]
struct SarifLocation {
    physical_location: SarifPhysicalLocation,
}

#[derive(Serialize)]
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
                    information_uri: "https://github.com/",
                    rules,
                },
            },
            results,
        }],
    };
    serde_json::to_string_pretty(&log)
}
