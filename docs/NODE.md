# Bindings Node (`@keywrapr/shield`)

Crate **`crates/keywrapr-node`** — paquet npm **`@keywrapr/shield`**. Voir aussi [NPM.md](NPM.md).

## Développement local

```bash
cd crates/keywrapr-node
npm install
npm run build:debug
npm test
```

Le binaire **`.node`** est généré localement (non versionné) ; `index.js` est produit par `@napi-rs/cli`.

API recommandée : `import { seal, unseal, init } from "@keywrapr/shield/shield.mjs"`.

## API

| Fonction | Rôle |
|----------|------|
| `keywraprInit(secret: Buffer)` | Charge le secret maître (≥ 32 octets), une fois |
| `keywraprInitFromEnv()` | Lit `KEYWRAPR_MASTER_SECRET` |
| `keywraprSeal(plaintext: Buffer, aad: string)` | Retourne `pqc1.…` |
| `keywraprUnseal(envelope: string, aad: string)` | Retourne le buffer clair |
| `keywraprIsInitialized()` | État SDK |

L'**AAD** doit être identique entre seal et unseal (ex. `tenant:1|field:oauth_refresh`).

## Exemple Express / Mongo

Après init au boot du serveur, stocker dans un champ string :

```javascript
const sealed = keywraprSeal(Buffer.from(token, "utf8"), "app:sandbox|field:social_token");
// doc.socialToken = sealed;
```

Lecture :

```javascript
const plain = keywraprUnseal(doc.socialToken, "app:sandbox|field:social_token");
```