//! Enveloppe hybride `pqc2.` — ML-KEM-768 (FIPS 203) + XChaCha20-Poly1305.

use crate::envelope::MasterSecret;
use crate::error::KeywraprError;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit as AeadKeyInit, Payload};
use chacha20poly1305::XChaCha20Poly1305;
use hkdf::Hkdf;
use ml_kem::kem::{Decapsulate, Encapsulate, FromSeed};
use ml_kem::ml_kem_768::{Ciphertext, MlKem768};
use ml_kem::Seed;
use sha2::Sha256;

pub const PREFIX: &str = "pqc2.";

const KEM_INFO: &[u8] = b"zynx-pqc2-kem-v1";
const AEAD_INFO: &[u8] = b"zynx-pqc2-aead-v1";
const NONCE_LEN: usize = 24;
const AEAD_KEY_LEN: usize = 32;
const FORMAT_VERSION: u8 = 1;
const KEM_SEED_LEN: usize = 64;
/// ML-KEM-768 ciphertext size (FIPS 203).
const KEM_CT_LEN: usize = 1088;

fn kem_seed(master: &MasterSecret) -> [u8; KEM_SEED_LEN] {
    let hk = Hkdf::<Sha256>::new(None, master.as_bytes());
    let mut seed = [0u8; KEM_SEED_LEN];
    hk.expand(KEM_INFO, &mut seed)
        .expect("hkdf kem seed length");
    seed
}

fn derive_keypair(
    master: &MasterSecret,
) -> (
    ml_kem::ml_kem_768::DecapsulationKey,
    ml_kem::ml_kem_768::EncapsulationKey,
) {
    let seed = Seed::from(kem_seed(master));
    MlKem768::from_seed(&seed)
}

fn aead_key(shared_secret: &[u8]) -> [u8; AEAD_KEY_LEN] {
    let hk = Hkdf::<Sha256>::new(None, shared_secret);
    let mut okm = [0u8; AEAD_KEY_LEN];
    hk.expand(AEAD_INFO, &mut okm)
        .expect("hkdf aead key length");
    okm
}

pub fn seal(master: &MasterSecret, plaintext: &[u8], aad: &str) -> Result<String, KeywraprError> {
    let (_dk, ek) = derive_keypair(master);
    let (kem_ct, shared) = ek.encapsulate();
    let kem_raw: &[u8] = kem_ct.as_ref();
    if kem_raw.len() != KEM_CT_LEN {
        return Err(KeywraprError::EnvelopeInvalid);
    }
    let key_bytes = aead_key(shared.as_ref());
    let cipher = XChaCha20Poly1305::new_from_slice(&key_bytes)
        .map_err(|_| KeywraprError::EnvelopeInvalid)?;
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|_| KeywraprError::EnvelopeInvalid)?;
    let payload = Payload {
        msg: plaintext,
        aad: aad.as_bytes(),
    };
    let ciphertext = cipher
        .encrypt(&nonce.into(), payload)
        .map_err(|_| KeywraprError::EnvelopeInvalid)?;
    let mut blob = Vec::with_capacity(1 + KEM_CT_LEN + NONCE_LEN + ciphertext.len());
    blob.push(FORMAT_VERSION);
    blob.extend_from_slice(kem_raw);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ciphertext);
    let encoded = URL_SAFE_NO_PAD.encode(blob);
    Ok(format!("{PREFIX}{encoded}"))
}

pub fn unseal(master: &MasterSecret, envelope: &str, aad: &str) -> Result<Vec<u8>, KeywraprError> {
    let rest = envelope
        .strip_prefix(PREFIX)
        .ok_or(KeywraprError::EnvelopeInvalid)?;
    let raw = URL_SAFE_NO_PAD
        .decode(rest)
        .map_err(|_| KeywraprError::EnvelopeInvalid)?;
    if raw.len() < 1 + KEM_CT_LEN + NONCE_LEN + 16 {
        return Err(KeywraprError::EnvelopeInvalid);
    }
    if raw[0] != FORMAT_VERSION {
        return Err(KeywraprError::EnvelopeInvalid);
    }
    let kem_start = 1;
    let kem_end = kem_start + KEM_CT_LEN;
    let nonce_end = kem_end + NONCE_LEN;
    let kem_bytes = &raw[kem_start..kem_end];
    let nonce_bytes = &raw[kem_end..nonce_end];
    let ct = &raw[nonce_end..];
    let kem_ct: Ciphertext = kem_bytes
        .try_into()
        .map_err(|_| KeywraprError::EnvelopeInvalid)?;
    let (dk, _ek) = derive_keypair(master);
    let shared = dk.decapsulate(&kem_ct);
    let key_bytes = aead_key(shared.as_ref());
    let cipher = XChaCha20Poly1305::new_from_slice(&key_bytes)
        .map_err(|_| KeywraprError::EnvelopeInvalid)?;
    let payload = Payload {
        msg: ct,
        aad: aad.as_bytes(),
    };
    cipher
        .decrypt(nonce_bytes.into(), payload)
        .map_err(|_| KeywraprError::UnsealFailed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::MasterSecret;

    fn master() -> MasterSecret {
        MasterSecret::from_bytes(&[0x42u8; 32]).expect("master")
    }

    #[test]
    fn round_trip() {
        let m = master();
        let aad = "keywrapr|pqc2|test";
        let enc = seal(&m, b"hybrid payload", aad).expect("seal");
        assert!(enc.starts_with(PREFIX));
        let out = unseal(&m, &enc, aad).expect("unseal");
        assert_eq!(out, b"hybrid payload");
    }

    #[test]
    fn wrong_aad_fails() {
        let m = master();
        let enc = seal(&m, b"x", "aad-a").expect("seal");
        assert!(matches!(
            unseal(&m, &enc, "aad-b"),
            Err(KeywraprError::UnsealFailed)
        ));
    }
}
