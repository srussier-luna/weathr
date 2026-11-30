---
issue: 188
status: todo
wiki: [[updater]]
note: "ajouter un protocole d'installation dans le read me"
created: 2026-11-30
---

## Context / Decisions

> Un nouveau joueur installe weathr seul.
>
> ajouter un protocole d'installation dans le read me

- Version **v1.8.3**. Base `develop`.
- Une seule commande pour tout installer : `curl -fsSL https://raw.githubusercontent.com/srussier-luna/weathr/main/install.sh | bash`. Le dépôt est public (vérifié), le README a tort de dire « privé » : phrase corrigée.
- Script `install.sh` à la racine du dépôt, **Mac et Linux** (bash). Windows à part (#208).
- Étapes du script :
  - git absent → s'arrête avec la commande à lancer (Mac : `xcode-select --install` ; Linux : paquet `git`).
  - Rust absent (`cargo` introuvable) → installe Rust tout seul avec rustup (`-y`), sans demander.
  - `~/.weathr` existe déjà → **refus** : « weathr est déjà installé, il se met à jour tout seul. » Rien n'est touché.
  - Clone en HTTPS (`-b main`) dans `~/.weathr`, `cargo build --release`, copie du binaire dans `~/.local/bin` (créé s'il manque).
  - `~/.local/bin` absent du PATH → ajoute la ligne `export PATH` au profil du shell (`~/.zshrc` ou `~/.bashrc`), puis dit d'ouvrir un nouveau terminal.
  - Fin : dit de lancer `weathr`.
- README, section Installation : la commande unique d'abord, puis les prérequis pas à pas (git, Rust, ce que fait le script, PATH), puis l'installation à la main (les 3 commandes actuelles, clone en HTTPS).
- La sauvegarde n'est jamais touchée.
- Glossaire : + Script d'installation.

## Acceptance criteria

- Mac sans Rust : la commande unique installe Rust, clone, compile, copie le binaire ; `weathr` se lance dans un nouveau terminal.
- `~/.local/bin` absent du PATH : une ligne `export PATH` est ajoutée au profil, une seule fois même si on relance.
- git absent : le script s'arrête avec la commande à lancer, sans rien installer.
- `~/.weathr` déjà présent : message « déjà installé », rien n'est modifié.
- Le README montre la commande unique en premier, puis les prérequis pas à pas ; il ne dit plus que le dépôt est privé.
- Linux (bash) : même déroulé.

## Implementation

## Review

## Verification

## Feedback
