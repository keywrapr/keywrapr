# Politique de sécurité

## Versions supportées

| Version | Support correctifs sécu |
|---------|-------------------------|
| **1.0.x** | Oui — branche stable |
| 0.x | Best effort jusqu’à migration 1.0 |

## Signaler une vulnérabilité

1. **Ne pas** ouvrir d’issue publique pour un problème exploitable (crypto, contournement seal, fuite de secret via API).
2. Contacter le mainteneur par canal privé (email / message direct — voir `docs/REMOTE.md` quand le remote est configuré).
3. Inclure : version (`keywrapr --version` / tag Git), OS, étapes de reproduction, impact estimé.

Délai cible de première réponse : **7 jours** (projet solo, best effort).

## Périmètre

| Dans le scope | Hors scope |
|---------------|------------|
| `keywrapr-core` (AEAD `pqc1.` / `pqc2.`, HKDF, signature ML-DSA-65 des rapports) | Apps tierces qui intègrent Keywrapr |
| `keywrapr-audit` (faux négatifs critiques) | Scanners génériques non listés dans `AUDIT_RULES.md` |
| `@keywrapr/shield` (NAPI, gestion secret) | Clés commitées par l’utilisateur dans son dépôt |
| `keywrapr-mcp` (chemins arbitraires **lecture seule** sur opt-in agent) | Modèle de menace réseau de ton API métier |

## Correctifs

- Correctifs publiés en **patch** semver (`1.0.1`, …).
- Crypto ou format `pqc1.` : note dans `CHANGELOG.md` + migration documentée si breaking (évité en 1.0.x).
- CVE optionnelles selon gravité et exposition.

## Bonnes pratiques intégrateur

- `KEYWRAPR_MASTER_SECRET` ≥ 32 octets, unique par déploiement, jamais en Git.
- La seed `keywrapr keygen` est une clé privée ML-DSA-65. Même règle : jamais en Git. Le fichier est restreint à l'utilisateur (mode `0600` sur Unix, ACL via `icacls` sur Windows).
- AAD stable par champ logique (`app:id|field:name`).
- Auditer avant release : `keywrapr audit` + `scripts/check-release`.
- La crate `ml-dsa` 0.1 n'a pas d'audit indépendant. Elle ne signe que les rapports JSON, pas les clés de chiffrement. Voir `docs/TECH_DEBT.md`.