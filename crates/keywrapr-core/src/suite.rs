//! Suites crypto. Seule `standard` est livrée dans ce dépôt.

use crate::error::KeywraprError;

/// Identifiant stable, indépendant du préfixe d'enveloppe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suite {
    /// ML-KEM-768 + XChaCha20-Poly1305. Préfixes `pqc1.` / `pqc2.`.
    Standard,
    /// ML-KEM-768 + AES-256-GCM. Réservé à l'édition entreprise.
    Aes256Gcm,
    /// ML-KEM-1024 + ML-DSA-87 + AES-256-GCM. Réservé à l'édition entreprise.
    Cnsa2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuiteAvailability {
    Open,
    Enterprise,
}

impl Suite {
    pub fn parse(name: &str) -> Result<Self, KeywraprError> {
        match name.trim().to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            "aes256gcm" => Ok(Self::Aes256Gcm),
            "cnsa2" => Ok(Self::Cnsa2),
            _ => Err(KeywraprError::SuiteUnknown),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Aes256Gcm => "aes256gcm",
            Self::Cnsa2 => "cnsa2",
        }
    }

    pub fn availability(self) -> SuiteAvailability {
        match self {
            Self::Standard => SuiteAvailability::Open,
            Self::Aes256Gcm | Self::Cnsa2 => SuiteAvailability::Enterprise,
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            Self::Standard => "ML-KEM-768 + XChaCha20-Poly1305 (pqc2.) ; pqc1. = XChaCha20 seul",
            Self::Aes256Gcm => "ML-KEM-768 + AES-256-GCM (non livré dans ce dépôt)",
            Self::Cnsa2 => "ML-KEM-1024 + ML-DSA-87 + AES-256-GCM (non livré dans ce dépôt)",
        }
    }

    /// Refuse une suite qui n'est pas dans le cœur ouvert.
    pub fn require_open(self) -> Result<(), KeywraprError> {
        match self.availability() {
            SuiteAvailability::Open => Ok(()),
            SuiteAvailability::Enterprise => Err(KeywraprError::SuiteUnavailable),
        }
    }
}

pub fn all() -> &'static [Suite] {
    &[Suite::Standard, Suite::Aes256Gcm, Suite::Cnsa2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_is_open() {
        let suite = Suite::parse("standard").unwrap();
        assert!(suite.require_open().is_ok());
    }

    #[test]
    fn aes_and_cnsa_are_named_but_unavailable() {
        for name in ["aes256gcm", "cnsa2"] {
            let suite = Suite::parse(name).unwrap();
            assert!(matches!(
                suite.require_open(),
                Err(KeywraprError::SuiteUnavailable)
            ));
        }
    }

    #[test]
    fn unknown_suite_rejected() {
        assert!(matches!(
            Suite::parse("aes"),
            Err(KeywraprError::SuiteUnknown)
        ));
    }
}
