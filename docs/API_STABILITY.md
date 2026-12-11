# Stabilité API — v1.0.0

Contrat pour intégrateurs et agents IA. En **1.0.x**, les éléments ci-dessous ne changent pas de manière incompatible.

## CLI `zynx-audit`

| Surface | Stable |
|---------|--------|
| `zynx audit <path> --format text\|json\|sarif` | Oui |
| `zynx explain <RULE_ID>` | Oui |
| Codes de sortie 0 / 1 / 2 | Oui |
| Champs JSON (`tool`, `version`, `report_version`, `findings[]`, …) | Oui pour `report_version: "1.0"` |
| Identifiants de règles (`CRYPTO-001`, …) | Oui — dépréciation = alias, pas de renommage |

## MCP `zynx-mcp`

| Outil | Stable |
|-------|--------|
| `list_rules` | Oui |
| `explain_rule` | Oui |
| `audit_repo` | Oui (paramètres documentés dans `MCP.md`) |

## Enveloppe `pqc1.`

| Élément | Stable |
|---------|--------|
| Préfixe ASCII `pqc1.` | Oui |
| HKDF info `zynx-pqc1-v1`, nonce 24 octets, XChaCha20-Poly1305 | Oui |
| Base64url sans padding | Oui |
| AAD obligatoire (UTF-8) | Oui |

## Enveloppe `pqc2.` (depuis 1.1.0)

| Élément | Stable |
|---------|--------|
| Préfixe `pqc2.` | Oui (1.1.x) |
| Version octet `0x01`, ML-KEM-768 ct 1088 octets + AEAD | Oui |
| HKDF infos `zynx-pqc2-kem-v1` / `zynx-pqc2-aead-v1` | Oui |

`unseal_auto` / `zynx_unseal_auto` : stable pour dispatch par préfixe.

## Rust `zynx-core`

| API publique | Stable |
|--------------|--------|
| `MasterSecret::from_bytes` | Oui |
| `seal` / `unseal` | Oui |
| `PREFIX`, `ZynxError` codes message | Oui (codes `errors:zynx_*`) |

## Node `@zynx/shield`

| Export | Stable |
|--------|--------|
| `shield.mjs` : `init`, `initFromEnv`, `seal`, `unseal`, `isInitialized` | Oui |
| NAPI : `zynxInit`, `zynxSeal`, `zynxUnseal`, … | Oui |

## Non garanti en 1.0.x

- Nouvelles règles d’audit (ajout **compatible** dans `findings`).
- Formats de rapport `report_version` **2.0** (futur).
- Binaires npm prebuildés sur tous les triples OS (processus release, pas le contrat crypto).

## Agents

`llms.txt` (racine + paquet shield) reflète ces contrats ; en cas de divergence, ce fichier et `AUDIT_RULES.md` / `ENVELOPE_FORMAT.md` font foi.