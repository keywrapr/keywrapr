# Format d'enveloppe `pqc1.`

Version **1** du blob stocké côté application (champ DB, fichier, etc.).

**Statut Zynx 1.0** : format **figé** — voir `API_STABILITY.md`. Évolution PQC = préfixe `pqc2.` séparé.

## Préfixe

Toute valeur chiffrée commence par la chaîne ASCII `pqc1.` (5 caractères).

## Corps (v0.4, AEAD classique)

Après le préfixe : **Base64 URL-safe sans padding** (`base64::engine::general_purpose::URL_SAFE_NO_PAD`).

Décodé, le payload binaire est :

| Offset | Taille | Contenu |
|--------|--------|---------|
| 0 | 24 | Nonce XChaCha20-Poly1305 |
| 24 | n | Ciphertext + tag AEAD |

## Clé

- Entrée : `ZYNX_MASTER_SECRET` (≥ 32 octets recommandés).
- Dérivation : HKDF-SHA256 avec info `zynx-pqc1-v1` + sel optionnel par déploiement (constant SDK).

## AAD (obligatoire)

Chaîne UTF-8 fournie à `seal` / `unseal` (ex. `tenant:abc|field:social_token`).  
Même AAD requis au déchiffrement ; empêche le déplacement de blobs entre contextes.

## Évolution

- `pqc2.` : hybride PQC (future) sans casser les lecteurs `pqc1.`.