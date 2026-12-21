# Langages et intégration

Keywrapr est pensé pour être consommé **sans coupler** ton stack applicatif au dépôt Keywrapr.

## Matrice (état v0.5)

| Langage / runtime | Audit (`keywrapr audit`) | Enveloppe `pqc1.` seal/unseal | Notes |
|-------------------|----------------------|-------------------------------|--------|
| **Rust** | binaire `keywrapr` ou lib future | **`keywrapr-core`** (crate path / crates.io plus tard) | Référence |
| **Node.js** (≥ 18) | sous-process CLI / MCP | **`@keywrapr/shield`** (`crates/keywrapr-node`, NAPI) | Express, Nest, etc. |
| **Deno / Bun** | CLI | via **FFI `.node`** ou réimplémentation port | non testé v0.5 |
| **Python** | CLI + parse JSON/SARIF | **sous-process** vers petit wrapper Node/Rust, ou **PyO3** (backlog) | audit déjà OK |
| **Go, Java, PHP, Ruby, .NET** | **CLI** + JSON/SARIF | **CLI sidecar** (futur `keywrapr seal`) ou FFI Node | contrat `pqc1.` portable |
| **CI / agents** | SARIF, JSON | MCP `keywrapr-mcp` | aucun langage requis |

## Contrats agnostiques (tous langages)

Ces formats permettent d’intégrer Keywrapr **sans binding natif** :

1. **CLI** `keywrapr audit` — stdout JSON ou SARIF ; codes de sortie documentés dans `llms.txt`.
2. **MCP** — outils `list_rules`, `explain_rule`, `audit_repo` (`docs/MCP.md`).
3. **Enveloppe `pqc1.`** — chaîne UTF-8 avec préfixe fixe ; spec dans `ENVELOPE_FORMAT.md`.  
   Toute stack qui peut appeler un **micro-service** ou un **binaire seal/unseal** (prévu CLI v0.5+) peut stocker les blobs en base.

## Roadmap bindings

| Priorité | Cible | Livrable |
|----------|--------|----------|
| Fait v0.4+ | Node | NAPI `keywraprInit` / `keywraprSeal` / `keywraprUnseal` |
| Fait v0.8 | npm | `@keywrapr/shield` local ; prebuilds registry = backlog |
| Post v1 | Rust | `keywrapr` crate publié + optional WASM (`wasm32`) pour edge |
| Backlog | Python / Go | PyO3 ou cgo si demande communauté |
| Backlog | PQC hybride | `pqc2.` — même API, nouveau préfixe |

## Ce qui n’est pas un « langage Keywrapr »

- Pas de DSL propriétaire : **Rust** pour le noyau, **JSON Schema** pour les rapports d’audit.
- Pas de dépendance à un cloud Keywrapr : clé maître = **ton** secret (`KEYWRAPR_MASTER_SECRET`).

## Choisir une intégration

| Besoin | Choix recommandé |
|--------|------------------|
| API Node/TS existante | `@keywrapr/shield` — voir `examples/blank-client` |
| Microservice polyglot | JSON audit via CLI ; seal via sidecar Node ou futur `keywrapr seal` |
| Agent Cursor / Claude Code / Codex | MCP `keywrapr` + `AGENTS.md` + `CLAUDE.md` + `llms.txt` |
| Lib embarquée mobile native | attendre **WASM** ou sidecar ; ne pas réimplémenter AEAD sans spec |