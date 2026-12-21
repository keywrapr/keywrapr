# Keywrapr — ROADMAP

Dernière mise à jour : 2026-12-21

## Principes

- Produit autonome, intégrable par tout projet tiers (`0.x` → semver).
- Adoption applications internes du mainteneur : **après v1.0.0** et critères ci-dessous.
- Licence **MIT OR Apache-2.0** ; coût **0 €** (pas de SaaS obligatoire).
- Agent-first : `AGENTS.md`, `CLAUDE.md`, `llms.txt`, JSON stable, SARIF + MCP.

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
- [x] Fuzz local documenté + gate `scripts/check-release` — PQC NIST = `pqc2.` backlog
- [x] Prebuilds via `build-release` (local ; CI cloud sans accord)
- [x] `blank-client` consomme `@keywrapr/shield` seul (`file:` ou npm futur)
- [x] `CHANGELOG.md` + `docs/SECURITY.md` + `docs/V1_RELEASE.md`

## Backlog (post 1.1)

- [x] `pqc2.` ML-KEM-768 + doc `ENVELOPE_PQC2.md` (1.1.0)
- [x] Procédure npm multi-OS `NPM_PUBLISH.md`
- [x] Suites documentées ; seule `standard` est implémentée (`docs/SUITES.md`)
- [x] Signature ML-DSA-65 du rapport JSON (`docs/AUDIT_SIGNATURE.md`)
- [ ] Suite `aes256gcm` (AES-256-GCM + ML-KEM-768) — édition entreprise
- [ ] Suite `cnsa2` (ML-KEM-1024 + ML-DSA-87 + AES-256-GCM) — édition entreprise
- CBOM CycloneDX, rapport HTML (VLM-friendly)
- Sidecar TLS hybride
- Offre Enterprise (PKCS #11, OpenBao, sans bridler Community)

## Hors périmètre v1

TEE, FHE, ZK généraliste, MPC opérationnel, DLP LLM prod, CI cloud sans accord mainteneur.