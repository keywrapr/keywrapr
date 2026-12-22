//! Lecture des fichiers de signature. La crypto reste dans `keywrapr-core`.

use keywrapr_core::error::KeywraprError;
use keywrapr_core::sign::{self, SIGNATURE_PREFIX};
use keywrapr_core::suite::{self, Suite};
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use zeroize::Zeroize;

#[derive(Debug)]
pub enum SignCmdError {
    Message(String),
    Crypto(KeywraprError),
}

impl SignCmdError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Crypto(KeywraprError::SignatureInvalid) => 1,
            _ => 2,
        }
    }
}

impl fmt::Display for SignCmdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Message(message) => write!(f, "{message}"),
            Self::Crypto(error) => write!(f, "{error}"),
        }
    }
}

pub fn write_keygen(out: &Path) -> Result<PathBuf, SignCmdError> {
    if out.exists() {
        return Err(SignCmdError::Message(format!(
            "refusing to overwrite {}",
            out.display()
        )));
    }
    let mut seed = sign::generate_signing_seed().map_err(SignCmdError::Crypto)?;
    let public_key = match sign::verifying_key_bytes(&seed) {
        Ok(bytes) => bytes,
        Err(error) => {
            seed.zeroize();
            return Err(SignCmdError::Crypto(error));
        }
    };
    let write_seed = write_private(out, &seed);
    seed.zeroize();
    write_seed?;
    let mut public_path = out.as_os_str().to_owned();
    public_path.push(".pub");
    let public_path = PathBuf::from(public_path);
    fs::write(&public_path, public_key)
        .map_err(|e| SignCmdError::Message(format!("write public key: {e}")))?;
    Ok(public_path)
}

pub fn sign_json(seed_path: &Path, report: &[u8]) -> Result<String, SignCmdError> {
    let mut seed =
        fs::read(seed_path).map_err(|e| SignCmdError::Message(format!("read seed: {e}")))?;
    let result = sign::sign_audit_report(&seed, report).map_err(SignCmdError::Crypto);
    seed.zeroize();
    result
}

pub fn verify_files(
    report: &Path,
    signature: &Path,
    public_key: &Path,
) -> Result<(), SignCmdError> {
    let report_bytes =
        fs::read(report).map_err(|e| SignCmdError::Message(format!("read report: {e}")))?;
    let signature = fs::read_to_string(signature)
        .map_err(|e| SignCmdError::Message(format!("read signature: {e}")))?;
    if !signature.trim().starts_with(SIGNATURE_PREFIX) {
        return Err(SignCmdError::Crypto(KeywraprError::SignatureInvalid));
    }
    let public_key =
        fs::read(public_key).map_err(|e| SignCmdError::Message(format!("read public key: {e}")))?;
    sign::verify_audit_report(&public_key, &report_bytes, &signature).map_err(SignCmdError::Crypto)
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

fn write_private(path: &Path, bytes: &[u8]) -> Result<(), SignCmdError> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|e| SignCmdError::Message(format!("write seed: {e}")))?;
    file.write_all(bytes)
        .map_err(|e| SignCmdError::Message(format!("write seed: {e}")))?;
    #[cfg(windows)]
    restrict_to_current_user(path)?;
    Ok(())
}

#[cfg(windows)]
fn restrict_to_current_user(path: &Path) -> Result<(), SignCmdError> {
    let who = std::process::Command::new("whoami")
        .output()
        .map_err(|e| SignCmdError::Message(format!("whoami: {e}")))?;
    if !who.status.success() {
        return Err(SignCmdError::Message(
            "whoami failed while locking the seed file".to_string(),
        ));
    }
    let user = String::from_utf8_lossy(&who.stdout).trim().to_string();
    if user.is_empty() {
        return Err(SignCmdError::Message(
            "empty user while locking the seed file".to_string(),
        ));
    }
    let grant = format!("{user}:(R,W)");
    let status = std::process::Command::new("icacls")
        .arg(path)
        .args(["/inheritance:r", "/grant:r", &grant])
        .status()
        .map_err(|e| SignCmdError::Message(format!("icacls: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SignCmdError::Message(format!(
            "icacls failed to restrict {}",
            path.display()
        )))
    }
}
