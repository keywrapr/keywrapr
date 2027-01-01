//! Commande `keywrapr fix` — plan de remédiation Niveau A/B.

mod level_a;
mod level_b;
mod patch;

use crate::profile::AuditProfile;
use crate::report::Finding;
use crate::{audit_path, AuditOptions};
use level_a::{line_replace_from, scan_level_a, LevelAPatch};
use patch::{apply_line_replaces, unified_diff, write_if_changed};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub use patch::LineReplace;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum FixActionLevel {
    Deterministic,
    Guided,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixAction {
    pub rule_id: String,
    pub file: String,
    pub line: u32,
    pub level: FixActionLevel,
    pub confidence: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unified_diff: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FixPlan {
    pub profile: String,
    pub findings: Vec<Finding>,
    pub actions: Vec<FixAction>,
    pub applied_deterministic: u32,
    pub remaining_guided: u32,
    #[serde(skip)]
    pub audit_exit_code: i32,
}

pub struct FixOptions {
    pub profile: AuditProfile,
    pub apply: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixOutputFormat {
    Text,
    Patch,
    Json,
}

impl FixOutputFormat {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "text" => Ok(Self::Text),
            "patch" => Ok(Self::Patch),
            "json" => Ok(Self::Json),
            _ => Err(format!("Unknown fix format '{s}': use text, patch, or json")),
        }
    }
}

/// Construit un plan de remédiation sans écrire sur stdout (MCP / API).
pub fn build_fix_plan(root: &Path, options: &FixOptions) -> Result<FixPlan, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("Cannot read root {}: {e}", root.display()))?;

    let audit_options = AuditOptions {
        severities: crate::report::Severity::parse_list("critical,high,medium,low,info"),
        profile: options.profile,
    };
    let report = audit_path(&root, &audit_options)?;

    let mut actions: Vec<FixAction> = Vec::new();
    let mut patches_by_file: HashMap<PathBuf, Vec<LevelAPatch>> = HashMap::new();

    for entry in WalkDir::new(&root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| !should_skip_dir(e.path()))
    {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().is_file() || !is_scannable(entry.path()) {
            continue;
        }
        let abs = entry.path();
        let rel = abs.strip_prefix(&root).unwrap_or(abs).to_path_buf();
        let content = std::fs::read_to_string(abs)
            .map_err(|e| format!("read {}: {e}", abs.display()))?;
        let mut level_a = Vec::new();
        scan_level_a(&rel, &content, &mut level_a);
        if !level_a.is_empty() {
            patches_by_file.insert(abs.to_path_buf(), level_a);
        }
    }

    let mut deter_lines: HashSet<(String, u32)> = HashSet::new();

    for (abs, patches) in &patches_by_file {
        let rel = abs.strip_prefix(&root).unwrap_or(abs);
        let rel_s = rel.display().to_string();
        let content = std::fs::read_to_string(abs)
            .map_err(|e| format!("read {}: {e}", abs.display()))?;
        let replaces: Vec<_> = patches.iter().map(line_replace_from).collect();
        let after = apply_line_replaces(&content, replaces.clone());
        let diff = unified_diff(&rel_s, &content, &after);
        let diff_opt = if diff.is_empty() {
            None
        } else {
            Some(diff)
        };

        for (idx, p) in patches.iter().enumerate() {
            deter_lines.insert((rel_s.clone(), p.line));
            actions.push(FixAction {
                rule_id: p.rule_id.to_string(),
                file: rel_s.clone(),
                line: p.line,
                level: FixActionLevel::Deterministic,
                confidence: "high".to_string(),
                description: p.description.clone(),
                unified_diff: if idx == 0 {
                    diff_opt.clone()
                } else {
                    None
                },
                snippet: None,
            });
        }
    }

    for finding in &report.findings {
        let key = (finding.file.clone(), finding.line);
        if deter_lines.contains(&key) {
            continue;
        }
        let rel_path = PathBuf::from(&finding.file);
        if let Some((desc, snippet)) = level_b::guided_for_finding(finding, &rel_path) {
            actions.push(FixAction {
                rule_id: finding.id.clone(),
                file: finding.file.clone(),
                line: finding.line,
                level: FixActionLevel::Guided,
                confidence: if snippet.is_empty() {
                    "medium".to_string()
                } else {
                    "high".to_string()
                },
                description: desc,
                unified_diff: None,
                snippet: if snippet.is_empty() {
                    None
                } else {
                    Some(snippet)
                },
            });
        }
    }

    let mut applied = 0u32;
    if options.apply {
        for (abs, patches) in patches_by_file {
            let content = std::fs::read_to_string(&abs)
                .map_err(|e| format!("read {}: {e}", abs.display()))?;
            let replaces: Vec<_> = patches.iter().map(line_replace_from).collect();
            let after = apply_line_replaces(&content, replaces);
            if write_if_changed(&abs, &after)? {
                applied += 1;
            }
        }
    }

    let remaining_guided = actions
        .iter()
        .filter(|a| a.level == FixActionLevel::Guided)
        .count() as u32;

    Ok(FixPlan {
        profile: options.profile.as_report_str().to_string(),
        findings: report.findings.clone(),
        applied_deterministic: if options.apply {
            applied
        } else {
            0
        },
        remaining_guided,
        actions,
        audit_exit_code: report.exit_code(),
    })
}

/// Dry-run MCP : ne modifie jamais le disque.
pub fn fix_plan_path(root: &Path, profile: AuditProfile) -> Result<FixPlan, String> {
    build_fix_plan(
        root,
        &FixOptions {
            profile,
            apply: false,
        },
    )
}

pub fn fix_path(
    root: &Path,
    options: &FixOptions,
    format: FixOutputFormat,
) -> Result<FixPlan, String> {
    let plan = build_fix_plan(root, options)?;
    render_output(&plan, format)?;
    Ok(plan)
}

fn render_output(plan: &FixPlan, format: FixOutputFormat) -> Result<(), String> {
    match format {
        FixOutputFormat::Json => {
            let json = serde_json::to_string_pretty(plan).map_err(|e| e.to_string())?;
            println!("{json}");
        }
        FixOutputFormat::Patch => {
            let mut combined = String::new();
            for a in &plan.actions {
                if a.level == FixActionLevel::Deterministic {
                    if let Some(d) = &a.unified_diff {
                        combined.push_str(d);
                        if !d.ends_with('\n') {
                            combined.push('\n');
                        }
                    }
                }
            }
            print!("{combined}");
        }
        FixOutputFormat::Text => {
            println!("Keywrapr fix plan (profile={})", plan.profile);
            println!(
                "Deterministic: {} action(s) | Guided: {} (not auto-applied)",
                plan.actions
                    .iter()
                    .filter(|a| a.level == FixActionLevel::Deterministic)
                    .count(),
                plan.remaining_guided
            );
            if plan.applied_deterministic > 0 {
                println!("Applied {} file(s) (Niveau A).", plan.applied_deterministic);
            }
            for a in &plan.actions {
                let tag = match a.level {
                    FixActionLevel::Deterministic => "Deterministic",
                    FixActionLevel::Guided => "Guided",
                };
                println!(
                    "[{tag}] {} {}:{} — {}",
                    a.rule_id, a.file, a.line, a.description
                );
                if let Some(d) = &a.unified_diff {
                    if matches!(a.level, FixActionLevel::Deterministic) {
                        print!("{d}");
                    }
                }
                if let Some(s) = &a.snippet {
                    println!("--- snippet ---\n{s}--- end snippet ---");
                }
            }
        }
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

fn is_scannable(path: &Path) -> bool {
    const EXTS: &[&str] = &[
        "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "rs", "env", "conf", "sh",
    ];
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| EXTS.contains(&ext))
        .unwrap_or(false)
}