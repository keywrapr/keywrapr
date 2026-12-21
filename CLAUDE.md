# Keywrapr

Keywrapr encrypts data with envelope encryption (`pqc1.` / `pqc2.`, ML-KEM-768) and audits cryptographic hygiene in a repository. It is not AES Key Wrap (RFC 3394). Do not rename it to `keywrapper`.

Follow [AGENTS.md](AGENTS.md) and [llms.txt](llms.txt). Do not invent APIs.

MCP server name: `keywrapr`. CLI: `keywrapr audit`, `keywrapr explain`, `keywrapr verify`, `keywrapr suites`. Node package: `@keywrapr/shield`. Env: `KEYWRAPR_MASTER_SECRET`. Suite `standard` only. Report signatures use ML-DSA-65.
