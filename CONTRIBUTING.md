# Contribuer à Keywrapr

Merci de votre intérêt pour [Keywrapr](https://github.com/keywrapr/keywrapr) (audit crypto, enveloppes `pqc1.` / `pqc2.`).

## Avant de proposer une Pull Request

1. **Lire** [CLA.md](CLA.md) et [TRADEMARKS.md](TRADEMARKS.md).
2. **Ouvrir une PR** : cela vaut **acceptation** de la CLA (licence large au bénéficiaire **Arnaud Rivollier**, avec possibilité de **transfert** vers une société créée ou contrôlée par le mainteneur pour la continuité du projet — voir clause Successor dans [CLA.md](CLA.md)).
3. **Discuter** les changements importants via une issue avant un gros chantier (surtout crypto, formats d’enveloppe, schémas JSON).

## Qualité

Depuis la racine du dépôt :

```bash
cargo test --workspace
cargo clippy --workspace -- -D warnings
```

Pour les zones touchées :

```bash
cargo run -p keywrapr-audit -- audit ./chemin-cible
```

Respecter [docs/API_STABILITY.md](docs/API_STABILITY.md) pour toute modification d’API publique (CLI, JSON, NAPI, préfixes `pqc1.` / `pqc2.`).

## Sécurité et hygiène

- **Ne pas** committer de secrets (`.env`, clés, seeds `keywrapr keygen`, PEM).
- **Ne pas** inclure de chemins personnels ou d’identifiants internes dans les exemples.
- Signaler les vulnérabilités selon [docs/SECURITY.md](docs/SECURITY.md) (pas d’issue publique pour un exploit exploitable).

## Portée

- Contributions bienvenues : `crates/`, `docs/`, `schemas/`, `examples/`, tests, règles d’audit documentées dans [docs/AUDIT_RULES.md](docs/AUDIT_RULES.md).
- Éviter les changements hors scope (refactor cosmétique, CI cloud) sans accord du mainteneur.

## Licence du projet

Le code est distribué sous **MIT OR Apache-2.0** (au choix). Vos contributions sont couvertes par [CLA.md](CLA.md) en complément.

## Maintainers

Les maintainers fusionnent les PR après revue et tests verts. Le droit de merge n’implique pas automatiquement la titularité du copyright du dépôt (voir licences et CLA).