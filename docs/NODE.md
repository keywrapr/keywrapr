# Bindings Node (`@keywrapr/shield`)

Crate **`crates/keywrapr-node`** — paquet npm **`@keywrapr/shield`**. Voir aussi [NPM.md](NPM.md).

Keywrapr chiffre par enveloppes **`pqc1.`** et **`pqc2.`** (suite **`standard`** : ML-KEM-768 + XChaCha20-Poly1305). Ce produit **n’est pas** l’AES Key Wrap du [RFC 3394](https://www.rfc-editor.org/rfc/rfc3394).

Référence détaillée multi-langages : [LANGUAGES.md](LANGUAGES.md) (section `shield.mjs`). Stabilité semver : [API_STABILITY.md](API_STABILITY.md). Formats : [ENVELOPE_FORMAT.md](ENVELOPE_FORMAT.md), [ENVELOPE_PQC2.md](ENVELOPE_PQC2.md).

Les suites **`aes256gcm`** et **`cnsa2`**, ainsi que sidecar HTTP, HSM ou PKCS#11, **ne sont pas** exposées par ce paquet Node (réservées backlog Enterprise).

## Développement local

```bash
cd crates/keywrapr-node
npm install
npm run build:debug
npm test
```

Le binaire **`.node`** est généré localement (non versionné) ; `index.js` est produit par `@napi-rs/cli`.

**Runtime :** Node.js **≥ 18** (NAPI) — supporté. **Bun**, Deno et navigateurs / Expo : **non garantis** (addon natif).

## Exports npm

| Entrée | Fichier | Rôle |
|--------|---------|------|
| `main` / `"."` | `shield.mjs` | API ergonomique recommandée |
| `./shield.mjs` | idem | alias explicite |
| `./native` | `index.js` | bindings NAPI bruts |
| `./llms.txt` | `llms.txt` | contrat agents (copie racine) |

`engines.node` : `>=18`.

## API ergonomique (`shield.mjs`) — recommandée

Source : `crates/keywrapr-node/shield.mjs`. Import typique :

```javascript
import {
  init,
  initFromEnv,
  isInitialized,
  seal,
  unseal,
  sealPqc2,
  unsealPqc2,
  unsealAuto,
  agentContract,
} from "@keywrapr/shield/shield.mjs";
```

| Fonction | Paramètres | Retour / erreurs |
|----------|------------|------------------|
| `init(masterSecret)` | `string` UTF-8 ou `Buffer`, **≥ 32 octets** | `void` |
| `initFromEnv()` | — | lit **`KEYWRAPR_MASTER_SECRET`** |
| `isInitialized()` | — | `boolean` |
| `seal(plaintext, aad)` | `string` ou `Buffer`, **`aad` string obligatoire** | `string` préfixe **`pqc1.`** |
| `unseal(envelope, aad)` | `envelope` string, **`aad` string obligatoire** | `Buffer` |
| `sealPqc2(plaintext, aad)` | idem `seal` | `string` préfixe **`pqc2.`** |
| `unsealPqc2(envelope, aad)` | idem `unseal` | `Buffer` |
| `unsealAuto(envelope, aad)` | idem ; choix **`pqc1.`** / **`pqc2.`** par préfixe | `Buffer` |
| `agentContract()` | — | contenu de `llms.txt` embarqué (`string`) |

Les fonctions `seal` / `sealPqc2` encodent un `string` en UTF-8 avant l’appel NAPI.

Si `aad` est absent ou n’est pas une string, `shield.mjs` lève **`Error("errors:keywrapr_aad_required")`**. La même **AAD** doit être fournie au seal et à l’unseal (contexte métier : tenant, champ, etc.).

### Modèle de clé

- **Une initialisation par process** (`init` ou `initFromEnv`).
- Secret maître **≥ 32 octets** ; pas de rotation via l’API Node.
- **Pas de paramètre `recipient`** ni de chiffrement vers une **clé publique externe** fournie par l’appelant. Pour **`pqc2.`**, la paire ML-KEM est **dérivée du même secret maître** (voir [ENVELOPE_PQC2.md](ENVELOPE_PQC2.md)).
- Aucun sélecteur de suite dans l’API Node : seule la suite **`standard`** est implémentée.

### Exemple (aligné sur `examples/blank-client`)

```javascript
import { initFromEnv, seal, unseal } from "@keywrapr/shield/shield.mjs";

initFromEnv();

const aad = "example:blank-client|field:demo";
const token = process.env.DEMO_TOKEN ?? "replace-me-in-prod";
const stored = seal(token, aad);
const recovered = unseal(stored, aad).toString("utf8");
```

### Exemple `pqc2.` et `unsealAuto` (aligné sur `test/shield_smoke.mjs`)

```javascript
import { init, sealPqc2, unsealPqc2, unsealAuto, isInitialized } from "@keywrapr/shield/shield.mjs";

init(Buffer.alloc(32, 0x42));
// isInitialized() === true

const aad = "example:blank-client|field:demo";
const enc2 = sealPqc2("pq-token", aad);
// enc2.startsWith("pqc2.")
const plain = unsealAuto(enc2, aad).toString("utf8");
```

Les réexportations nommées NAPI (`keywraprSeal`, …) sont aussi exportées depuis `shield.mjs` pour les appels directs au binding.

## API NAPI brute (`index.js` / `./native`)

Source : `crates/keywrapr-node/src/lib.rs`. **Huit** fonctions exportées (aucune autre) :

| Fonction NAPI | Paramètres | Retour |
|---------------|------------|--------|
| `keywraprInit` | `master_secret: Buffer` | `void` |
| `keywraprInitFromEnv` | — | `void` |
| `keywraprIsInitialized` | — | `boolean` |
| `keywraprSeal` | `plaintext: Buffer`, `aad: string` | `string` (`pqc1.…`) |
| `keywraprUnseal` | `envelope: string`, `aad: string` | `Buffer` |
| `keywraprSealPqc2` | `plaintext: Buffer`, `aad: string` | `string` (`pqc2.…`) |
| `keywraprUnsealPqc2` | `envelope: string`, `aad: string` | `Buffer` |
| `keywraprUnsealAuto` | `envelope: string`, `aad: string` | `Buffer` |

### Erreurs NAPI (messages `reason`)

| Code | Quand |
|------|--------|
| `errors:keywrapr_not_initialized` | seal/unseal sans `init` / `initFromEnv` |
| `errors:keywrapr_already_initialized` | second `keywraprInit` |
| `errors:keywrapr_master_secret_missing` | `keywraprInitFromEnv` sans variable d’env |
| `errors:keywrapr_*` (core) | secret invalide, enveloppe corrompue, AAD incorrect, etc. — mappées en **`GenericFailure`** avec le message `KeywraprError` |

Sur la couche ergonomique, l’AAD manquant est normalisé en **`errors:keywrapr_aad_required`** avant l’appel NAPI.

## Exemple Express / Mongo (NAPI direct)

Après `keywraprInit` ou `keywraprInitFromEnv` au boot :

```javascript
import { keywraprSeal, keywraprUnseal, keywraprInitFromEnv } from "@keywrapr/shield/native";

keywraprInitFromEnv();

const aad = "app:sandbox|field:social_token";
const sealed = keywraprSeal(Buffer.from(token, "utf8"), aad);
// doc.socialToken = sealed;

const plain = keywraprUnseal(doc.socialToken, aad);
```

Préférer **`shield.mjs`** pour accepter les plaintexts `string` et les erreurs AAD explicites.