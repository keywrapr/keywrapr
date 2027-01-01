use keywrapr_audit::audit_path;
use keywrapr_audit::profile::AuditProfile;
use keywrapr_audit::report::Severity;
use keywrapr_audit::AuditOptions;
use std::path::PathBuf;

#[test]
fn sandbox_has_expected_findings() {
    let root =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/sandbox-express-mongo");
    let options = AuditOptions {
        severities: Severity::parse_list("critical,high,medium,low,info"),
        profile: AuditProfile::Default,
    };
    let report = audit_path(&root, &options).expect("audit");
    assert!(report.summary.critical >= 1, "expected SECRET-001 on .env");
    assert!(report.summary.high >= 1, "expected weak crypto findings");
    let ids: Vec<_> = report.findings.iter().map(|f| f.id.as_str()).collect();
    assert!(ids.contains(&"SECRET-001"));
    assert!(ids.contains(&"RAND-001") || ids.contains(&"CRYPTO-002"));
}
