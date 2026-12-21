#![deny(clippy::all)]

use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::sync::OnceLock;
use keywrapr_core::{
    seal, seal_pqc2, unseal, unseal_auto, unseal_pqc2, MasterSecret, KeywraprError,
};

static MASTER: OnceLock<MasterSecret> = OnceLock::new();

fn map_err(e: KeywraprError) -> Error {
    Error::new(Status::GenericFailure, e.to_string())
}

fn master() -> Result<&'static MasterSecret> {
    MASTER
        .get()
        .ok_or_else(|| Error::from_reason("errors:keywrapr_not_initialized"))
}

#[napi]
pub fn keywrapr_init(master_secret: Buffer) -> Result<()> {
    let m = MasterSecret::from_bytes(master_secret.as_ref()).map_err(map_err)?;
    MASTER
        .set(m)
        .map_err(|_| Error::from_reason("errors:keywrapr_already_initialized"))
}

#[napi]
pub fn keywrapr_init_from_env() -> Result<()> {
    let secret = std::env::var("KEYWRAPR_MASTER_SECRET")
        .map_err(|_| Error::from_reason("errors:keywrapr_master_secret_missing"))?;
    keywrapr_init(Buffer::from(secret.into_bytes()))
}

#[napi]
pub fn keywrapr_seal(plaintext: Buffer, aad: String) -> Result<String> {
    seal(master()?, plaintext.as_ref(), &aad).map_err(map_err)
}

#[napi]
pub fn keywrapr_unseal(envelope: String, aad: String) -> Result<Buffer> {
    let bytes = unseal(master()?, &envelope, &aad).map_err(map_err)?;
    Ok(Buffer::from(bytes))
}

#[napi]
pub fn keywrapr_is_initialized() -> bool {
    MASTER.get().is_some()
}

#[napi]
pub fn keywrapr_seal_pqc2(plaintext: Buffer, aad: String) -> Result<String> {
    seal_pqc2(master()?, plaintext.as_ref(), &aad).map_err(map_err)
}

#[napi]
pub fn keywrapr_unseal_pqc2(envelope: String, aad: String) -> Result<Buffer> {
    let bytes = unseal_pqc2(master()?, &envelope, &aad).map_err(map_err)?;
    Ok(Buffer::from(bytes))
}

#[napi]
pub fn keywrapr_unseal_auto(envelope: String, aad: String) -> Result<Buffer> {
    let bytes = unseal_auto(master()?, &envelope, &aad).map_err(map_err)?;
    Ok(Buffer::from(bytes))
}