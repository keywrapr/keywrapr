use keywrapr_audit::audit_path;
use keywrapr_audit::profile::AuditProfile;
use keywrapr_audit::report::Severity;
use keywrapr_audit::sarif;
use keywrapr_audit::AuditOptions;
use std::path::PathBuf;

#[test]
fn sarif_output_is_valid_json_with_runs() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/sandbox-express-mongo");
    let report = audit_path(
        &root,
        &AuditOptions {
            severities: Severity::parse_list("critical,high"),
            profile: AuditProfile::Default,
        },
    )
    .expect("audit");
    let sarif = sarif::report_to_sarif(&report).expect("sarif");
    let v: serde_json::Value = serde_json::from_str(&sarif).expect("json");
    assert_eq!(v["version"], "2.1.0");
    assert!(v["runs"][0]["results"].as_array().unwrap().len() >= 1);
}
