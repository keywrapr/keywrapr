# Zynx

Outil open source de cybersécurité : **audit crypto** (`zynx audit`) et enveloppe de données versionnée **`pqc1.`** (`zynx-core` / bindings Node).

## Licence

**MIT OR Apache-2.0** — au choix. Voir [LICENSE-MIT](LICENSE-MIT) et [LICENSE-APACHE-2.0](LICENSE-APACHE-2.0).

## Quickstart (audit)

```bash
cargo install --path crates/zynx-audit
zynx audit ./examples/sandbox-express-mongo --format json
zynx audit ./examples/sandbox-express-mongo --format sarif
zynx explain CRYPTO-001
```

Depuis la racine du dépôt :

```bash
cargo run -p zynx-audit -- audit ./examples/sandbox-express-mongo
```

## Documentation

- [docs/PRODUCT.md](docs/PRODUCT.md)
- [docs/ROADMAP.md](docs/ROADMAP.md)
- [docs/AUDIT_RULES.md](docs/AUDIT_RULES.md)
- [docs/ENVELOPE_FORMAT.md](docs/ENVELOPE_FORMAT.md)
- [docs/NODE.md](docs/NODE.md)
- [docs/NPM.md](docs/NPM.md) · [docs/NPM_PUBLISH.md](docs/NPM_PUBLISH.md)
- [docs/ENVELOPE_PQC2.md](docs/ENVELOPE_PQC2.md)
- [examples/blank-client](examples/blank-client)
- [docs/LANGUAGES.md](docs/LANGUAGES.md) — compatibilité par langage
- [llms.txt](llms.txt) — contrat agents IA

## MCP (agents)

```bash
cargo build --release -p zynx-mcp
```

Configuration : [docs/MCP.md](docs/MCP.md). Pack règles client : [packs/agent-pack](packs/agent-pack).

## Shield (Node)

```bash
cd crates/zynx-node && npm install && npm run build:debug && npm test
```

Exemple : [examples/blank-client](examples/blank-client).

## Développement

```bash
cargo test --workspace
cargo clippy --workspace -- -D warnings
powershell -File scripts/check-release.ps1   # gate avant tag v1.x
```

Release : [docs/V1_RELEASE.md](docs/V1_RELEASE.md) · [CHANGELOG.md](CHANGELOG.md) · [docs/SECURITY.md](docs/SECURITY.md) · stabilité [docs/API_STABILITY.md](docs/API_STABILITY.md).

Binaires : [docs/BUILD_RELEASE.md](docs/BUILD_RELEASE.md).