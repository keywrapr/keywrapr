# Catalogue des règles d'audit (v0.1)

Les `id` ne sont **pas renommés** ; une règle obsolète reçoit un alias documenté.

| ID | Sévérité | Titre | Remédiation (résumé) |
|----|----------|-------|----------------------|
| CRYPTO-001 | medium / high | Hash faible (MD5/SHA-1) | Éviter pour secrets ; préférer SHA-256+ ou AEAD |
| CRYPTO-002 | high | Mode chiffrement faible | AES-GCM, ChaCha20-Poly1305, pas ECB/CBC seul |
| CRYPTO-003 | high | RSA dans code applicatif | Migrer vers ECDH/Ed25519 + trajectoire PQC hybride |
| CRYPTO-010 | medium | Sel statique en KDF | Sel aléatoire par enregistrement + HKDF |
| RAND-001 | high | Math.random pour secrets | `crypto.randomBytes` / `OsRng` |
| TIMING-001 | medium | Comparaison `==` sur jetons/MAC | `timingSafeEqual` / `ct_eq` |
| SECRET-001 | critical | Fichier `.env` versionné | Retirer du dépôt, utiliser `.env.example` |
| ENV-001 | low | Secret dev faible en prod | Gardes `NODE_ENV`, secret ≥ 32 octets |
| SCAN-001 | info | Fichier source > 1 Mo ignoré | Découper ou exclure le fichier |

## Contexte

- **CRYPTO-001** : sévérité **high** si mots-clés `password`, `token`, `secret`, `key` à proximité ; sinon **medium** (ex. hash de fichier).
- **SECRET-001** : signale le chemin uniquement, jamais le contenu.

## Docs

`keywrapr explain CRYPTO-001` — prévu v0.2.