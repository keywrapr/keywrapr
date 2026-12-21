# npm `@keywrapr/shield`

Paquet : `crates/keywrapr-node` (nom npm **`@keywrapr/shield`**).

## Install local (monorepo Keywrapr)

```bash
cd crates/keywrapr-node
npm install
npm run build:debug   # ou npm run build (release)
npm test
```

## Consommer depuis un autre dossier

```json
"dependencies": {
  "@keywrapr/shield": "file:../chemin/vers/Keywrapr/crates/keywrapr-node"
}
```

Puis `npm install` côté consommateur — le binding **`.node`** doit exister (build ci-dessus). Les binaires **ne sont pas versionnés** dans Git.

## API

Préférer **`shield.mjs`** :

```javascript
import { initFromEnv, seal, unseal } from "@keywrapr/shield/shield.mjs";
```

Contrat agents : `agentContract()` ou fichier `llms.txt` embarqué dans le paquet.

## Publication registry

Procédure complète : **[NPM_PUBLISH.md](NPM_PUBLISH.md)** (`napi prepublish` + `npm publish --access public`).

## Node.js

| Version | Statut |
|---------|--------|
| ≥ 18 | API shield OK si `.node` compilé |
| ≥ 22.20 | Recommandé (dépendances `@napi-rs/cli` sans warning `EBADENGINE`) |