//! Plans guidés (Niveau B) — jamais appliqués avec `--apply`.

use crate::report::Finding;
use std::path::Path;

const SHIELD_SNIPPET: &str = r#"// Migration guidée Keywrapr (Niveau B) — double lecture legacy + pqc2.
import { initFromEnv, sealPqc2, unsealAuto } from '@keywrapr/shield';

const ctx = await initFromEnv();
const aad = 'votre:contexte:applicatif';

export async function protect(plaintext: Uint8Array): Promise<string> {
  return sealPqc2(ctx, plaintext, aad);
}

export async function read(ciphertext: string): Promise<Uint8Array> {
  return unsealAuto(ctx, ciphertext, aad); // dispatch pqc1. / pqc2.
}
"#;

const CORE_SNIPPET: &str = r#"// Migration guidée Keywrapr (Niveau B) — double lecture legacy + pqc2.
use keywrapr_core::{unseal_auto, MasterSecret, seal_pqc2};

fn protect(secret: &MasterSecret, plaintext: &[u8], aad: &str) -> Result<String, keywrapr_core::KeywraprError> {
    seal_pqc2(secret, plaintext, aad)
}

fn read(secret: &MasterSecret, blob: &str, aad: &str) -> Result<Vec<u8>, keywrapr_core::KeywraprError> {
    unseal_auto(secret, blob, aad)
}
"#;

pub fn guided_for_finding(finding: &Finding, rel: &Path) -> Option<(String, String)> {
    let ext = rel.extension().and_then(|e| e.to_str()).unwrap_or("");
    let is_rust = ext == "rs";
    let is_js = matches!(ext, "js" | "ts" | "mjs" | "cjs" | "jsx" | "tsx");

    let (desc, need_snippet) = match finding.id.as_str() {
        "CRYPTO-002" => (
            "Chiffrement applicatif faible — migrer vers AEAD / enveloppe pqc2.",
            true,
        ),
        "CRYPTO-003" | "KW-2027-004" | "KW-2027-005" => (
            "Primitive applicative / courbe 2027 — planifier pqc2. et hybride PQ.",
            true,
        ),
        "KW-2027-006" => (
            "X25519 seul en code/config applicatif — hybride ou pqc2. pour données au repos.",
            true,
        ),
        "KW-2027-007" if finding.severity == crate::report::Severity::High => (
            "RSA < 3072 ou usage legacy — migrer vers pqc2. pour secrets applicatifs.",
            true,
        ),
        "SECRET-001" => ("Secret versionné — retirer du dépôt avant migration crypto.", false),
        _ => return None,
    };

    if !need_snippet {
        return Some((desc.to_string(), String::new()));
    }

    if is_js {
        return Some((desc.to_string(), SHIELD_SNIPPET.to_string()));
    }
    if is_rust {
        return Some((desc.to_string(), CORE_SNIPPET.to_string()));
    }

    Some((
        format!("{desc} (extension {ext} : adapter snippet @keywrapr/shield ou keywrapr-core)"),
        SHIELD_SNIPPET.to_string(),
    ))
}