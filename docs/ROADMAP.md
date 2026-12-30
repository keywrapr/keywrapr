# Keywrapr — ROADMAP

Dernière mise à jour : 2026-12-30

## Principes

- Produit autonome, intégrable par tout projet tiers (`0.x` → semver).
- Adoption applications internes du mainteneur : **après v1.0.0** et critères ci-dessous.
- Licence **MIT OR Apache-2.0** ; coût **0 €** (pas de SaaS obligatoire).
- Agent-first : `AGENTS.md`, `CLAUDE.md`, `llms.txt`, JSON stable, SARIF + MCP.

## Open core composable

Keywrapr est un **produit autonome** (licence **MIT OR Apache-2.0**, coût 0 € sur le périmètre OSS). Il peut être vendu et opéré **sans** aucun autre produit. Les intégrations tierces (langages, frameworks, CI) passent par des **contrats stables** : CLI, formats d’enveloppe, JSON/SARIF, MCP — pas par un couplage de dépôt.

### OSS (livré — gratuit)

- CLI **`keywrapr`** : `audit`, `explain`, `keygen`, `verify`, `suites` ; sorties JSON, text, SARIF (`llms.txt`, `schemas/audit-report.schema.json`).
- **`keywrapr-core`** : suite **`standard`** uniquement (ML-KEM-768 + XChaCha20-Poly1305) ; enveloppes **`pqc1.`** et **`pqc2.`** ; labels HKDF figés (`zynx-pqc1-v1`, `zynx-pqc2-kem-v1`, `zynx-pqc2-aead-v1`).
- Signatures de rapport d’audit **`mldsa65.`** (domaine `keywrapr-audit-report-v1\n`) — `docs/AUDIT_SIGNATURE.md`.
- npm **`@keywrapr/shield`** (Node NAPI, `crates/keywrapr-node/shield.mjs`) ; variable d’env **`KEYWRAPR_MASTER_SECRET`** (≥ 32 octets).
- MCP **`keywrapr-mcp`** : `list_rules`, `explain_rule`, `audit_repo` — `docs/MCP.md` (serveur distinct de tout autre MCP produit).

Les suites **`aes256gcm`** et **`cnsa2`** sont **nommées** mais **non implémentées** en OSS : refus avec `errors:keywrapr_suite_unavailable` (`keywrapr suites`, `docs/SUITES.md`).

### Pro / Team (backlog payant — non livré)

- Dashboard **`web/`** et suivi de la dette crypto dans la durée.
- Export **CBOM CycloneDX**, rapports HTML adaptés agents.
- Packs de règles / **historique d’audits multi-dépôts**.

### Enterprise (backlog payant — non livré)

- Suites **`aes256gcm`** et **`cnsa2`** (au-delà de `standard`).
- Connecteurs **HSM / PKCS#11**, **OpenBao**, abstraction **`KeyProvider`**.
- **Sidecar HTTP TLS** et contrat HTTP (`docs/openapi.yaml` — absent aujourd’hui).
- **`sdk/ts/`** dédié sidecar, support et SLA.

### Interopérabilité neutre

- Consommation **polyglotte** : audit via sous-process CLI ; enveloppes via **Node** (`@keywrapr/shield`) ou **`keywrapr-core`** en Rust ; agents via **MCP Keywrapr**.
- Frameworks tiers (ex. langages IA-first) peuvent brancher un **adaptateur externe** sur `@keywrapr/shield` et la CI **`keywrapr audit --format json|sarif`** **sans** fusion de dépôts, **sans** fusion des serveurs MCP, **sans** exposer les formats figés dans leur grammaire.
- Keywrapr **ne dépend pas** de ces frameworks pour fonctionner.

Les phases chronologiques ci-dessous décrivent l’**historique de livraison OSS** ; les paliers Pro/Enterprise ci-dessus ne sont **pas** des engagements de date.

---

## Phase 0 — Gouvernance

- [x] ROADMAP, PRODUCT, TECH_DEBT, rules Cursor
- [x] Dual licence MIT / Apache
- [x] `llms.txt`, `clippy.toml`

## Phase 1 — v0.1.0 · Audit

- [x] `crates/keywrapr-audit` — `keywrapr audit <path>`
- [x] Règles v0.1 + `AUDIT_RULES.md`
- [x] JSON `reportVersion: "1.0"`
- [x] Fixtures + sandbox express
- [ ] Publication release binaire (optionnel)

## Phase 2 — v0.2.0 · Agent & CI

- [x] `--format sarif`
- [x] `keywrapr explain <RULE_ID>`
- [x] JSON Schema publié (`schemas/audit-report.schema.json`)

## Phase 3 — v0.3.0 · MCP & distribution

- [x] Serveur MCP (audit) — `crates/keywrapr-mcp`, `docs/MCP.md`
- [x] Pack agents — `packs/cursor-rules`, `packs/agent-pack`
- [x] Prebuilds (doc + scripts) — `docs/BUILD_RELEASE.md`, `scripts/build-release.*`

## Phase 4 — v0.4.0 / v0.5.0 · Noyau + Node

- [x] `keywrapr-core` + `ENVELOPE_FORMAT.md` (`pqc1.` AEAD classique)
- [x] Vecteur golden `pqc1.` + cible `cargo-fuzz` (`docs/FUZZ.md`) — PQC NIST = avec `pqc2.`
- [x] `keywrapr-node` : init / seal / unseal (NAPI) — `docs/NODE.md`

## Phase 5 — v0.8.0 · Packaging

- [x] npm `@keywrapr/shield` + `llms.txt` embarqué — `crates/keywrapr-node`, `docs/NPM.md`
- [x] `examples/blank-client`

## Phase 6 — v1.0.0

- [x] API publique figée — `docs/API_STABILITY.md`
- [x] `pqc1.` stable — `ENVELOPE_FORMAT.md` + vecteur golden
- [x] Fuzz local documenté + gate `scripts/check-release` — hybride PQC `pqc2.` livré en 1.1.0
- [x] Prebuilds via `build-release` (local ; CI cloud sans accord)
- [x] `blank-client` consomme `@keywrapr/shield` seul (`file:` ou npm futur)
- [x] `CHANGELOG.md` + `docs/SECURITY.md` + `docs/V1_RELEASE.md`

## Backlog (post 1.1)

Voir aussi **Open core composable** (Pro / Team / Enterprise).

- [x] `pqc2.` ML-KEM-768 + doc `ENVELOPE_PQC2.md` (1.1.0)
- [x] Procédure npm multi-OS `NPM_PUBLISH.md`
- [x] Suites documentées ; seule `standard` est implémentée (`docs/SUITES.md`)
- [x] Signature ML-DSA-65 du rapport JSON (`docs/AUDIT_SIGNATURE.md`)
- [ ] Suite `aes256gcm` (AES-256-GCM + ML-KEM-768) — Enterprise
- [ ] Suite `cnsa2` (ML-KEM-1024 + ML-DSA-87 + AES-256-GCM) — Enterprise
- [ ] CBOM CycloneDX, rapport HTML (VLM-friendly) — Pro/Team
- [ ] Sidecar TLS hybride, `docs/openapi.yaml` — Enterprise
- [ ] PKCS#11, OpenBao, `KeyProvider` — Enterprise (sans bridler Community OSS)

## Hors périmètre v1

TEE, FHE, ZK généraliste, MPC opérationnel, DLP LLM prod, CI cloud sans accord mainteneur.