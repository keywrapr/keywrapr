# blank-client

Exemple **sans base** : `@zynx/shield` en dépendance locale (`file:../../crates/zynx-node`).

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