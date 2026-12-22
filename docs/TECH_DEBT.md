# Dette technique — Keywrapr

| Sévérité | Fichier / zone | Description | Statut |
|----------|----------------|-------------|--------|
| — | `crates/keywrapr-core/fuzz` | Fuzz local `unseal` et `unseal_pqc2` (`FUZZ.md`) | Suivi |
| Basse | npm publish | Prebuilds **3+ OS** avant 1er publish registry (voir `NPM_PUBLISH.md`) | Suivi |
| Moyenne | `ml-dsa` 0.1 | Crate RustCrypto non auditée indépendamment (avertissement upstream). Usage limité à la signature de rapports, pas à la garde de clés. | Suivi |

Création ou aggravation → une ligne ici. Pas de `TODO` / `FIXME` sans entrée.