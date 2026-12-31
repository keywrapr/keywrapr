# Dépôt public et remotes

**Source de vérité :** [github.com/keywrapr/keywrapr](https://github.com/keywrapr/keywrapr)

```bash
git clone https://github.com/keywrapr/keywrapr.git
cd keywrapr
```

Vérifier le remote d’un clone existant : `git remote -v` (attendu : `origin` → `https://github.com/keywrapr/keywrapr.git` ou équivalent SSH).

## Contribuer

- Branche par changement ; pas de secrets ni `.env` réel dans les commits.
- Qualité locale : `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`.
- Vulnérabilités : [docs/SECURITY.md](SECURITY.md) — pas d’issue publique pour un exploit crypto.

## Releases binaires (optionnel)

GitHub → *Releases* : tag semver (`v1.1.0`, …) + assets CLI. Procédure : [BUILD_RELEASE.md](BUILD_RELEASE.md), [V1_RELEASE.md](V1_RELEASE.md).

## npm `@keywrapr/shield`

Guide : [NPM_PUBLISH.md](NPM_PUBLISH.md).

## Codeberg (miroir)

Un miroir Codeberg est possible ; le flux de release et la politique de sécu restent alignés sur le dépôt GitHub ci-dessus.

## Fichiers volontairement hors Git

`docs/AGILE.md` et `docs/GLOSSARY.md` sont ignorés (notes personnelles). Règles agents pour **projets clients** : [packs/agent-pack](../packs/agent-pack) (copier `packs/cursor-rules/keywrapr-client.mdc` dans le dépôt cible, pas les rules locales du mainteneur).