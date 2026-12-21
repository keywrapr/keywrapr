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
npx napi prepublish -p keywrapr-node --target npm --skip-gh-release
```

> Sans matrix CI : répéter le build sur **win32-x64**, **linux-x64-gnu**, **darwin-arm64** (minimum), copier les `.node` dans le layout attendu par `napi prepublish`, puis relancer la commande avant publish.

## 3. Publier

```bash
# Scope public obligatoire la première fois
npm publish --access public
```

Version : alignée sur `package.json` (semver lockstep avec Rust `1.x`).

## 4. Consommateur

```json
"@keywrapr/shield": "^1.1.0"
```

```javascript
import { seal, sealPqc2, unsealAuto } from "@keywrapr/shield/shield.mjs";
```

## GitHub Actions (optionnel)

Voir [NAPI-RS CI template](https://napi.rs/docs/deep-dive/release) — **non activé** dans ce dépôt sans accord mainteneur. Tu peux copier un workflow `napi-rs` plus tard pour builds matriciels automatiques.

## Dépannage

| Problème | Piste |
|----------|--------|
| `Cannot find module './*.node'` | `npm run build` non exécuté après install |
| Mauvaise arch | optionalDependency manquante pour l’OS ; republier avec prebuild |
| `EBADENGINE` lzma | Node ≥ **22.20** recommandé pour `@napi-rs/cli` |