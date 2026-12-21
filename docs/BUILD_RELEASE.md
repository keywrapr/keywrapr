# Binaires release (local, sans CI cloud)

Conforme à la ROADMAP phase 3 — builds manuels tant que GitHub Actions n’est pas activé.

## Audit + MCP (poste dev Windows)

```powershell
cd Keywrapr
cargo build --release -p keywrapr-audit -p keywrapr-mcp
```

Artefacts :

- `target/release/keywrapr.exe` — CLI (`keywrapr audit`, `keywrapr explain`)
- `target/release/keywrapr-mcp.exe` — serveur MCP

## Linux x86_64 (depuis Windows, cross-compile)

Installer la cible :

```bash
rustup target add x86_64-unknown-linux-gnu
```

Puis (toolchain linker GNU requis, ex. WSL ou mingw) :

```bash
cargo build --release -p keywrapr-audit -p keywrapr-mcp --target x86_64-unknown-linux-gnu
```

Alternative simple : builder **sur le VPS** avec Rust installé (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).

## Linux aarch64 (VPS ARM)

```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release -p keywrapr-audit -p keywrapr-mcp --target aarch64-unknown-linux-gnu
```

## Vérification

```bash
./keywrapr audit ./examples/sandbox-express-mongo
./keywrapr explain CRYPTO-001
```

## Publication GitHub / Codeberg Releases

Checklist complète : `docs/V1_RELEASE.md`. Tag type `v1.0.0` — voir `docs/REMOTE.md`.