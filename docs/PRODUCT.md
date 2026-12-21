# Keywrapr — Produit

Keywrapr chiffre des données par enveloppe (`pqc1.` / `pqc2.`) et **audite** la dette cryptographique d’un dépôt. Ce n’est pas l’AES Key Wrap du RFC 3394.

**Pour qui :** équipes backend (Node/Express et assimilés), SaaS self-host, intégrateurs soumis à inventaire crypto.

**Ce n’est pas :** hébergeur d’applications, auth utilisateurs finaux, base de données.

**Livraison :** CLI `keywrapr` (audit, signature ML-DSA-65 du rapport JSON), MCP `keywrapr-mcp`, bibliothèque **`@keywrapr/shield`**, `llms.txt` pour agents IA. Suite ouverte : `standard`. AES-256-GCM et le niveau NIST 5 sont nommés et réservés à l'édition entreprise.

**Licence :** MIT OR Apache-2.0 au choix.