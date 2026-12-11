# Binaires release (local, sans CI cloud)

Conforme à la ROADMAP phase 3 — builds manuels tant que GitHub Actions n’est pas activé.

## Audit + MCP (poste dev Windows)

```powershell
cd Zynx
cargo build --release -p zynx-audit -p zynx-mcp
```

Artefacts :

- `target/release/zynx.exe` — CLI (`zynx audit`, `zynx explain`)
- `target/release/zynx-mcp.exe` — serveur MCP

## Linux x86_64 (depuis Windows, cross-compile)

Installer la cible :

```bash
rustup target add x86_64-unknown-linux-gnu
```

Puis (toolchain linker GNU requis, ex. WSL ou mingw) :

```bash
cargo build --release -p zynx-audit -p zynx-mcp --target x86_64-unknown-linux-gnu
```

Alternative simple : builder **sur le VPS** avec Rust installé (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).

## Linux aarch64 (VPS ARM)

```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release -p zynx-audit -p zynx-mcp --target aarch64-unknown-linux-gnu
```

## Vérification

```bash
./zynx audit ./examples/sandbox-express-mongo
./zynx explain CRYPTO-001
```

## Publication GitHub / Codeberg Releases

Checklist complète : `docs/V1_RELEASE.md`. Tag type `v1.0.0` — voir `docs/REMOTE.md`.