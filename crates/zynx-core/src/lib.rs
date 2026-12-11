//! Zynx core — envelope `pqc1.` (XChaCha20-Poly1305 + HKDF).

pub mod envelope;
pub mod error;

pub use envelope::{seal, unseal, MasterSecret, PREFIX};
pub use error::ZynxError;