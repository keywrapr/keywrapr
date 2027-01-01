use crate::{REPORT_VERSION, TOOL_VERSION};
use chrono::Utc;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn parse_list(s: &str) -> Vec<Self> {
        let mut out = Vec::new();
        for part in s.split(',') {
            let p = part.trim().to_lowercase();
            if p.is_empty() {
                continue;
            }
            let sev = match p.as_str() {
                "info" => Severity::Info,
                "low" => Severity::Low,
                "medium" => Severity::Medium,
                "high" => Severity::High,
                "critical" => Severity::Critical,
                _ => continue,
            };
            if !out.contains(&sev) {
                out.push(sev);
            }
        }
        if out.is_empty() {
            return vec![
                Severity::Critical,
                Severity::High,
                Severity::Medium,
                Severity::Low,
                Severity::Info,
            ];
        }
        out
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub id: String,
    pub severity: Severity,
    pub title: String,
    pub file: String,
    pub line: u32,
    pub column: u32,
    pub message: String,
    pub remediation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
    pub info: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    pub tool: String,
    pub version: String,
    pub report_version: String,
    pub scanned_at: String,
    pub root: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_evaluated: Option<Vec<String>>,
    pub summary: Summary,
    pub findings: Vec<Finding>,
}

impl AuditReport {
    pub fn new(
        root: PathBuf,
        findings: Vec<Finding>,
        profile: Option<String>,
        rules_evaluated: Option<Vec<String>>,
    ) -> Self {
        let mut summary = Summary {
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
            info: 0,
        };
        for f in &findings {
            match f.severity {
                Severity::Critical => summary.critical += 1,
                Severity::High => summary.high += 1,
                Severity::Medium => summary.medium += 1,
                Severity::Low => summary.low += 1,
                Severity::Info => summary.info += 1,
            }
        }
        Self {
            tool: "keywrapr-audit".to_string(),
            version: TOOL_VERSION.to_string(),
            report_version: REPORT_VERSION.to_string(),
            scanned_at: Utc::now().to_rfc3339(),
            root: root.display().to_string(),
            profile,
            rules_evaluated,
            summary,
            findings,
        }
    }

    pub fn exit_code(&self) -> i32 {
        if self.summary.critical > 0 || self.summary.high > 0 {
            1
        } else {
            0
        }
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn to_text(&self) -> String {
        let mut lines = vec![
            format!(
                "Keywrapr audit {} (report {})",
                self.version, self.report_version
            ),
            format!("Root: {}", self.root),
            format!(
                "Findings: critical={} high={} medium={} low={} info={}",
                self.summary.critical,
                self.summary.high,
                self.summary.medium,
                self.summary.low,
                self.summary.info
            ),
            String::new(),
        ];
        for f in &self.findings {
            lines.push(format!(
                "[{:?}] {} {}:{}:{} — {}",
                f.severity, f.id, f.file, f.line, f.column, f.title
            ));
            lines.push(format!("  {}", f.message));
            lines.push(format!("  → {}", f.remediation));
            lines.push(String::new());
        }
        lines.join("\n")
    }
}
