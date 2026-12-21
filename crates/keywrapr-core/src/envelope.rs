use crate::error::KeywraprError;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::XChaCha20Poly1305;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, ZeroizeOnDrop};

pub const PREFIX: &str = "pqc1.";

const INFO: &[u8] = b"zynx-pqc1-v1";
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct MasterSecret(Vec<u8>);

impl MasterSecret {
    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, KeywraprError> {
        if bytes.is_empty() {
            return Err(KeywraprError::MasterSecretMissing);
        }
        if bytes.len() < 32 {
            return Err(KeywraprError::MasterSecretShort);
        }
        Ok(Self(bytes.to_vec()))
    }

    fn derive_key(&self) -> [u8; KEY_LEN] {
        let hk = Hkdf::<Sha256>::new(None, &self.0);
        let mut okm = [0u8; KEY_LEN];
        hk.expand(INFO, &mut okm)
            .expect("hkdf expand length");
        okm
    }
}

pub fn seal(master: &MasterSecret, plaintext: &[u8], aad: &str) -> Result<String, KeywraprError> {
    let key_bytes = master.derive_key();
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
    let mut blob = Vec::with_capacity(NONCE_LEN + ciphertext.len());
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
    if raw.len() <= NONCE_LEN {
        return Err(KeywraprError::EnvelopeInvalid);
    }
    let (nonce_bytes, ct) = raw.split_at(NONCE_LEN);
    let key_bytes = master.derive_key();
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

    fn test_master() -> MasterSecret {
        MasterSecret::from_bytes(&[0x42u8; 32]).expect("master")
    }

    #[test]
    fn round_trip() {
        let m = test_master();
        let aad = "app:demo|field:token";
        let enc = seal(&m, b"hello world", aad).expect("seal");
        assert!(enc.starts_with(PREFIX));
        let plain = unseal(&m, &enc, aad).expect("unseal");
        assert_eq!(plain, b"hello world");
    }

    #[test]
    fn wrong_aad_fails() {
        let m = test_master();
        let enc = seal(&m, b"x", "aad-a").expect("seal");
        assert!(matches!(
            unseal(&m, &enc, "aad-b"),
            Err(KeywraprError::UnsealFailed)
        ));
    }

    #[test]
    fn short_master_rejected() {
        assert!(matches!(
            MasterSecret::from_bytes(&[1u8; 8]),
            Err(KeywraprError::MasterSecretShort)
        ));
    }
}