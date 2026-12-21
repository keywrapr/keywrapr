# Checklist release v1.0.x

Sans CI cloud (conforme garde-fous). À exécuter sur la machine de release.

## 1. Qualité

```bash
# Depuis la racine Keywrapr
./scripts/check-release.sh
# ou
pwsh -File scripts/check-release.ps1
```

Inclut : `cargo test --workspace`, `clippy -D warnings`, `@keywrapr/shield` npm test, `blank-client` test.

## 2. Fuzz (optionnel, nightly)

```bash
cd crates/keywrapr-core/fuzz
cargo fuzz run unseal_envelope -- -max_total_time=120
```

Voir `FUZZ.md`. Non bloquant si nightly non installé — noter dans notes de release.

## 3. Binaires Rust

```powershell
pwsh -File scripts/build-release.ps1
```

Artefacts : `target/release/keywrapr.exe`, `keywrapr-mcp.exe` (adapter sur Linux).

## 4. Addon npm (plateforme courante)

```bash
cd crates/keywrapr-node
npm run build
```

Les `.node` ne sont **pas** commités ; joindre aux assets de release ou publier sur npm (phase post-remote).

## 5. Tag Git

```bash
git tag -a v1.0.0 -m "Keywrapr 1.0.0 — audit + pqc1. + @keywrapr/shield"
```

Voir `REMOTE.md` pour push et GitHub/Codeberg Releases.

## 6. Communication

- Mettre à jour `CHANGELOG.md` si entrées manquantes.
- Rappeler `SECURITY.md` pour les signalements.