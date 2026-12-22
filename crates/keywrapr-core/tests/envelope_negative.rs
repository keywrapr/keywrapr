use keywrapr_core::{
    seal, seal_pqc2, unseal, unseal_auto, unseal_pqc2, KeywraprError, MasterSecret, PREFIX,
    PREFIX_PQC2,
};

fn master() -> MasterSecret {
    MasterSecret::from_bytes(&[0x42u8; 32]).expect("master")
}

#[test]
fn pqc2_golden_decrypts() {
    const FIXED: &str = include_str!("../fixtures/pqc2_golden_v1.txt");
    let out = unseal_pqc2(&master(), FIXED.trim(), "keywrapr|pqc2|golden-v1").expect("unseal");
    assert_eq!(out, b"pqc2 golden v1");
}

#[test]
fn prefixes_do_not_cross() {
    let m = master();
    let aad = "cross|aad";
    let classic = seal(&m, b"classic", aad).unwrap();
    let hybrid = seal_pqc2(&m, b"hybrid", aad).unwrap();
    assert!(classic.starts_with(PREFIX));
    assert!(hybrid.starts_with(PREFIX_PQC2));
    assert!(matches!(
        unseal_pqc2(&m, &classic, aad),
        Err(KeywraprError::EnvelopeInvalid)
    ));
    assert!(matches!(
        unseal(&m, &hybrid, aad),
        Err(KeywraprError::EnvelopeInvalid)
    ));
    assert_eq!(unseal_auto(&m, &classic, aad).unwrap(), b"classic");
    assert_eq!(unseal_auto(&m, &hybrid, aad).unwrap(), b"hybrid");
}

#[test]
fn truncated_pqc2_is_invalid() {
    assert!(matches!(
        unseal_pqc2(&master(), "pqc2.abc", "aad"),
        Err(KeywraprError::EnvelopeInvalid)
    ));
}
