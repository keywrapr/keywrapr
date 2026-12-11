# Changelog

Format basé sur [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/).  
Versioning [SemVer](https://semver.org/).

## [1.1.0] — 2026-12-11

### Ajouté

- Enveloppe **`pqc2.`** : ML-KEM-768 (FIPS 203) + XChaCha20-Poly1305 (`zynx_core::seal_pqc2`, `unseal_auto`).
- Node : `sealPqc2`, `unsealPqc2`, `unsealAuto`.
- **[docs/NPM_PUBLISH.md](docs/NPM_PUBLISH.md)** — publication `@zynx/shield` multi-plateforme.
- **[docs/ENVELOPE_PQC2.md](docs/ENVELOPE_PQC2.md)**.

## [1.0.0] — 2026-12-11

### Ajouté

- **Audit** : CLI `zynx audit` / `zynx explain`, sorties text, JSON (`reportVersion` **1.0**), SARIF.
- **MCP** : `zynx-mcp` (`list_rules`, `explain_rule`, `audit_repo`).
- **Noyau** : `zynx-core`, enveloppe **`pqc1.`** (XChaCha20-Poly1305 + HKDF, AAD obligatoire).
- **Node** : npm **`@zynx/shield`** (NAPI + `shield.mjs`), `llms.txt` embarqué.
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

- Phase packaging : `@zynx/shield`, `blank-client`.

## [0.5.0] — 2026-12-11

- `zynx-core`, `zynx-node`, vecteurs golden, cible fuzz.

## [0.3.0] — 2026-12-11

- MCP, pack agents, doc builds release.

## [0.2.0] — 2026-12-11

- SARIF, explain, JSON Schema.

## [0.1.0] — 2026-12-11

- Premier CLI audit et gouvernance du dépôt.