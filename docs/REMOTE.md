# Publier Keywrapr sur GitHub ou Codeberg (plus tard)

Tant que le dépôt reste **local uniquement** : rien à faire sur cette page.

## Prérequis

- Compte sur [GitHub](https://github.com) ou [Codeberg](https://codeberg.org)
- Dépôt **vide** créé sur l’hébergeur (sans README/licence auto-générés, ou fusion manuelle)

## 1. Initialiser le remote (une fois)

```bash
cd /chemin/vers/Keywrapr

# GitHub (exemple)
git remote add origin git@github.com:VOTRE_USER/keywrapr.git
# ou HTTPS : git remote add origin https://github.com/VOTRE_USER/keywrapr.git

# Codeberg (exemple)
git remote add origin git@codeberg.org:VOTRE_USER/keywrapr.git
```

Vérifier : `git remote -v`

## 2. Premier push

```bash
git branch -M main
git push -u origin main
```

Clé SSH : configurer sur GitHub (Settings → SSH keys) ou Codeberg (Paramètres → Clés SSH).

## 3. Releases binaires (optionnel, v0.2+)

- GitHub : *Releases* → tag `v0.1.0` + assets `keywrapr` (linux/win)
- Codeberg : *Releases* équivalent

## 4. npm `@keywrapr/shield`

Guide pas à pas : **[NPM_PUBLISH.md](NPM_PUBLISH.md)**.

```bash
cd crates/keywrapr-node
npm login
npm run build && npm test
npx napi prepublish -p keywrapr-node --target npm --skip-gh-release
npm publish --access public
```

## Ne pas versionner

`docs/AGILE.md` et `docs/GLOSSARY.md` restent ignorés (usage personnel).