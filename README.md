# Zynx

Outil open source de cybersécurité : **audit crypto** (`zynx audit`) et, à terme, enveloppe de données versionnée (`pqc1.`).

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
- [llms.txt](llms.txt) — contrat agents IA

## Développement

```bash
cargo test --workspace
cargo clippy --workspace -- -D warnings
```