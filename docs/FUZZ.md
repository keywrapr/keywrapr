# Fuzzing (`pqc1.` et `pqc2.`)

Cibles : **`unseal`** et **`unseal_pqc2`** sur chaînes UTF-8 arbitraires (parse Base64 + AEAD, et pour `pqc2.` le ciphertext ML-KEM) — pas de panic, pas de UB.

## Prérequis

- Toolchain **nightly** Rust
- `cargo install cargo-fuzz`

## Lancer

```bash
cd crates/keywrapr-core/fuzz
cargo fuzz run unseal_envelope -- -max_total_time=60
cargo fuzz run unseal_pqc2 -- -max_total_time=60
```

Sortie attendue : exécution sans crash. Les échecs métier (`EnvelopeInvalid`, `UnsealFailed`) sont normaux.

Pas de CI cloud fuzz sans accord mainteneur — exécution **locale** avant release noyau.