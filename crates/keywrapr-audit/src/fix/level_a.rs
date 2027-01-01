//! Patchs déterministes (Niveau A) — motifs stricts uniquement.

use super::patch::LineReplace;
use regex::Regex;
use std::path::Path;
use std::sync::OnceLock;

pub struct LevelAPatch {
    pub rule_id: &'static str,
    pub line: u32,
    pub before: String,
    pub after: String,
    pub description: String,
}

fn re_cert_curve() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(openssl|ecparam|cert|genkey|keygen|-name)").expect("regex")
    })
}

fn re_tls_ecdh() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)(ssl_ecdh_curve|curves)\s").expect("regex"))
}

fn re_ssh_keygen_ed25519() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)ssh-keygen\s+-t\s+ed25519\b").expect("regex")
    })
}

fn re_modp_ike() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)modp1024s160|modp2048s22[46]|modp2048s256").expect("regex")
    })
}

fn file_has_pq_hybrid(content: &str) -> bool {
    let upper = content.to_uppercase();
    upper.contains("X25519MLKEM768") || content.contains("pqc2.")
}

/// Détecte les remplacements Niveau A dans un fichier source.
pub fn scan_level_a(
    rel: &Path,
    content: &str,
    out: &mut Vec<LevelAPatch>,
) {
    let hybrid_ok = file_has_pq_hybrid(content);
    let _ = rel;

    for (i, line) in content.lines().enumerate() {
        let line_no = (i + 1) as u32;
        if let Some(p) = try_line(line, line_no, hybrid_ok) {
            out.push(LevelAPatch {
                rule_id: p.0,
                line: line_no,
                before: line.to_string(),
                after: p.1,
                description: p.2,
            });
        }
    }
}

type PatchTriple = (&'static str, String, String);

fn try_line(line: &str, _line_no: u32, hybrid_ok: bool) -> Option<PatchTriple> {
    if re_ssh_keygen_ed25519().is_match(line) {
        let after = re_ssh_keygen_ed25519()
            .replace(line, "ssh-keygen -t ecdsa -b 384")
            .to_string();
        if after != line {
            return Some((
                "KW-2027-005",
                after,
                "Remplacer clé SSH Ed25519 par ECDSA P-384 (Niveau A)".to_string(),
            ));
        }
    }

    if re_modp_ike().is_match(line) {
        let after = re_modp_ike()
            .replace(line, "ecp384")
            .to_string();
        if after != line {
            return Some((
                "KW-2027-002",
                after,
                "Remplacer groupe IKE modp faible par ecp384".to_string(),
            ));
        }
    }

    if re_cert_curve().is_match(line) && (line.contains("prime256v1") || line.contains("secp256r1"))
    {
        let mut after = line.to_string();
        after = after.replace("prime256v1", "secp384r1");
        after = after.replace("secp256r1", "secp384r1");
        if after != line {
            return Some((
                "KW-2027-004",
                after,
                "Courbe certificat P-256 → P-384 (secp384r1)".to_string(),
            ));
        }
    }

    if !hybrid_ok && re_tls_ecdh().is_match(line) && line.contains("X25519") {
        if line.contains("X25519MLKEM768") {
            return None;
        }
        let after = line.replace("X25519", "X25519MLKEM768:X25519");
        if after != line {
            return Some((
                "KW-2027-006",
                after,
                "TLS ECDH : X25519 seul → hybride X25519MLKEM768:X25519".to_string(),
            ));
        }
    }

    None
}

pub fn line_replace_from(patch: &LevelAPatch) -> LineReplace {
    LineReplace {
        line: patch.line,
        before: patch.before.clone(),
        after: patch.after.clone(),
    }
}