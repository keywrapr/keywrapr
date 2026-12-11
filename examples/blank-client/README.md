# blank-client

Exemple **sans base** pour Zynx **1.0** : une seule dépendance **`@zynx/shield`**.

- Aujourd’hui : `file:../../crates/zynx-node` (monorepo).
- Après publish npm : `"@zynx/shield": "^1.0.0"` (même API `shield.mjs`).

## Prérequis

- Node.js **≥ 18** (recommandé **≥ 22.20** pour éviter l’avertissement `EBADENGINE` de `@napi-rs/lzma`)
- Binding natif compilé :

```bash
cd ../../crates/zynx-node
npm install
npm run build:debug
```

## Lancer

```bash
cp .env.example .env
# éditer ZYNX_MASTER_SECRET
npm install
npm test
npm start
```

`npm start` charge `ZYNX_MASTER_SECRET` via `initFromEnv()` puis affiche un JSON `{ storedPrefix, ok }`.