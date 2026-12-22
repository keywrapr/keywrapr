//! Signature ML-DSA-65 des rapports d'audit JSON.
//!
//! Le message signé est `keywrapr-audit-report-v1\n` suivi des octets exacts du fichier.

use crate::error::KeywraprError;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ml_dsa::{
    KeyExport, KeyInit, Keypair, MlDsa65, Signature, SignatureEncoding, Signer, SigningKey,
    Verifier, VerifyingKey,
};
use zeroize::Zeroize;

pub const SIGNATURE_PREFIX: &str = "mldsa65.";
const DOMAIN: &[u8] = b"keywrapr-audit-report-v1\n";
const SEED_LEN: usize = 32;

pub fn generate_signing_seed() -> Result<[u8; SEED_LEN], KeywraprError> {
    let mut seed = [0u8; SEED_LEN];
    getrandom::fill(&mut seed).map_err(|_| KeywraprError::SigningKeyInvalid)?;
    Ok(seed)
}

pub fn verifying_key_bytes(seed: &[u8]) -> Result<Vec<u8>, KeywraprError> {
    let signing = signing_key(seed)?;
    Ok(signing.verifying_key().to_bytes().to_vec())
}

pub fn sign_audit_report(seed: &[u8], report: &[u8]) -> Result<String, KeywraprError> {
    let signing = signing_key(seed)?;
    let signature: Signature<MlDsa65> = signing.sign(&signed_message(report));
    let encoded = URL_SAFE_NO_PAD.encode(signature.to_bytes());
    Ok(format!("{SIGNATURE_PREFIX}{encoded}"))
}

pub fn verify_audit_report(
    public_key: &[u8],
    report: &[u8],
    signature: &str,
) -> Result<(), KeywraprError> {
    let verifying = VerifyingKey::<MlDsa65>::new_from_slice(public_key)
        .map_err(|_| KeywraprError::PublicKeyInvalid)?;
    let raw = decode_signature(signature)?;
    let signature = Signature::<MlDsa65>::try_from(raw.as_slice())
        .map_err(|_| KeywraprError::SignatureInvalid)?;
    verifying
        .verify(&signed_message(report), &signature)
        .map_err(|_| KeywraprError::SignatureInvalid)
}

fn signing_key(seed: &[u8]) -> Result<SigningKey<MlDsa65>, KeywraprError> {
    let mut owned = seed.to_vec();
    let key = SigningKey::<MlDsa65>::new_from_slice(owned.as_slice())
        .map_err(|_| KeywraprError::SigningKeyInvalid);
    owned.zeroize();
    key
}

fn signed_message(report: &[u8]) -> Vec<u8> {
    let mut message = Vec::with_capacity(DOMAIN.len() + report.len());
    message.extend_from_slice(DOMAIN);
    message.extend_from_slice(report);
    message
}

fn decode_signature(signature: &str) -> Result<Vec<u8>, KeywraprError> {
    let rest = signature
        .trim()
        .strip_prefix(SIGNATURE_PREFIX)
        .ok_or(KeywraprError::SignatureInvalid)?;
    URL_SAFE_NO_PAD
        .decode(rest)
        .map_err(|_| KeywraprError::SignatureInvalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_tamper() {
        let seed = [0x11u8; SEED_LEN];
        let public_key = verifying_key_bytes(&seed).unwrap();
        let report = b"{\"tool\":\"keywrapr-audit\"}\n";
        let signature = sign_audit_report(&seed, report).unwrap();
        assert!(signature.starts_with(SIGNATURE_PREFIX));
        verify_audit_report(&public_key, report, &signature).unwrap();
        let tampered = b"{\"tool\":\"other\"}\n";
        assert!(matches!(
            verify_audit_report(&public_key, tampered, &signature),
            Err(KeywraprError::SignatureInvalid)
        ));
    }

    #[test]
    fn rejects_bad_key_and_signature() {
        let seed = [0x11u8; SEED_LEN];
        let report = b"{\"tool\":\"keywrapr-audit\"}\n";
        let signature = sign_audit_report(&seed, report).unwrap();
        assert!(matches!(
            verify_audit_report(&[0u8; 8], report, &signature),
            Err(KeywraprError::PublicKeyInvalid)
        ));
        assert!(matches!(
            verify_audit_report(&verifying_key_bytes(&seed).unwrap(), report, "not-a-sig"),
            Err(KeywraprError::SignatureInvalid)
        ));
        assert!(matches!(
            verify_audit_report(&verifying_key_bytes(&seed).unwrap(), report, "mldsa65.aaaa"),
            Err(KeywraprError::SignatureInvalid)
        ));
        let other = verifying_key_bytes(&[0x22u8; SEED_LEN]).unwrap();
        assert!(matches!(
            verify_audit_report(&other, report, &signature),
            Err(KeywraprError::SignatureInvalid)
        ));
    }

    #[test]
    fn frozen_signature_matches_seed() {
        const REPORT: &[u8] = b"{\"tool\":\"keywrapr-audit\",\"report_version\":\"1.0\"}\n";
        const SIGNATURE: &str = include_str!("../fixtures/mldsa65_audit_v1.txt");
        const PUBLIC_KEY: &[u8] = include_bytes!("../fixtures/mldsa65_audit_v1.pub");
        let seed = [0x11u8; SEED_LEN];
        let again = sign_audit_report(&seed, REPORT).unwrap();
        assert_eq!(again, SIGNATURE.trim());
        verify_audit_report(PUBLIC_KEY, REPORT, SIGNATURE).unwrap();
    }
}
