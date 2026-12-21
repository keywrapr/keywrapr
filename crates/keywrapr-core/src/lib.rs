//! Keywrapr core — enveloppes `pqc1.` et hybride `pqc2.` (ML-KEM-768 + AEAD).

pub mod envelope;
pub mod envelope_pqc2;
pub mod error;
pub mod sign;
pub mod suite;

pub use envelope::{seal, unseal, MasterSecret, PREFIX};
pub use envelope_pqc2::{seal as seal_pqc2, unseal as unseal_pqc2, PREFIX as PREFIX_PQC2};
pub use error::KeywraprError;

/// Déchiffre selon le préfixe `pqc1.` ou `pqc2.`.
pub fn unseal_auto(
    master: &MasterSecret,
    envelope: &str,
    aad: &str,
) -> Result<Vec<u8>, KeywraprError> {
    if envelope.starts_with(PREFIX_PQC2) {
        unseal_pqc2(master, envelope, aad)
    } else if envelope.starts_with(PREFIX) {
        envelope::unseal(master, envelope, aad)
    } else {
        Err(KeywraprError::EnvelopeInvalid)
    }
}
