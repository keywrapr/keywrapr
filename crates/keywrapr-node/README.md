# @keywrapr/shield

Enveloppe **`pqc1.`** / **`pqc2.`** pour Node.js (NAPI + `shield.mjs`), aligné sur Rust `keywrapr-core` **1.2.0**.

## Installation

```bash
npm install @keywrapr/shield
```

Définir un secret maître (≥ 32 octets) :

```bash
export KEYWRAPR_MASTER_SECRET="$(openssl rand -base64 32)"
```

## Exemple (`pqc2.` + lecture automatique)

```javascript
import { initFromEnv, sealPqc2, unsealAuto } from "@keywrapr/shield/shield.mjs";

const ctx = await initFromEnv();
const aad = "mon-app:v1";
const plain = new TextEncoder().encode("donnée sensible");

const sealed = await sealPqc2(ctx, plain, aad);
const back = await unsealAuto(ctx, sealed, aad); // dispatch pqc1. / pqc2.
```

## Développement (dépôt)

```bash
npm install
npm run build:debug
npm test
```

Voir [docs/NPM.md](../../docs/NPM.md) · [docs/NODE.md](../../docs/NODE.md) · [docs/NPM_PUBLISH.md](../../docs/NPM_PUBLISH.md).