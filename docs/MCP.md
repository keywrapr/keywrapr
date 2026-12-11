# Zynx MCP (stdio)

Binaire : `zynx-mcp` (crate `zynx-mcp`).

## Tools

| Tool | Description |
|------|-------------|
| `list_rules` | IDs et titres des règles |
| `explain_rule` | `rule_id` → description + remédiation |
| `audit_repo` | `path`, optional `format` (json/sarif/text), `severity` |

## Build

```bash
cargo build --release -p zynx-mcp
```

Binaire : `target/release/zynx-mcp.exe` (Windows) ou `target/release/zynx-mcp` (Linux).

## Cursor (exemple local)

Dans les paramètres MCP du projet ou utilisateur :

```json
{
  "mcpServers": {
    "zynx": {
      "command": "d:/chemin/vers/Zynx/target/release/zynx-mcp.exe"
    }
  }
}
```

En développement :

```json
{
  "mcpServers": {
    "zynx": {
      "command": "cargo",
      "args": ["run", "-p", "zynx-mcp", "--quiet", "--"],
      "cwd": "d:/chemin/vers/Zynx"
    }
  }
}
```

Logs du serveur sur **stderr** ; stdout réservé au protocole MCP.