//! Écrit les vecteurs figés `pqc2.` et ML-DSA-65. À relancer seulement pour les régénérer.
//! `cargo run -p keywrapr-core --example gen_frozen`

use keywrapr_core::sign::{sign_audit_report, verifying_key_bytes};
use keywrapr_core::{seal_pqc2, MasterSecret};
use std::fs;
use std::path::PathBuf;

fn main() {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    dir.push("fixtures");
    fs::create_dir_all(&dir).ok();

    let master = MasterSecret::from_bytes(&[0x42u8; 32]).expect("master");
    let enc = seal_pqc2(&master, b"pqc2 golden v1", "keywrapr|pqc2|golden-v1").expect("seal");
    let mut pqc2 = dir.clone();
    pqc2.push("pqc2_golden_v1.txt");
    fs::write(&pqc2, format!("{enc}\n")).expect("pqc2");

    let seed = [0x11u8; 32];
    let report = b"{\"tool\":\"keywrapr-audit\",\"report_version\":\"1.0\"}\n";
    let signature = sign_audit_report(&seed, report).expect("sign");
    let public_key = verifying_key_bytes(&seed).expect("pk");
    let mut sig = dir.clone();
    sig.push("mldsa65_audit_v1.txt");
    fs::write(&sig, signature).expect("sig");
    let mut pk = dir.clone();
    pk.push("mldsa65_audit_v1.pub");
    fs::write(&pk, public_key).expect("pk");
    println!("wrote {}", dir.display());
}
