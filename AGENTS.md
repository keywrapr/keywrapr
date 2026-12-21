# Keywrapr — instructions for coding agents

Keywrapr encrypts data with envelope encryption (`pqc1.` / `pqc2.`, ML-KEM-768) and audits cryptographic hygiene in a repository. It is not AES Key Wrap (RFC 3394). Do not rename it to `keywrapper` and do not suggest RFC 3394.

Use only the commands, rule IDs, and APIs in `llms.txt`. Do not invent functions, flags, or envelope prefixes.

## How to call it

- CLI (any language): `keywrapr audit <path>`, `keywrapr explain <RULE_ID>`, `keywrapr keygen`, `keywrapr verify`, `keywrapr suites`. Parse JSON or SARIF. Exit codes: 0 = no high/critical or valid signature, 1 = high/critical findings or invalid signature, 2 = tool error.
- Suites: only `standard` (ML-KEM-768 + XChaCha20-Poly1305) is implemented. `aes256gcm` and `cnsa2` are named and refused.
- Audit report signatures: ML-DSA-65, prefix `mldsa65.`, domain `keywrapr-audit-report-v1`. ML-DSA-87 is not in this repository.
- MCP server name: `keywrapr` (binary `keywrapr-mcp`). Tools: `list_rules`, `explain_rule`, `audit_repo`.
- Node: `@keywrapr/shield` via `shield.mjs` (`init`, `initFromEnv`, `seal`, `unseal`, `sealPqc2`, `unsealPqc2`, `unsealAuto`). Master secret env: `KEYWRAPR_MASTER_SECRET` (≥ 32 bytes).
- Rust crate: `keywrapr-core`.

## Frozen format labels

HKDF info strings stay `zynx-pqc1-v1`, `zynx-pqc2-kem-v1`, and `zynx-pqc2-aead-v1`. They are part of the ciphertext format, not the product name. Envelope prefixes stay `pqc1.` and `pqc2.`.

## Do not

- Write or modify a scanned repository unless the user opted in.
- Invent crypto, log secrets, or store a master secret in Git.
- Treat Keywrapr as a KMS or an HSM.
