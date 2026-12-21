# Signature des rapports d'audit (ML-DSA-65)

Le rapport JSON est signé pour qu'un tiers vérifie qu'il n'a pas été modifié après le scan. L'AEAD des enveloppes `pqc1.` / `pqc2.` ne couvre pas ce fichier.

Algorithme : **ML-DSA-65** (FIPS 204, catégorie NIST 3), crate `ml-dsa`. ML-DSA-87 n'est pas dans ce dépôt.

## Message signé

Les octets exacts du fichier rapport, précédés du domaine fixe :

```text
keywrapr-audit-report-v1\n
```

`keywrapr audit --format json` écrit le JSON pretty-print **plus un saut de ligne final**. La signature couvre ces octets, pas une autre mise en forme.

## Fichiers

| Fichier | Contenu |
|---|---|
| seed | 32 octets bruts. C'est la clé privée. Ne pas la committer. |
| `<seed>.pub` | Clé publique ML-DSA-65, octets bruts (1 952). |
| signature | Une ligne `mldsa65.` + Base64 URL-safe sans padding. |

## Commandes

```bash
keywrapr keygen --out report.seed
keywrapr audit ./repo --format json --sign-seed report.seed --signature-out report.sig > report.json
keywrapr verify --report report.json --signature report.sig --public-key report.seed.pub
```

Codes de `verify` : **0** signature valide, **1** signature invalide (`errors:keywrapr_signature_invalid`), **2** erreur d'outil (fichier illisible, clé publique incorrecte).

`--sign-seed` exige `--format json` et `--signature-out`. Le code de sortie de `audit` reste celui des findings (0 ou 1) : la signature est écrite même si le rapport contient des alertes.
