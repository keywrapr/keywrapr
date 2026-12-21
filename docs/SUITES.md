# Suites cryptographiques

Le préfixe du ciphertext dit comment déchiffrer. La suite dit ce qu'un déploiement a le droit de produire. `pqc1.` et `pqc2.` restent figés.

| Suite | Contenu | Dépôt | Préfixe |
|---|---|---|---|
| `standard` | XChaCha20-Poly1305 ; encapsulation **ML-KEM-768** pour `pqc2.` | Ouvert, livré | `pqc1.` / `pqc2.` |
| `aes256gcm` | **AES-256-GCM** + ML-KEM-768 | Entreprise, non livré ici | futur, distinct |
| `cnsa2` | AES-256-GCM + **ML-KEM-1024** + **ML-DSA-87** | Entreprise, non livré ici | futur, distinct |

```bash
keywrapr suites
keywrapr audit ./repo --suite standard
```

`--suite aes256gcm` ou `--suite cnsa2` quitte avec le code **2** et `errors:keywrapr_suite_unavailable`. Un nom hors liste quitte avec `errors:keywrapr_suite_unknown`.

La signature des rapports d'audit est **ML-DSA-65** pour toutes les suites ouvertes. Elle ne chiffre pas les données. Voir [AUDIT_SIGNATURE.md](AUDIT_SIGNATURE.md).

PKCS #11, OpenBao, ML-KEM-1024 et ML-DSA-87 ne sont pas dans ce dépôt.
