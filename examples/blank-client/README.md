# blank-client

Exemple **sans base** pour Keywrapr **1.0** : une seule dépendance **`@keywrapr/shield`**.

- Aujourd’hui : `file:../../crates/keywrapr-node` (monorepo).
- Après publish npm : `"@keywrapr/shield": "^1.0.0"` (même API `shield.mjs`).

## Prérequis

- Node.js **≥ 18** (recommandé **≥ 22.20** pour éviter l’avertissement `EBADENGINE` de `@napi-rs/lzma`)
- Binding natif compilé :

```bash
cd ../../crates/keywrapr-node
npm install
npm run build:debug
```

## Lancer

```bash
cp .env.example .env
# éditer KEYWRAPR_MASTER_SECRET
npm install
npm test
npm start
```

`npm start` charge `KEYWRAPR_MASTER_SECRET` via `initFromEnv()` puis affiche un JSON `{ storedPrefix, ok }`.