//! Règles NSA/NIST/CISA/ANSSI — jalons migration 2027 (profils `nist-2027` / `cnsa2`).

use crate::report::{Finding, Severity};
use regex::Regex;
use std::path::Path;
use std::sync::OnceLock;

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

fn re_kw001() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"(?i)(ssh-dss|\bdsa\b|createSign\s*\(\s*'DSA'|createSign\s*\(\s*"DSA"|openssl\s+dsa|-----BEGIN DSA PRIVATE KEY-----)"#,
        )
        .expect("regex")
    })
}

fn re_kw002() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(modp1024s160|modp2048s22[46]|modp2048s256|\bdh22\b|\bdh23\b|\bdh24\b|ike=modp)",
        )
        .expect("regex")
    })
}

fn re_kw003_pairing() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(\bbn254\b|bls12[-_]381|\bpairing\b)").expect("regex")
    })
}

fn re_kw004_p256() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(prime256v1|secp256r1|P-256|ES256|ECDSA_P256|ecparam\s+-name\s+prime256v1)",
        )
        .expect("regex")
    })
}

fn re_kw005_ed25519() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(ssh-ed25519|ssh-keygen\s+-t\s+ed25519|ed25519_dalek|\bEd25519\b)",
        )
        .expect("regex")
    })
}

fn re_kw006_x25519_line() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)\bX25519\b").expect("regex"))
}

fn re_kw007_high() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(rsa:2048|\bRS256\b|key_size\s*=\s*2048|rsa_2048|\b2048\b.*\brsa\b)")
            .expect("regex")
    })
}

fn re_kw007_info() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(P-384|secp384r1|prime384v1|rsa:3072|RSA-3072|\b3072\b.*\brsa\b)",
        )
        .expect("regex")
    })
}

fn file_has_pq_hybrid(content: &str) -> bool {
    let c = content.to_uppercase();
    c.contains("X25519MLKEM768") || content.contains("pqc2.")
}

/// Applique les règles `KW-2027-*` (profils `nist-2027` et `cnsa2`).
pub fn scan_nist2027(rel: &Path, content: &str, findings: &mut Vec<Finding>) {
    let x25519_hybrid_ok = file_has_pq_hybrid(content);

    for (i, line) in content.lines().enumerate() {
        let line_no = (i + 1) as u32;
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }

        if re_kw001().is_match(line) {
            push(
                findings,
                "KW-2027-001",
                Severity::Critical,
                "DSA (signature) — dépréciation 2027",
                rel,
                line_no,
                "Algorithme DSA / ssh-dss détecté.".to_string(),
                "Migrer vers P-384 / ML-DSA ou signatures hybrides conformes aux jalons 2027."
                    .to_string(),
            );
        }

        if re_kw002().is_match(line) {
            push(
                findings,
                "KW-2027-002",
                Severity::Critical,
                "Groupes IKE faibles (22/23/24)",
                rel,
                line_no,
                "Groupe DH IKE 22/23/24 ou modp faible détecté.".to_string(),
                "Préférer ECP384 (groupe 20) ou politiques IKE conformes ANSSI/NIST.".to_string(),
            );
        }

        if re_kw003_pairing().is_match(line) && !line.contains("keywrapr:ignore") {
            push(
                findings,
                "KW-2027-003",
                Severity::Critical,
                "Crypto à couplages (pairing)",
                rel,
                line_no,
                "Courbe / mot-clé pairing-based détecté.".to_string(),
                "Planifier retrait ou isoler avec revue crypto ; réf. avis NSA/NIST déc. 2026."
                    .to_string(),
            );
        }

        if re_kw004_p256().is_match(line) {
            push(
                findings,
                "KW-2027-004",
                Severity::High,
                "P-256 / prime256v1",
                rel,
                line_no,
                "Courbe P-256 ou équivalent (ES256, secp256r1) détecté.".to_string(),
                "Migrer vers P-384 ou échange hybride PQ (ex. X25519MLKEM768) selon calendrier 2027."
                    .to_string(),
            );
        }

        if re_kw005_ed25519().is_match(line) {
            push(
                findings,
                "KW-2027-005",
                Severity::High,
                "Ed25519 (signature / SSH)",
                rel,
                line_no,
                "Ed25519 détecté (clé ou bibliothèque).".to_string(),
                "Prévoir migration vers P-384 / ML-DSA ou hybride PQ d’ici fin 2027 (NIST)."
                    .to_string(),
            );
        }

        if re_kw006_x25519_line().is_match(line)
            && !x25519_hybrid_ok
            && !line.to_uppercase().contains("X25519MLKEM768")
        {
            push(
                findings,
                "KW-2027-006",
                Severity::Medium,
                "X25519 seul (sans hybride PQ)",
                rel,
                line_no,
                "X25519 sans ML-KEM hybride dans ce fichier.".to_string(),
                "Configurer TLS/KEX hybride (ex. X25519MLKEM768) ou chiffrement applicatif pqc2."
                    .to_string(),
            );
        }

        if re_kw007_high().is_match(line) {
            push(
                findings,
                "KW-2027-007",
                Severity::High,
                "RSA < 3072 bits",
                rel,
                line_no,
                "RSA 2048 ou RS256 / taille insuffisante détectée.".to_string(),
                "Passer à RSA ≥ 3072 ou signatures post-quantiques ; horizon dépréciation fin 2028."
                    .to_string(),
            );
        } else if re_kw007_info().is_match(line) {
            push(
                findings,
                "KW-2027-007",
                Severity::Info,
                "RSA/P-384 — jalon transition 2028",
                rel,
                line_no,
                "Algorithme RSA-3072 ou P-384 — acceptable transitoirement.".to_string(),
                "Planifier migration vers hybride PQ / ML-DSA avant dépréciation fin 2028.".to_string(),
            );
        }
    }
}