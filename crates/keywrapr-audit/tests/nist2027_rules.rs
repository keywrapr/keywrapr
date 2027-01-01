use keywrapr_audit::audit_path;
use keywrapr_audit::profile::AuditProfile;
use keywrapr_audit::report::Severity;
use keywrapr_audit::scan::scan_source_for_test;
use keywrapr_audit::AuditOptions;
use std::path::PathBuf;

fn fixtures_2027() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/2027")
}

#[test]
fn default_profile_skips_kw_2027_rules() {
    let src = r#"const x = "ssh-ed25519 AAA";"#;
    let findings =
        scan_source_for_test(PathBuf::from("t.js"), src, AuditProfile::Default);
    assert!(!findings.iter().any(|f| f.id.starts_with("KW-2027")));
}

#[test]
fn nist2027_fixture_triggers_all_rule_ids() {
    let options = AuditOptions {
        severities: Severity::parse_list("critical,high,medium,low,info"),
        profile: AuditProfile::Nist2027,
    };
    let report = audit_path(&fixtures_2027(), &options).expect("audit");
    let ids: Vec<_> = report.findings.iter().map(|f| f.id.as_str()).collect();

    for expected in [
        "KW-2027-001",
        "KW-2027-002",
        "KW-2027-003",
        "KW-2027-004",
        "KW-2027-005",
        "KW-2027-006",
        "KW-2027-007",
    ] {
        assert!(
            ids.iter().any(|id| *id == expected),
            "missing {expected}, got {ids:?}"
        );
    }
}

#[test]
fn kw_003_respects_keywrapr_ignore() {
    let options = AuditOptions {
        severities: Severity::parse_list("critical,high,medium,low,info"),
        profile: AuditProfile::Nist2027,
    };
    let only_ignored = fixtures_2027().join("kw_003_ignored.js");
    let report = audit_path(only_ignored.parent().unwrap(), &options).expect("audit");
    let pairing_on_ignored = report.findings.iter().any(|f| {
        f.id == "KW-2027-003" && f.file.contains("kw_003_ignored.js")
    });
    assert!(!pairing_on_ignored);
}

#[test]
fn x25519mlkem768_suppresses_kw_006_in_hybrid_file() {
    let options = AuditOptions {
        severities: Severity::parse_list("medium"),
        profile: AuditProfile::Nist2027,
    };
    let report = audit_path(&fixtures_2027(), &options).expect("audit");
    let lone = report.findings.iter().any(|f| {
        f.id == "KW-2027-006" && f.file.contains("kw_006_x25519_alone")
    });
    let hybrid = report.findings.iter().any(|f| {
        f.id == "KW-2027-006" && f.file.contains("kw_006_hybrid_ok")
    });
    assert!(lone, "expected KW-2027-006 on x25519 alone fixture");
    assert!(!hybrid, "X25519MLKEM768 must suppress KW-2027-006");
}

#[test]
fn nist2027_exit_code_fails_on_high_critical() {
    let options = AuditOptions {
        severities: Severity::parse_list("critical,high,medium,low,info"),
        profile: AuditProfile::Nist2027,
    };
    let report = audit_path(&fixtures_2027(), &options).expect("audit");
    assert_eq!(report.exit_code(), 1);
    assert!(report.profile.as_deref() == Some("nist-2027"));
    assert!(
        report
            .rules_evaluated
            .as_ref()
            .is_some_and(|r| r.iter().any(|id| id == "KW-2027-001"))
    );
}