use keywrapr_audit::scan::scan_tree;
use std::fs::File;
use std::io::Write;
use tempfile::TempDir;

#[test]
fn oversized_source_is_skipped() {
    let dir = TempDir::new().expect("tmp");
    let path = dir.path().join("big.js");
    let mut file = File::create(&path).expect("create");
    file.write_all(&[b'x'; 64]).expect("head");
    file.set_len(1_048_577).expect("len");
    let mut findings = Vec::new();
    scan_tree(dir.path(), &mut findings).expect("scan");
    assert!(findings.iter().any(|finding| finding.id == "SCAN-001"));
}
