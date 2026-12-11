use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZynxError {
    #[error("errors:zynx_master_secret_missing")]
    MasterSecretMissing,
    #[error("errors:zynx_master_secret_short")]
    MasterSecretShort,
    #[error("errors:zynx_envelope_invalid")]
    EnvelopeInvalid,
    #[error("errors:zynx_unseal_failed")]
    UnsealFailed,
}