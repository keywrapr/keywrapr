# Langages et intégration

Keywrapr est pensé pour être consommé **sans coupler** ton stack applicatif au dépôt Keywrapr.

## Matrice (état v1.x)

| Langage / runtime | Audit (`keywrapr audit`) | Enveloppes `pqc1.` / `pqc2.` | Notes |
|-------------------|--------------------------|------------------------------|--------|
| **Rust** | binaire `keywrapr` ou lib | **`keywrapr-core`** (crate path / crates.io plus tard) | Référence |
| **Node.js** (≥ 18) | sous-process CLI / MCP | **`@keywrapr/shield`** (`shield.mjs`, NAPI) | Express, Nest, etc. |
| **Deno / Bun** | CLI | addon **`.node`** via `shield.mjs` | Bun **non garanti** — voir ci-dessous |
| **Python** | CLI + parse JSON/SARIF | sous-process vers wrapper Node/Rust, ou **PyO3** (backlog) | audit déjà OK |
| **Go, Java, PHP, Ruby, .NET** | **CLI** + JSON/SARIF | sidecar Node (`@keywrapr/shield`) ou binaire seal CLI (backlog) | specs `ENVELOPE_*.md` |
| **CI / agents** | SARIF, JSON | MCP `keywrapr-mcp` | aucun langage requis |

## Contrats agnostiques (tous langages)

Ces formats permettent d’intégrer Keywrapr **sans binding natif** :

1. **CLI** `keywrapr audit` — stdout JSON ou SARIF ; codes de sortie documentés dans `llms.txt`.
2. **MCP** — outils `list_rules`, `explain_rule`, `audit_repo` (`docs/MCP.md`).
3. **Enveloppes `pqc1.` / `pqc2.`** — chaînes UTF-8 à préfixe fixe ; `ENVELOPE_FORMAT.md`, `ENVELOPE_PQC2.md`.
   Toute stack qui peut appeler **Node** (`@keywrapr/shield`), **Rust** (`keywrapr-core`) ou un futur binaire seal peut stocker les blobs en base.

## `@keywrapr/shield` (`shield.mjs`) — signatures vérifiées

Source : `crates/keywrapr-node/shield.mjs` (ergonomie) et NAPI `crates/keywrapr-node/src/lib.rs`.  
Ce n’est **pas** l’AES Key Wrap du RFC 3394.

### Modèle de clé

- **Une clé maître par process** (initialisation unique) : secret **≥ 32 octets** (UTF-8 string ou `Buffer`).
- **`initFromEnv()`** lit **`KEYWRAPR_MASTER_SECRET`** dans l’environnement.
- **Pas de paramètre `recipient`**, **pas de chiffrement vers une clé publique device** fournie par l’appelant : pour `pqc2.`, la paire ML-KEM est **dérivée du même secret maître** (`ENVELOPE_PQC2.md`). Le **contexte** métier passe par l’**AAD** (chaîne UTF-8), identique au seal et à l’unseal.

### Exports bas niveau (NAPI via `require("./index.js")`)

Réexportés nommés depuis `shield.mjs` :  
`keywraprInit`, `keywraprInitFromEnv`, `keywraprIsInitialized`, `keywraprSeal`, `keywraprUnseal`, `keywraprSealPqc2`, `keywraprUnsealPqc2`, `keywraprUnsealAuto`.

| Fonction NAPI | Paramètres | Retour |
|---------------|------------|--------|
| `keywraprInit` | `master_secret: Buffer` | `void` ; erreur si secret invalide ou déjà initialisé |
| `keywraprInitFromEnv` | — | `void` ; erreur `errors:keywrapr_master_secret_missing` si absent |
| `keywraprIsInitialized` | — | `boolean` |
| `keywraprSeal` | `plaintext: Buffer`, `aad: string` | `string` (`pqc1.…`) |
| `keywraprUnseal` | `envelope: string`, `aad: string` | `Buffer` |
| `keywraprSealPqc2` | `plaintext: Buffer`, `aad: string` | `string` (`pqc2.…`) |
| `keywraprUnsealPqc2` | `envelope: string`, `aad: string` | `Buffer` |
| `keywraprUnsealAuto` | `envelope: string`, `aad: string` | `Buffer` (préfixe `pqc1.` ou `pqc2.`) |

### API ergonomique (`shield.mjs`)

| Fonction | Paramètres | Retour / erreurs |
|----------|------------|------------------|
| `init(masterSecret)` | `string` UTF-8 ou `Buffer` (≥ 32 octets) | `void` |
| `initFromEnv()` | — | `void` |
| `isInitialized()` | — | `boolean` |
| `seal(plaintext, aad)` | `string` ou `Buffer`, **`aad` string obligatoire** | `string` `pqc1.…` ; sinon `throw Error("errors:keywrapr_aad_required")` |
| `unseal(envelope, aad)` | `envelope` string, **`aad` string obligatoire** | `Buffer` |
| `sealPqc2(plaintext, aad)` | idem `seal` | `string` `pqc2.…` |
| `unsealPqc2(envelope, aad)` | idem `unseal` | `Buffer` |
| `unsealAuto(envelope, aad)` | idem ; détection par préfixe | `Buffer` |
| `agentContract()` | — | contenu de `llms.txt` embarqué (string) |

Les fonctions `seal*` acceptent un plaintext `string` (encodé UTF-8 en interne).

### Runtimes

| Runtime | Statut |
|---------|--------|
| **Node.js** (≥ 18, NAPI) | **Supporté** — cible des prebuilds / `npm test` |
| **Bun** | **Non garanti** — addon `.node` ; compatibilité à valider empiriquement |
| **Deno** | Non testé (charger `.node` ou CLI) |
| **Navigateur / Expo** | **Hors périmètre** de `@keywrapr/shield` (pas de NAPI) ; audit CLI/MCP ou futur sidecar/WASM backlog |

Suite crypto : **`standard`** seule ; pas de sélecteur de suite dans `shield.mjs`.

### Alignement spec tierce

Toute API « `recipient` / clé device » côté langage doit être mappée explicitement (ex. identifiants dans **l’AAD**), ou implémentée par un **autre** fournisseur crypto — **pas** par les signatures actuelles de `shield.mjs`. Intégration recommandée : adaptateur externe + `keywrapr audit` en CI, sans couplage de dépôt (`docs/ROADMAP.md`, open core composable).

## Roadmap bindings

| Priorité | Cible | Livrable |
|----------|--------|----------|
| Fait v0.4+ | Node | NAPI `keywraprInit` / `keywraprSeal` / `keywraprUnseal` |
| Fait 1.1+ | Node | `sealPqc2` / `unsealPqc2` / `unsealAuto` — préfixe `pqc2.` (`ENVELOPE_PQC2.md`) |
| Fait v0.8 | npm | `@keywrapr/shield` local ; prebuilds registry = backlog |
| Post v1 | Rust | crate publié + optional WASM (`wasm32`) pour edge |
| Backlog | Python / Go | PyO3 ou cgo si demande communauté |

## Ce qui n’est pas un « langage Keywrapr »

- Pas de DSL propriétaire : **Rust** pour le noyau, **JSON Schema** pour les rapports d’audit.
- Pas de dépendance à un cloud Keywrapr : clé maître = **ton** secret (`KEYWRAPR_MASTER_SECRET`).

## Choisir une intégration

| Besoin | Choix recommandé |
|--------|------------------|
| API Node/TS existante | `@keywrapr/shield` — voir `examples/blank-client` |
| Microservice polyglot | JSON audit via CLI ; seal via Node `@keywrapr/shield` ou futur binaire seal CLI |
| Agent Cursor / Claude Code / Codex | MCP `keywrapr` + `AGENTS.md` + `CLAUDE.md` + `llms.txt` |
| Lib embarquée mobile native | attendre **WASM** ou sidecar ; ne pas réimplémenter AEAD sans spec |