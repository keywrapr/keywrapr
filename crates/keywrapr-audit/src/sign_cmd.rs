//! Lecture des fichiers de signature. La crypto reste dans `keywrapr-core`.

use keywrapr_core::sign::{self, SIGNATURE_PREFIX};
use keywrapr_core::suite::{self, Suite};
use std::fs;
use std::path::{Path, PathBuf};

pub fn write_keygen(out: &Path) -> Result<PathBuf, String> {
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let seed = sign::generate_signing_seed().map_err(|e| e.to_string())?;
    let public_key = sign::verifying_key_bytes(&seed).map_err(|e| e.to_string())?;
    fs::write(out, seed).map_err(|e| format!("write seed: {e}"))?;
    let mut public_path = out.as_os_str().to_owned();
    public_path.push(".pub");
    let public_path = PathBuf::from(public_path);
    fs::write(&public_path, public_key).map_err(|e| format!("write public key: {e}"))?;
    Ok(public_path)
}

pub fn sign_json(seed_path: &Path, report: &[u8]) -> Result<String, String> {
    let seed = fs::read(seed_path).map_err(|e| format!("read seed: {e}"))?;
    sign::sign_audit_report(&seed, report).map_err(|e| e.to_string())
}

pub fn verify_files(report: &Path, signature: &Path, public_key: &Path) -> Result<(), String> {
    let report_bytes = fs::read(report).map_err(|e| format!("read report: {e}"))?;
    let signature = fs::read_to_string(signature).map_err(|e| format!("read signature: {e}"))?;
    if !signature.trim().starts_with(SIGNATURE_PREFIX) {
        return Err(format!("signature must start with {SIGNATURE_PREFIX}"));
    }
    let public_key = fs::read(public_key).map_err(|e| format!("read public key: {e}"))?;
    sign::verify_audit_report(&public_key, &report_bytes, &signature).map_err(|e| e.to_string())
}

pub fn suites_text() -> String {
    let mut out = String::new();
    for suite in suite::all() {
        let availability = match suite.availability() {
            suite::SuiteAvailability::Open => "open",
            suite::SuiteAvailability::Enterprise => "enterprise",
        };
        out.push_str(&format!(
            "{}\t{}\t{}\n",
            suite.name(),
            availability,
            suite.summary()
        ));
    }
    out
}

pub fn require_suite(name: &str) -> Result<Suite, String> {
    let suite = Suite::parse(name).map_err(|e| e.to_string())?;
    suite.require_open().map_err(|e| e.to_string())?;
    Ok(suite)
}
