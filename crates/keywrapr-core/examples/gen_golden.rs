//! Génère `fixtures/pqc1_golden_v1.txt` (usage dev ponctuel).
//! `cargo run -p keywrapr-core --example gen_golden`

use keywrapr_core::{seal, MasterSecret};
use std::fs;
use std::path::PathBuf;

fn main() {
    let bytes = [0x42u8; 32];
    let m = MasterSecret::from_bytes(&bytes).expect("master");
    // AAD et clair figés avec le fichier golden. Ne pas les aligner sur le nom du produit.
    let aad = "zynx|fixture|golden-v1";
    let enc = seal(&m, b"Zynx golden vector v1", aad).expect("seal");
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("fixtures");
    fs::create_dir_all(&path).ok();
    path.push("pqc1_golden_v1.txt");
    fs::write(&path, format!("{enc}\n")).expect("write");
    println!("wrote {}", path.display());
}
