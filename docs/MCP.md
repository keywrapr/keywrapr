# Keywrapr MCP (stdio)

Binaire : `keywrapr-mcp` (crate `keywrapr-mcp`).

## Tools

| Tool | Description |
|------|-------------|
| `list_rules` | Toutes les règles (`CRYPTO-*`, `KW-2027-*`, …) avec `deadline`, `references`, `migration` |
| `explain_rule` | `rule_id` → même métadonnées en JSON |
| `audit_repo` | `path`, `format` (json/sarif/text), `severity`, **`profile`** (`default` \| `nist-2027` \| `cnsa2`, défaut `default`) |
| `keywrapr_fix_plan` | `path`, **`profile`** (défaut `nist-2027`) — **dry-run strict** : JSON `FixPlan` (findings, diffs Niveau A, snippets Niveau B), **jamais d'écriture disque** |

Le profil **`cnsa2`** est un **audit de conformité CNSA 2.0** (distinct de la suite d'enveloppe Enterprise `cnsa2`, non implémentée en OSS).

## Build

```bash
cargo build --release -p keywrapr-mcp
```

Binaire : `target/release/keywrapr-mcp.exe` (Windows) ou `target/release/keywrapr-mcp` (Linux).

## Cursor (exemple local)

Dans les paramètres MCP du projet ou utilisateur :

```json
{
  "mcpServers": {
    "keywrapr": {
      "command": "d:/chemin/vers/Keywrapr/target/release/keywrapr-mcp.exe"
    }
  }
}
```

En développement :

```json
{
  "mcpServers": {
    "keywrapr": {
      "command": "cargo",
      "args": ["run", "-p", "keywrapr-mcp", "--quiet", "--"],
      "cwd": "d:/chemin/vers/Keywrapr"
    }
  }
}
```

Logs du serveur sur **stderr** ; stdout réservé au protocole MCP.