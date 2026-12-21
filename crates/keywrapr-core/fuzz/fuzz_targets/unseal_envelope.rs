#![no_main]

use libfuzzer_sys::fuzz_target;
use keywrapr_core::{unseal, MasterSecret};

fuzz_target!(|data: &[u8]| {
    let Ok(envelope) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(master) = MasterSecret::from_bytes(&[0x42u8; 32]) else {
        return;
    };
    let _ = unseal(&master, envelope, "fuzz|aad");
});