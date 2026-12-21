# Format d'enveloppe `pqc2.` (ML-KEM-768 + AEAD)

Hybride **post-quantique** (NIST FIPS 203 ML-KEM-768) pour dériver la clé AEAD par encapsulation, puis **XChaCha20-Poly1305** sur le payload.

**Préfixe** : `pqc2.`

## Corps binaire (version 1)

Base64 URL-safe sans padding, comme `pqc1.`.

| Offset | Taille | Contenu |
|--------|--------|---------|
| 0 | 1 | `0x01` (version format) |
| 1 | 1088 | Ciphertext ML-KEM-768 |
| 1089 | 24 | Nonce XChaCha20-Poly1305 |
| 1113 | n | Ciphertext + tag AEAD |

## Clés

- **Paire ML-KEM** : seed 64 octets via HKDF-SHA256 sur `KEYWRAPR_MASTER_SECRET`, info `zynx-pqc2-kem-v1` → `MlKem768::from_seed`.
- **Clé AEAD** : HKDF sur le secret partagé ML-KEM, info `zynx-pqc2-aead-v1`.
- Les labels `zynx-pqc2-kem-v1` et `zynx-pqc2-aead-v1` sont figés dans le format. Ils ne suivent pas le nom du produit.

## AAD

Identique à `pqc1.` : chaîne UTF-8 obligatoire, identique au déchiffrement.

## API

- Rust : `keywrapr_core::seal_pqc2` / `unseal_pqc2` ; `unseal_auto` pour les deux préfixes.
- Node : `sealPqc2`, `unsealPqc2`, `unsealAuto` dans `@keywrapr/shield`.

## Choix produit

| Besoin | Format |
|--------|--------|
| Perf / compat maximale | `pqc1.` |
| Résistance quantique sur l’encapsulation de clé | `pqc2.` |

`pqc1.` reste figé en 1.0.x ; `pqc2.` est introduit en **1.1.0**.