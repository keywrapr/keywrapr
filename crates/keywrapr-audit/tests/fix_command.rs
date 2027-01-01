use assert_cmd::Command;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

fn bin() -> Command {
    Command::cargo_bin("keywrapr").expect("bin")
}

fn write_cert_fixture(dir: &std::path::Path) {
    fs::write(
        dir.join("gen_cert.sh"),
        "#!/bin/sh\nopenssl ecparam -name prime256v1 -genkey -noout -out key.pem\n",
    )
    .expect("write");
}

fn write_weak_js(dir: &std::path::Path) {
    fs::write(
        dir.join("cipher.js"),
        "const c = crypto.createCipher('aes-128-ecb', key);\n",
    )
    .expect("write");
}

#[test]
fn fix_dry_run_does_not_modify_source() {
    let dir = TempDir::new().expect("tmp");
    write_cert_fixture(dir.path());
    let before = fs::read_to_string(dir.path().join("gen_cert.sh")).expect("read");

    bin()
        .args(["fix"])
        .arg(dir.path())
        .args(["--profile", "nist-2027"])
        .assert()
        .success();

    let after = fs::read_to_string(dir.path().join("gen_cert.sh")).expect("read");
    assert_eq!(before, after);
    assert!(before.contains("prime256v1"));
}

#[test]
fn fix_apply_level_a_on_temp_copy() {
    let dir = TempDir::new().expect("tmp");
    write_cert_fixture(dir.path());

    bin()
        .args(["fix"])
        .arg(dir.path())
        .args(["--profile", "nist-2027", "--apply"])
        .assert()
        .success();

    let content = fs::read_to_string(dir.path().join("gen_cert.sh")).expect("read");
    assert!(content.contains("secp384r1"));
    assert!(!content.contains("prime256v1"));
}

#[test]
fn fix_format_patch_stdout() {
    let dir = TempDir::new().expect("tmp");
    write_cert_fixture(dir.path());

    let out = bin()
        .args(["fix"])
        .arg(dir.path())
        .args(["--profile", "nist-2027", "--format", "patch"])
        .assert()
        .success();
    let text = String::from_utf8_lossy(&out.get_output().stdout);
    assert!(text.contains("--- a/gen_cert.sh"));
    assert!(text.contains("secp384r1"));
}

#[test]
fn fix_format_json_includes_fix_action() {
    let dir = TempDir::new().expect("tmp");
    write_cert_fixture(dir.path());

    let out = bin()
        .args(["fix"])
        .arg(dir.path())
        .args(["--profile", "nist-2027", "--format", "json"])
        .assert()
        .success();
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).expect("json");
    let actions = v["actions"].as_array().expect("actions");
    assert!(actions.iter().any(|a| a["level"] == "Deterministic"));
}

#[test]
fn fix_level_b_shield_snippet_for_weak_cipher() {
    let dir = TempDir::new().expect("tmp");
    write_weak_js(dir.path());

    let out = bin()
        .args(["fix"])
        .arg(dir.path())
        .args(["--profile", "default", "--format", "json"])
        .assert()
        .code(1);
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).expect("json");
    let guided = v["actions"]
        .as_array()
        .expect("actions")
        .iter()
        .find(|a| a["level"] == "Guided" && a["snippet"].as_str().is_some());
    assert!(guided.is_some());
    assert!(
        guided.unwrap()["snippet"]
            .as_str()
            .unwrap()
            .contains("@keywrapr/shield")
    );
}

#[test]
fn fix_level_b_core_snippet_for_rust_finding() {
    let dir = TempDir::new().expect("tmp");
    fs::write(
        dir.path().join("app.rs"),
        "fn main() { let _ = ring::agreement::agree_ephemeral(); let c = prime256v1; }",
    )
    .expect("write");

    let out = bin()
        .args(["fix"])
        .arg(dir.path())
        .args(["--profile", "nist-2027", "--format", "text"])
        .assert()
        .code(1);
    let text = String::from_utf8_lossy(&out.get_output().stdout);
    assert!(text.contains("keywrapr_core") || text.contains("seal_pqc2"));
}

#[test]
fn sarif_nist2027_kw_rules_have_error_level_and_properties() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/2027");
    let out = bin()
        .args(["audit"])
        .arg(&root)
        .args(["--profile", "nist-2027", "--format", "sarif"])
        .assert()
        .code(1);
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).expect("sarif");
    let rules = v["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .expect("rules");
    let kw = rules
        .iter()
        .find(|r| r["id"] == "KW-2027-004")
        .expect("KW-2027-004 rule");
    assert_eq!(kw["defaultConfiguration"]["level"], "error");
    assert!(kw["properties"]["deadline"].is_string());
    assert!(kw["help"]["text"].is_string());

    let results = v["runs"][0]["results"].as_array().expect("results");
    let hit = results
        .iter()
        .find(|r| r["ruleId"] == "KW-2027-004")
        .expect("result");
    assert_eq!(hit["level"], "error");
}