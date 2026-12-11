# Bindings Node (`zynx-node`)

Bindings **NAPI-RS** pour l'enveloppe `pqc1.` (voir `ENVELOPE_FORMAT.md`).

## Développement local

```bash
cd crates/zynx-node
npm install
npm run build:debug
```

Le binaire `.node` est émis à côté du crate ; `index.js` est généré par `@napi-rs/cli`.

## API

| Fonction | Rôle |
|----------|------|
| `zynxInit(secret: Buffer)` | Charge le secret maître (≥ 32 octets), une fois |
| `zynxInitFromEnv()` | Lit `ZYNX_MASTER_SECRET` |
| `zynxSeal(plaintext: Buffer, aad: string)` | Retourne `pqc1.…` |
| `zynxUnseal(envelope: string, aad: string)` | Retourne le buffer clair |
| `zynxIsInitialized()` | État SDK |

L'**AAD** doit être identique entre seal et unseal (ex. `tenant:1|field:oauth_refresh`).

## Exemple Express / Mongo

Après init au boot du serveur, stocker dans un champ string :

```javascript
const sealed = zynxSeal(Buffer.from(token, "utf8"), "app:sandbox|field:social_token");
// doc.socialToken = sealed;
```

Lecture :

```javascript
const plain = zynxUnseal(doc.socialToken, "app:sandbox|field:social_token");
```