# npm `@zynx/shield`

Paquet : `crates/zynx-node` (nom npm **`@zynx/shield`**).

## Install local (monorepo Zynx)

```bash
cd crates/zynx-node
npm install
npm run build:debug   # ou npm run build (release)
npm test
```

## Consommer depuis un autre dossier

```json
"dependencies": {
  "@zynx/shield": "file:../chemin/vers/Zynx/crates/zynx-node"
}
```

Puis `npm install` côté consommateur — le binding **`.node`** doit exister (build ci-dessus). Les binaires **ne sont pas versionnés** dans Git.

## API

Préférer **`shield.mjs`** :

```javascript
import { initFromEnv, seal, unseal } from "@zynx/shield/shield.mjs";
```

Contrat agents : `agentContract()` ou fichier `llms.txt` embarqué dans le paquet.

## Publication registry (plus tard)

Prebuilds multi-OS via `@napi-rs/cli` — voir `BUILD_RELEASE.md`. Pas de publish tant que non documenté dans `REMOTE.md`.

## Node.js

| Version | Statut |
|---------|--------|
| ≥ 18 | API shield OK si `.node` compilé |
| ≥ 22.20 | Recommandé (dépendances `@napi-rs/cli` sans warning `EBADENGINE`) |