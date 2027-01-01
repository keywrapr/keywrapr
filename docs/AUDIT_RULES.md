# Catalogue des règles d'audit

Les `id` ne sont **pas renommés** ; une règle obsolète reçoit un alias documenté.

## Profils (`keywrapr audit --profile`)

| Profil | Règles évaluées |
|--------|-----------------|
| **`default`** | Hygiène crypto uniquement (`CRYPTO-*`, `RAND-*`, …) — comportement CI historique |
| **`nist-2027`** | Hygiène + `KW-2027-001` … `KW-2027-007` (jalons NSA/NIST/CISA déc. 2026 / ANSSI) |
| **`cnsa2`** | Identique à `nist-2027` pour la détection ; libellés `explain` orientés **audit CNSA 2.0** (≠ suite d'enveloppe Enterprise `cnsa2`, non OSS) |

`High` / `Critical` → code de sortie **1** (inchangé).

## Hygiène (tous profils)

| ID | Sévérité | Titre | Remédiation (résumé) |
|----|----------|-------|----------------------|
| CRYPTO-001 | medium / high | Hash faible (MD5/SHA-1) | Éviter pour secrets ; préférer SHA-256+ ou AEAD |
| CRYPTO-002 | high | Mode chiffrement faible | AES-GCM, ChaCha20-Poly1305, pas ECB/CBC seul |
| CRYPTO-003 | high | RSA dans code applicatif | ECDH P-384 / hybride ML-KEM ; pas Ed25519/X25519 seuls comme cible post-2027 |
| CRYPTO-010 | medium | Sel statique en KDF | Sel aléatoire par enregistrement + HKDF |
| RAND-001 | high | Math.random pour secrets | `crypto.randomBytes` / `OsRng` |
| TIMING-001 | medium | Comparaison `==` sur jetons/MAC | `timingSafeEqual` / `ct_eq` |
| SECRET-001 | critical | Fichier `.env` versionné | Retirer du dépôt, utiliser `.env.example` |
| ENV-001 | low | Secret dev faible en prod | Gardes `NODE_ENV`, secret ≥ 32 octets |
| SCAN-001 | info | Fichier source > 1 Mo ignoré | Découper ou exclure le fichier |

## Règles migration 2027 (`nist-2027` / `cnsa2`)

| ID | Sévérité | Cible | Échéance |
|----|----------|-------|----------|
| KW-2027-001 | critical | DSA / ssh-dss | Immédiat |
| KW-2027-002 | critical | IKE DH 22/23/24, modp faibles | Immédiat |
| KW-2027-003 | critical | Pairing (bn254, BLS12-381, …) | Immédiat ; `keywrapr:ignore` sur la ligne |
| KW-2027-004 | high | P-256, ES256, prime256v1 | Mars 2027 (CA) / fin 2027 (NIST) |
| KW-2027-005 | high | Ed25519 (SSH, libs) | Fin 2027 (NIST) |
| KW-2027-006 | medium | X25519 seul (sans hybride PQ dans le fichier) | Fin 2027 ; pas d'alerte si `X25519MLKEM768` ou `pqc2.` |
| KW-2027-007 | high / info | RSA &lt; 3072 vs P-384 / RSA-3072 | Dépréciation fin 2028 (info) |

## Contexte

- **CRYPTO-001** : sévérité **high** si mots-clés `password`, `token`, `secret`, `key` à proximité ; sinon **medium**.
- **SECRET-001** : signale le chemin uniquement, jamais le contenu.

## Docs

`keywrapr explain <RULE_ID>` — champs structurés : deadline, references, migration (règles `KW-2027-*`).