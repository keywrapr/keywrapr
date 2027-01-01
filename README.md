# Keywrapr

Keywrapr chiffre des données par enveloppe (`pqc1.` / `pqc2.`, ML-KEM-768) et audite la crypto d’un dépôt. Ce n’est pas l’algorithme AES Key Wrap du RFC 3394.

Outil open source : CLI **`keywrapr audit`**, noyau **`keywrapr-core`**, bindings Node **`@keywrapr/shield`**. Modèle **open core composable** (OSS vs offres futures) : [docs/ROADMAP.md](docs/ROADMAP.md#open-core-composable). Contrat agents : [AGENTS.md](AGENTS.md), [CLAUDE.md](CLAUDE.md), [llms.txt](llms.txt).

## Licence

**MIT OR Apache-2.0** — au choix. Voir [LICENSE-MIT](LICENSE-MIT) et [LICENSE-APACHE-2.0](LICENSE-APACHE-2.0). Pour contribuer : [CONTRIBUTING.md](CONTRIBUTING.md).

## Quickstart

### Installation (crates.io)

```bash
cargo install keywrapr-audit   # fournit la CLI `keywrapr`
cargo install keywrapr-mcp     # serveur MCP
```

### Boucle Détecter → Patcher → Protéger (v1.2.0)

```bash
# 1. Détecter — jalons NSA/NIST/ANSSI 2027 (CI en échec si Critical/High)
keywrapr audit ./mon-repo --profile nist-2027 --format sarif

# 2. Patcher — dry-run par défaut ; Niveau A seulement avec --apply
keywrapr fix ./mon-repo --profile nist-2027
keywrapr fix ./mon-repo --profile nist-2027 --format patch > keywrapr-2027.patch
keywrapr fix ./mon-repo --profile nist-2027 --apply

# 3. Protéger — chiffrement applicatif pqc2. (ML-KEM-768)
# Node : @keywrapr/shield (sealPqc2 / unsealAuto) · Rust : keywrapr-core
```

`--profile cnsa2` = **audit** aligné CNSA 2.0 (pas la suite de chiffrement Enterprise du même nom).

### Audit CLI

```bash
keywrapr audit ./examples/sandbox-express-mongo --format json
keywrapr audit ./examples/sandbox-express-mongo --format sarif
keywrapr explain CRYPTO-001
keywrapr suites
keywrapr keygen --out report.seed
```

Depuis la racine du dépôt :

```bash
cargo run -p keywrapr-audit -- audit ./examples/sandbox-express-mongo
```

## Documentation

- [docs/PRODUCT.md](docs/PRODUCT.md)
- [docs/ROADMAP.md](docs/ROADMAP.md)
- [docs/AUDIT_RULES.md](docs/AUDIT_RULES.md)
- [docs/ENVELOPE_FORMAT.md](docs/ENVELOPE_FORMAT.md)
- [docs/NODE.md](docs/NODE.md)
- [docs/NPM.md](docs/NPM.md) · [docs/NPM_PUBLISH.md](docs/NPM_PUBLISH.md)
- [docs/ENVELOPE_PQC2.md](docs/ENVELOPE_PQC2.md)
- [docs/SUITES.md](docs/SUITES.md) — `standard` livré ; `aes256gcm` et `cnsa2` réservés
- [docs/AUDIT_SIGNATURE.md](docs/AUDIT_SIGNATURE.md) — ML-DSA-65 sur le JSON d'audit
- [examples/blank-client](examples/blank-client)
- [docs/LANGUAGES.md](docs/LANGUAGES.md) — compatibilité par langage
- [llms.txt](llms.txt) — contrat agents IA

## MCP (agents)

```bash
cargo build --release -p keywrapr-mcp
```

Configuration : [docs/MCP.md](docs/MCP.md). Pack règles client : [packs/agent-pack](packs/agent-pack).

## Shield (Node)

```bash
cd crates/keywrapr-node && npm install && npm run build:debug && npm test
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