use assert_cmd::Command;
use std::fs;
use tempfile::TempDir;

fn bin() -> Command {
    Command::cargo_bin("keywrapr").expect("bin")
}

#[test]
fn json_report_signature_round_trip() {
    let dir = TempDir::new().expect("tmp");
    let seed = dir.path().join("report.seed");
    bin()
        .args(["keygen", "--out"])
        .arg(&seed)
        .assert()
        .success();

    let signature = dir.path().join("report.sig");
    let audit = bin()
        .args([
            "audit",
            "../../examples/sandbox-express-mongo",
            "--format",
            "json",
            "--sign-seed",
        ])
        .arg(&seed)
        .arg("--signature-out")
        .arg(&signature)
        .assert()
        .code(1);
    let report = dir.path().join("report.json");
    fs::write(&report, audit.get_output().stdout.as_slice()).expect("report");

    let public_key = dir.path().join("report.seed.pub");
    bin()
        .args(["verify", "--report"])
        .arg(&report)
        .arg("--signature")
        .arg(&signature)
        .arg("--public-key")
        .arg(&public_key)
        .assert()
        .success();

    let mut tampered = fs::read(&report).expect("read");
    tampered.push(b' ');
    let bad = dir.path().join("bad.json");
    fs::write(&bad, tampered).expect("bad");
    bin()
        .args(["verify", "--report"])
        .arg(&bad)
        .arg("--signature")
        .arg(&signature)
        .arg("--public-key")
        .arg(&public_key)
        .assert()
        .code(1);
}

#[test]
fn enterprise_suite_is_refused() {
    bin()
        .args([
            "audit",
            "../../examples/sandbox-express-mongo",
            "--suite",
            "aes256gcm",
        ])
        .assert()
        .code(2);
}

#[test]
fn suites_lists_standard_as_open() {
    bin()
        .arg("suites")
        .assert()
        .success()
        .stdout(predicates::str::contains("standard\topen"));
}
