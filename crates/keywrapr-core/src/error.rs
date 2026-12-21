use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeywraprError {
    #[error("errors:keywrapr_master_secret_missing")]
    MasterSecretMissing,
    #[error("errors:keywrapr_master_secret_short")]
    MasterSecretShort,
    #[error("errors:keywrapr_envelope_invalid")]
    EnvelopeInvalid,
    #[error("errors:keywrapr_unseal_failed")]
    UnsealFailed,
}