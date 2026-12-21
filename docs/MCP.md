# Keywrapr MCP (stdio)

Binaire : `keywrapr-mcp` (crate `keywrapr-mcp`).

## Tools

| Tool | Description |
|------|-------------|
| `list_rules` | IDs et titres des règles |
| `explain_rule` | `rule_id` → description + remédiation |
| `audit_repo` | `path`, optional `format` (json/sarif/text), `severity` |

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