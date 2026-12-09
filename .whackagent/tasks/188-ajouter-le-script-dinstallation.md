---
issue: 188
status: to-close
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

- `install.sh` (nouveau, exécutable, racine) : tout dans `main` appelée à la fin (lu en entier avant exécution via `curl | bash`). Ordre : git (sinon message Mac `xcode-select --install` / Linux paquet git, exit 1) → `~/.weathr` présent (refus « weathr est déjà installé, il se met à jour tout seul. », exit 0) → Rust (rustup `-y` puis `~/.cargo/env`) → clone HTTPS `-b main` → `cargo build --release` → copie dans `~/.local/bin` (créé) → PATH.
- PATH : zsh → `~/.zshrc`, sinon `~/.bashrc` ; ligne exacte `export PATH="$HOME/.local/bin:$PATH"`, ajoutée une seule fois (`grep -qxF`).
- Ajout hors spec : compilation ratée → `~/.weathr` supprimé, « La compilation a échoué. Relance l'installation. », sinon une relance serait refusée sans binaire.
- README : commande unique d'abord, puis « Pas à pas » (git, Rust, weathr, PATH), puis « À la main » (clone HTTPS, `mkdir -p`). Plus de « privé ».
- Limite connue : bash de connexion sur Mac lit `~/.bash_profile`, pas `~/.bashrc` (rare, zsh par défaut).
- Preuve : `bash -n` OK, `cargo build` OK ; 9 scénarios en bac à sable (HOME temporaire, faux git/cargo/curl/rustup, bash 3.2) tous ✅. Pas testé : vrai réseau, vrai rustup, vraie machine Linux. shellcheck absent.

## Review

### Round validation — 2026-11-30

- Verifier (4 lenses ✓), round 1 : 1 majeur, 6 mineurs.
  - [correctness] majeur : `|` dans la ligne du glossaire cassait le tableau.
  - [correctness] build interrompu ou `cp` raté → `~/.weathr` restait, relance refusée à vie.
  - [correctness] message d'échec de build sans action ; Mac bash lit `~/.bash_profile` ; `CARGO_HOME` ignoré.
  - [elegance] `return 1` + `|| true` désactivait `set -e`.
  - [style] case du glossaire trop longue.
- Autofix (implementer) : ligne de glossaire reformulée ; `trap` EXIT (nettoyage) + `trap 'exit 130' INT TERM`, retirés après la copie ; message « Vérifie qu'un compilateur C est installé… » ; `${CARGO_HOME:-$HOME/.cargo}/env` ; `add_to_path` sans signal d'erreur.
- Round 2 : 2 mineurs — créer `~/.bash_profile` masquait `~/.profile` (où rustup écrit) ; README pas aligné. Corrigé : `login_profile` (premier présent parmi `.bash_profile`, `.bash_login`, `.profile`, sinon `.bash_profile`), README l.40.
- Round 3 : clean. `bash -n` OK, scénarios en bac à sable tous ✅ (dont SIGINT/SIGTERM, profils Mac bash).

## Verification

autopilot : scénarios du script en bac à sable (9 ✅), voir Implementation. Chaîne réelle (réseau, rustup) non lancée.

## Feedback
