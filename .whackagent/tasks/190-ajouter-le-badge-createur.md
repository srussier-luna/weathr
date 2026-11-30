---
issue: 190
status: todo
wiki: [[mail]]
note: "Un Badge Contribution pour qui a créé le jeu."
created: 2026-11-30
---

## Context / Decisions

> Un Badge Contribution pour qui a créé le jeu.

- Version **v1.8.3**. Base `develop`.
- Badge **« Créateur du village »**, indice « a fait naître le village », rangée **Contribution**, après « Plume du village ».
- Donné comme « Plume du village » : le nom git de la machine (`updater::git_user_name()`) doit être dans une liste `CREATORS = ["srussier-luna"]`, via `is_listed`.
- Comme tout Badge Contribution : affiché et compté seulement s'il est obtenu (`is_shown`).
- Gagné au lancement, comme les autres Badges Contribution (`collect_badges`), jamais en `--day`/démo.
- `CONTRIBUTORS` reste vide (ne pas y toucher).
- Glossaire : aucune nouvelle ligne.

## Acceptance criteria

- Machine avec `git config user.name` = `srussier-luna` : carte « Créateur du village » au lancement, Badge dans la rangée Contribution avec « a fait naître le village ».
- Autre nom git (ou aucun) : pas de Badge, rangée Contribution inchangée.
- Le Badge reste après changement de nom git.
- Anciennes sauvegardes chargent sans erreur.

## Implementation

## Review

## Verification

## Feedback
