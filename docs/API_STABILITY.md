# Stabilité API — v1.0.0

Contrat pour intégrateurs et agents IA. En **1.0.x**, les éléments ci-dessous ne changent pas de manière incompatible.

## CLI `keywrapr-audit`

| Surface | Stable |
|---------|--------|
| `keywrapr audit <path> --format text\|json\|sarif` | Oui |
| `keywrapr audit --profile default\|nist-2027\|cnsa2` | Oui (ajout **1.2.0**, défaut `default`) |
| `keywrapr fix <path>` (dry-run ; `--apply` opt-in Niveau A) | Oui (ajout **1.2.0**) |
| `keywrapr explain <RULE_ID>` | Oui |
| Codes de sortie 0 / 1 / 2 | Oui |
| Champs JSON (`tool`, `version`, `report_version`, `findings[]`, …) | Oui pour `report_version: "1.0"` |
| Identifiants de règles (`CRYPTO-001`, …) | Oui — dépréciation = alias, pas de renommage |

## MCP `keywrapr-mcp`

| Outil | Stable |
|-------|--------|
| `list_rules` | Oui |
| `explain_rule` | Oui |
| `audit_repo` | Oui (`profile` ajouté en **1.2.0**, défaut `default`) |
| `keywrapr_fix_plan` | Oui (ajout **1.2.0**, dry-run uniquement) |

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

Les chaînes HKDF `zynx-pqc*` sont des labels de format, pas le nom du produit.

`unseal_auto` / `keywrapr_unseal_auto` : stable pour dispatch par préfixe.

## Rust `keywrapr-core`

| API publique | Stable |
|--------------|--------|
| `MasterSecret::from_bytes` | Oui |
| `seal` / `unseal` (`pqc1.`) | Oui |
| `seal_pqc2` / `unseal_pqc2` / `unseal_auto` (`pqc2.` / dispatch) | Oui (depuis 1.1.0) |
| `PREFIX`, `KeywraprError` codes message | Oui (codes `errors:keywrapr_*`) |

## Node `@keywrapr/shield`

Détail signatures : `docs/NODE.md`, `docs/LANGUAGES.md`.

| Export `shield.mjs` | Stable |
|---------------------|--------|
| `init`, `initFromEnv`, `isInitialized` | Oui |
| `seal`, `unseal` (`pqc1.`) | Oui |
| `sealPqc2`, `unsealPqc2`, `unsealAuto` | Oui (depuis 1.1.0) |
| `agentContract()` | Oui |
| AAD obligatoire ; `errors:keywrapr_aad_required` si manquant | Oui |

| Export NAPI (`index.js` / `./native`) | Stable |
|---------------------------------------|--------|
| `keywraprInit`, `keywraprInitFromEnv`, `keywraprIsInitialized` | Oui |
| `keywraprSeal`, `keywraprUnseal` | Oui |
| `keywraprSealPqc2`, `keywraprUnsealPqc2`, `keywraprUnsealAuto` | Oui (depuis 1.1.0) |

Messages d’erreur d’init stables : `errors:keywrapr_not_initialized`, `errors:keywrapr_already_initialized`, `errors:keywrapr_master_secret_missing`. Pas de paramètre `recipient` ni de sélecteur de suite en API Node (suite **`standard`** implicite).

## Suites et signature de rapport (ajout)

Ces commandes s'ajoutent sans changer `audit` / `explain` existants.

| Surface | Stable dans ce dépôt |
|---------|----------------------|
| `--suite standard` | Oui |
| `--suite aes256gcm` / `cnsa2` | Refus stable (`errors:keywrapr_suite_unavailable`) |
| `keywrapr keygen` / `verify` / `suites` | Oui |
| Préfixe de signature `mldsa65.` et domaine `keywrapr-audit-report-v1` | Oui |
| ML-DSA-87, AES-256-GCM | Non livrés |

## Non garanti en 1.0.x

- Nouvelles règles d’audit (ajout **compatible** dans `findings`).
- Formats de rapport `report_version` **2.0** (futur).
- Binaires npm prebuildés sur tous les triples OS (processus release, pas le contrat crypto).

## Agents

`llms.txt` (racine + paquet shield) reflète ces contrats ; en cas de divergence, ce fichier et `AUDIT_RULES.md` / `ENVELOPE_FORMAT.md` / `ENVELOPE_PQC2.md` / `NODE.md` font foi.