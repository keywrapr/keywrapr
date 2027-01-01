# Changelog

Format basé sur [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/).  
Versioning [SemVer](https://semver.org/).

## [1.2.0] — 2027-01-01

### Ajouté

- **Profils d'audit** `--profile default|nist-2027|cnsa2` sur `keywrapr audit` (règles `KW-2027-001` … `007` sous `nist-2027` / `cnsa2`).
- **`keywrapr explain`** enrichi : `deadline`, `references`, `migration` pour les règles 2027.
- Rapport JSON : champs optionnels `profile`, `rules_evaluated` (`report_version` inchangé `1.0`).
- **`keywrapr fix`** : remédiation Niveau A (patchs déterministes, `--apply` opt-in) et Niveau B (snippets `@keywrapr/shield` / `keywrapr-core`).
- **SARIF** : niveaux GitHub Code Scanning + métadonnées `deadline` / `migration` sur `KW-2027-*`.
- **MCP** : `audit_repo.profile`, nouvel outil **`keywrapr_fix_plan`** (dry-run JSON).

### Changé

- Catalogue étendu : `docs/AUDIT_RULES.md`, `list_rules` / `explain_rule` MCP structurés.

## [1.1.1] — 2027-01-02

### Ajouté

- Crate **`keywrapr`** sur crates.io : `cargo install keywrapr` (façade du binaire, implémentation dans `keywrapr-audit`).
- Module public **`keywrapr_audit::cli::run`** pour réutiliser la CLI.

## [Non publié]

### Changé

- Nom public **Keywrapr** : CLI `keywrapr`, crates `keywrapr-*`, npm `@keywrapr/shield`, variable `KEYWRAPR_MASTER_SECRET`.
- Labels HKDF du format inchangés : `zynx-pqc1-v1`, `zynx-pqc2-kem-v1`, `zynx-pqc2-aead-v1`.
- Suites `standard` (ouverte), `aes256gcm` et `cnsa2` (nommées, refusées dans ce dépôt).
- Signature ML-DSA-65 des rapports JSON : `keywrapr keygen`, `audit --sign-seed`, `verify`.
- Vecteurs figés `pqc2.` et ML-DSA-65, seed effacée après usage, fichier seed restreint à l'utilisateur.
- Le scanner ignore les sources de plus de 1 Mo (`SCAN-001`).

## [1.1.0] — 2026-12-11

### Ajouté

- Enveloppe **`pqc2.`** : ML-KEM-768 (FIPS 203) + XChaCha20-Poly1305 (`keywrapr_core::seal_pqc2`, `unseal_auto`).
- Node : `sealPqc2`, `unsealPqc2`, `unsealAuto`.
- **[docs/NPM_PUBLISH.md](docs/NPM_PUBLISH.md)** — publication `@keywrapr/shield` multi-plateforme.
- **[docs/ENVELOPE_PQC2.md](docs/ENVELOPE_PQC2.md)**.

## [1.0.0] — 2026-12-11

### Ajouté

- **Audit** : CLI `keywrapr audit` / `keywrapr explain`, sorties text, JSON (`reportVersion` **1.0**), SARIF.
- **MCP** : `keywrapr-mcp` (`list_rules`, `explain_rule`, `audit_repo`).
- **Noyau** : `keywrapr-core`, enveloppe **`pqc1.`** (XChaCha20-Poly1305 + HKDF, AAD obligatoire).
- **Node** : npm **`@keywrapr/shield`** (NAPI + `shield.mjs`), `llms.txt` embarqué.
- **Exemples** : `examples/sandbox-express-mongo`, `examples/blank-client`.
- **Docs** : `API_STABILITY.md`, `SECURITY.md`, `ENVELOPE_FORMAT.md`, `NPM.md`, `FUZZ.md`, `LANGUAGES.md`.
- **Scripts** : `scripts/check-release.*`, extension `build-release` (npm release).

### Figé en 1.0

- IDs de règles d’audit (`CRYPTO-*`, `RAND-*`, etc.).
- Format rapport JSON `reportVersion: "1.0"`.
- Préfixe et parsing **`pqc1.`** (voir `docs/API_STABILITY.md`).

### Hors scope 1.0

- Enveloppe hybride **`pqc2.`** (PQC NIST).
- Publication npm registry / CI cloud (sans accord mainteneur).

## [0.8.0] — 2026-12-11

- Phase packaging : `@keywrapr/shield`, `blank-client`.

## [0.5.0] — 2026-12-11

- `keywrapr-core`, `keywrapr-node`, vecteurs golden, cible fuzz.

## [0.3.0] — 2026-12-11

- MCP, pack agents, doc builds release.

## [0.2.0] — 2026-12-11

- SARIF, explain, JSON Schema.

## [0.1.0] — 2026-12-11

- Premier CLI audit et gouvernance du dépôt.