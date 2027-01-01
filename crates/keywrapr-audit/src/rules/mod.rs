pub mod catalog;
pub mod nist2027;

use crate::profile::AuditProfile;

use crate::report::{Finding, Severity};
use regex::Regex;
use std::path::Path;
use std::sync::OnceLock;

fn re_md5_sha1() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\b(md5|sha-?1)\b").expect("regex"))
}

fn re_weak_cipher() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(createCipher\(|/ecb|aes-128-cbc|aes-256-cbc|des-|rc4)").expect("regex")
    })
}

fn re_rsa() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\brsa\b").expect("regex"))
}

fn re_math_random() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"Math\.random\s*\(").expect("regex"))
}

fn re_static_salt() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?i)(scryptSync|pbkdf2Sync|pbkdf2)\s*\([^)]*["'][^"']{3,}["']"#)
            .expect("regex")
    })
}

fn re_dev_secret() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"(?i)dev-only|changeme|password123|secret.?=.?["']test"#).expect("regex")
    })
}

fn re_token_eq() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(token|mac|signature|hash|secret)\w*\s*===?\s*|===?\s*\w*(token|mac|signature|hash|secret)",
        )
        .expect("regex")
    })
}

const SENSITIVE: &[&str] = &[
    "password",
    "token",
    "secret",
    "key",
    "credential",
    "session",
];

pub fn secret_env_committed(path: &Path, findings: &mut Vec<Finding>) {
    let file = path.display().to_string();
    findings.push(Finding {
        id: "SECRET-001".to_string(),
        severity: Severity::Critical,
        title: "Fichier .env versionné".to_string(),
        file,
        line: 1,
        column: 1,
        message:
            "Un fichier .env ou variante (hors .example) est présent dans l’arborescence scannée."
                .to_string(),
        remediation: "Retirer du dépôt, ajouter à .gitignore, fournir .env.example sans secrets."
            .to_string(),
        docs_url: Some("docs/AUDIT_RULES.md#secret-001".to_string()),
    });
}

pub fn scan_source(
    rel: &Path,
    content: &str,
    profile: AuditProfile,
    findings: &mut Vec<Finding>,
) {
    for (i, line) in content.lines().enumerate() {
        let line_no = (i + 1) as u32;
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        let context = context_window(content, i);
        check_weak_hash(rel, line, line_no, &context, findings);
        check_weak_cipher(rel, line, line_no, findings);
        check_rsa(rel, line, line_no, findings);
        check_math_random(rel, line, line_no, &context, findings);
        check_static_salt(rel, line, line_no, findings);
        check_timing_eq(rel, line, line_no, findings);
        check_dev_secret(rel, line, line_no, findings);
    }
    if profile.runs_nist2027_rules() {
        nist2027::scan_nist2027(rel, content, findings);
    }
}

fn context_window(content: &str, line_idx: usize) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let start = line_idx.saturating_sub(3);
    let end = (line_idx + 4).min(lines.len());
    lines[start..end].join("\n").to_lowercase()
}

fn has_sensitive_context(context: &str) -> bool {
    SENSITIVE.iter().any(|w| context.contains(w))
}

#[allow(clippy::too_many_arguments)]
fn push(
    findings: &mut Vec<Finding>,
    id: &str,
    severity: Severity,
    title: &str,
    rel: &Path,
    line: u32,
    message: String,
    remediation: String,
) {
    findings.push(Finding {
        id: id.to_string(),
        severity,
        title: title.to_string(),
        file: rel.display().to_string(),
        line,
        column: 1,
        message,
        remediation,
        docs_url: Some(format!("docs/AUDIT_RULES.md#{}", id.to_lowercase())),
    });
}

fn check_weak_hash(
    rel: &Path,
    line: &str,
    line_no: u32,
    context: &str,
    findings: &mut Vec<Finding>,
) {
    if !re_md5_sha1().is_match(line) {
        return;
    }
    let sev = if has_sensitive_context(context) {
        Severity::High
    } else {
        Severity::Medium
    };
    push(
        findings,
        "CRYPTO-001",
        sev,
        "Hash faible (MD5/SHA-1)",
        rel,
        line_no,
        "MD5 ou SHA-1 détecté ; éviter pour secrets ou intégrité sécurité.".to_string(),
        "Préférer SHA-256+ ou AEAD pour données sensibles.".to_string(),
    );
}

fn check_weak_cipher(rel: &Path, line: &str, line_no: u32, findings: &mut Vec<Finding>) {
    if re_weak_cipher().is_match(line) {
        push(
            findings,
            "CRYPTO-002",
            Severity::High,
            "Mode chiffrement faible",
            rel,
            line_no,
            "Chiffrement potentiellement faible (ECB/CBC legacy, createCipher).".to_string(),
            "Utiliser AES-GCM ou ChaCha20-Poly1305 via API modernes.".to_string(),
        );
    }
}

fn check_rsa(rel: &Path, line: &str, line_no: u32, findings: &mut Vec<Finding>) {
    if re_rsa().is_match(line) && !line.contains("//") {
        push(
            findings,
            "CRYPTO-003",
            Severity::High,
            "RSA dans code applicatif",
            rel,
            line_no,
            "Usage RSA détecté ; planifier migration et hybride PQC si données longue durée."
                .to_string(),
            "Préférer ECDH P-384 ou hybride ML-KEM ; cible post-2027 : pas Ed25519/X25519 seuls — voir keywrapr explain CRYPTO-003.".to_string(),
        );
    }
}

fn check_math_random(
    rel: &Path,
    line: &str,
    line_no: u32,
    context: &str,
    findings: &mut Vec<Finding>,
) {
    if !re_math_random().is_match(line) {
        return;
    }
    let sev = if has_sensitive_context(context) {
        Severity::High
    } else {
        Severity::Medium
    };
    push(
        findings,
        "RAND-001",
        sev,
        "Math.random pour aléa",
        rel,
        line_no,
        "Math.random() n’est pas cryptographiquement sûr.".to_string(),
        "Utiliser crypto.randomBytes (Node) ou OsRng (Rust).".to_string(),
    );
}

fn check_static_salt(rel: &Path, line: &str, line_no: u32, findings: &mut Vec<Finding>) {
    if re_static_salt().is_match(line) {
        push(
            findings,
            "CRYPTO-010",
            Severity::Medium,
            "Sel statique en KDF",
            rel,
            line_no,
            "Sel littéral dans scrypt/pbkdf2 — préférer sel aléatoire par enregistrement."
                .to_string(),
            "Générer sel avec CSPRNG ; dériver clés via HKDF.".to_string(),
        );
    }
}

fn check_timing_eq(rel: &Path, line: &str, line_no: u32, findings: &mut Vec<Finding>) {
    if line.contains("timingSafeEqual") || line.contains("ct_eq") {
        return;
    }
    if re_token_eq().is_match(line) {
        push(
            findings,
            "TIMING-001",
            Severity::Medium,
            "Comparaison non constant-time",
            rel,
            line_no,
            "Comparaison == sur nom évoquant token/MAC/signature.".to_string(),
            "Utiliser crypto.timingSafeEqual ou subtle::ConstantTimeEq.".to_string(),
        );
    }
}

fn check_dev_secret(rel: &Path, line: &str, line_no: u32, findings: &mut Vec<Finding>) {
    if re_dev_secret().is_match(line) {
        push(
            findings,
            "ENV-001",
            Severity::Low,
            "Secret de développement faible",
            rel,
            line_no,
            "Motif de secret de dev ou faible détecté.".to_string(),
            "Interdire en production (NODE_ENV) ; secret ≥ 32 octets aléatoires.".to_string(),
        );
    }
}
