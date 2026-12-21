//! Vecteur golden `pqc1.` — régression inter-versions (même master + AAD).

use keywrapr_core::{seal, unseal, MasterSecret, PREFIX};

const MASTER_HEX: &str = "4242424242424242424242424242424242424242424242424242424242424242";
// AAD et clair figés avec le ciphertext. Ils ne suivent pas le nom du produit.
const AAD: &str = "zynx|fixture|golden-v1";
const PLAINTEXT: &[u8] = b"Zynx golden vector v1";

fn master() -> MasterSecret {
    let bytes = hex::decode(MASTER_HEX).expect("hex master");
    MasterSecret::from_bytes(&bytes).expect("master")
}

#[test]
fn golden_vector_seal_unseal_roundtrip() {
    let m = master();
    let enc = seal(&m, PLAINTEXT, AAD).expect("seal");
    assert!(enc.starts_with(PREFIX));
    let out = unseal(&m, &enc, AAD).expect("unseal");
    assert_eq!(out, PLAINTEXT);
}

/// Enveloppe figée (générée une fois avec master/AAD ci-dessus) — ne pas modifier sans regénérer.
#[test]
fn golden_vector_fixed_envelope_decrypts() {
    const FIXED: &str = include_str!("../fixtures/pqc1_golden_v1.txt");
    let m = master();
    let out = unseal(&m, FIXED.trim(), AAD).expect("unseal fixed");
    assert_eq!(out, PLAINTEXT);
}
