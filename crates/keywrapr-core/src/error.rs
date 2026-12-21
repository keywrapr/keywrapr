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
    #[error("errors:keywrapr_suite_unavailable")]
    SuiteUnavailable,
    #[error("errors:keywrapr_suite_unknown")]
    SuiteUnknown,
    #[error("errors:keywrapr_signing_key_invalid")]
    SigningKeyInvalid,
    #[error("errors:keywrapr_public_key_invalid")]
    PublicKeyInvalid,
    #[error("errors:keywrapr_signature_invalid")]
    SignatureInvalid,
}
