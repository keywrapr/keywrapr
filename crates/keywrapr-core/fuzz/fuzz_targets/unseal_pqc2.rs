#![no_main]

use keywrapr_core::{unseal_pqc2, MasterSecret};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(envelope) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(master) = MasterSecret::from_bytes(&[0x42u8; 32]) else {
        return;
    };
    let _ = unseal_pqc2(&master, envelope, "fuzz|aad");
});
