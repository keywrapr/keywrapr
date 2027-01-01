use keywrapr_audit::profile::AuditProfile;
use keywrapr_audit::scan::scan_source_for_test;
use std::path::PathBuf;

#[test]
fn detects_math_random_with_token_context() {
    let src = r#"
function f() {
  const sessionToken = Math.random();
}
"#;
    let findings =
        scan_source_for_test(PathBuf::from("app.js"), src, AuditProfile::Default);
    assert!(findings.iter().any(|f| f.id == "RAND-001"));
}

#[test]
fn detects_static_salt() {
    let src = r#"const k = crypto.scryptSync(pwd, "fixed-salt", 32);"#;
    let findings = scan_source_for_test(PathBuf::from("k.js"), src, AuditProfile::Default);
    assert!(findings.iter().any(|f| f.id == "CRYPTO-010"));
}
