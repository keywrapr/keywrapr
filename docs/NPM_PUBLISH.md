# Publier `@keywrapr/shield` sur npm (multi-OS)

Paquet : `crates/keywrapr-node`. Les binaires `.node` **ne sont pas dans Git** ; npm distribue des **optionalDependencies** par plateforme (`@keywrapr/shield-win32-x64-msvc`, etc.).

## Prérequis

- Compte [npmjs.com](https://www.npmjs.com/) avec droit sur le scope `@keywrapr`
- `npm login`
- `@napi-rs/cli` (déjà en devDependency)
- Rust + cibles natives pour **chaque** OS que tu publies (souvent via 3 runners ou machines distinctes)

## 1. Build release (plateforme courante)

```bash
cd crates/keywrapr-node
npm install
npm run build
npm test
```

## 2. Préparer le manifest npm (optional deps)

Génère / met à jour les entrées `optionalDependencies` et les paquets satellites :

```bash
cd crates/keywrapr-node
npm run build
npx napi create-npm-dirs --npm-dir npm
# Copier les .node de chaque OS dans npm/<triplet>/ (ou `napi artifacts` après matrix CI)
npx napi pre-publish -p npm
```

(`prepublishOnly` dans `package.json` enchaîne build release + `napi pre-publish`.)

> Sans matrix CI : répéter le build sur **win32-x64**, **linux-x64-gnu**, **darwin-arm64** (minimum), copier les `.node` dans le layout attendu par `napi prepublish`, puis relancer la commande avant publish.

## 3. Publier

Après `pre-publish`, `package.json` contient les `optionalDependencies` vers `@keywrapr/shield-<triplet>`. Publier **d’abord** chaque paquet dans `npm/*/` (ou laisser la CI le faire), puis le métapaquet :

```bash
npm publish --access public
```

> `prepublishOnly` échoue si un triplet listé dans `napi.targets` n’a pas son `.node` dans `npm/<triplet>/` — utiliser la matrix **`.github/workflows/npm-publish.yml`** pour les 5 plateformes.

Version : alignée sur `package.json` (semver lockstep avec Rust `1.x`).

## 4. Consommateur

```json
"@keywrapr/shield": "^1.2.0"
```

```javascript
import { seal, sealPqc2, unsealAuto } from "@keywrapr/shield/shield.mjs";
```

## GitHub Actions

Workflow **`.github/workflows/npm-publish.yml`** :

- **Manuel** : Actions → *npm-publish-shield* → `workflow_dispatch` (champ `version` pour contrôle humain ; la version publiée est celle de `package.json` sur le ref checkout).
- **Tag** : pousser `shield-v1.2.0` (ou `shield-v*`) déclenche build matrix + `npm publish`.
- Auth : **OIDC Trusted Publishing** (`id-token: write`) — pas de `NPM_TOKEN`.
- **npmjs.com** : Trusted Publisher sur **chaque** paquet (`@keywrapr/shield` + les 5 `@keywrapr/shield-*`). Workflow filename = **`npm-publish.yml`** (pas `npm-publish-shield.yml` ; le libellé Actions *npm-publish-shield* vient du champ `name:` du YAML).

Alternative locale (une seule plateforme) : sections 1–3 ci-dessus.

## Dépannage

| Problème | Piste |
|----------|--------|
| `Cannot find module './*.node'` | `npm run build` non exécuté après install |
| Mauvaise arch | optionalDependency manquante pour l’OS ; republier avec prebuild |
| `EBADENGINE` lzma | Node ≥ **22.20** recommandé pour `@napi-rs/cli` |
| `403` OIDC / permission denied après preuve Sigstore | Trusted Publisher manquant ou workflow **`npm-publish.yml`**, repo **`keywrapr/keywrapr`**, environment vide — vérifier **le paquet qui échoue** (souvent le premier de la boucle, ex. `@keywrapr/shield-darwin-arm64`) |