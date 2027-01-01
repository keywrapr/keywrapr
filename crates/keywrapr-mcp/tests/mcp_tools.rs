use keywrapr_mcp::{AuditParams, FixPlanParams};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

fn fixtures_2027() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../keywrapr-audit/tests/fixtures/2027")
}

#[test]
fn list_rules_includes_kw_2027_with_structured_fields() {
    let json = keywrapr_mcp::list_rules_json();
    let rows: Vec<serde_json::Value> = serde_json::from_str(&json).expect("json");
  let kw = rows
        .iter()
        .find(|r| r["id"] == "KW-2027-004")
        .expect("KW-2027-004");
    assert!(kw["deadline"].is_string());
    assert!(kw["references"].is_array());
    assert!(kw["migration"].is_string());
}

#[test]
fn explain_rule_returns_structured_json() {
    let out = keywrapr_mcp::explain_rule_json("KW-2027-006").expect("explain");
    let v: serde_json::Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["id"], "KW-2027-006");
    assert!(v["deadline"].is_string());
}

#[test]
fn audit_repo_nist2027_profile_returns_kw_findings() {
    let out = keywrapr_mcp::audit_repo(&AuditParams {
        path: fixtures_2027().display().to_string(),
        format: "json".to_string(),
        severity: "critical,high,medium,low,info".to_string(),
        profile: "nist-2027".to_string(),
    })
    .expect("audit");
    let v: serde_json::Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["profile"], "nist-2027");
    let ids: Vec<_> = v["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter_map(|f| f["id"].as_str())
        .collect();
    assert!(ids.iter().any(|id| id.starts_with("KW-2027")));
}

#[test]
fn keywrapr_fix_plan_dry_run_json() {
    let dir = TempDir::new().expect("tmp");
    fs::write(
        dir.path().join("gen.sh"),
        "openssl ecparam -name prime256v1 -genkey\n",
    )
    .expect("write");

    let out = keywrapr_mcp::keywrapr_fix_plan_json(&FixPlanParams {
        path: dir.path().to_string_lossy().to_string(),
        profile: "nist-2027".to_string(),
    })
    .expect("plan");
    let v: serde_json::Value = serde_json::from_str(&out).expect("json");
    assert_eq!(v["profile"], "nist-2027");
    assert!(v["findings"].is_array());
    let actions = v["actions"].as_array().expect("actions");
    assert!(actions.iter().any(|a| a["level"] == "Deterministic"));

    let disk = fs::read_to_string(dir.path().join("gen.sh")).expect("read");
    assert!(disk.contains("prime256v1"));
}