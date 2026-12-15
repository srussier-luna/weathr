---
issue: 190
status: to-close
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

- `src/badges.rs` : `CREATORS = ["srussier-luna"]` sous `WRITERS`, `is_village_creator` via `is_listed`, Badge `village_creator` « Créateur du village », indice « a fait naître le village », icône maison étincelante (` *^* ` / ` /_\ ` / ` |_| `, choisie par l'agent, à revoir), après `village_quill`. `CONTRIBUTORS` inchangé.
- `src/app.rs` : champ `is_village_creator` rempli dans `App::new` depuis `git_user_name()`, palier dans `collect_badges` après `village_quill` (passe par `awards_badges`, jamais en `--day`).
- Tests : `test_village_creator_goes_to_the_listed_creator` ; rangée Contribution et décomptes mis à jour (5 dans `badges.rs`, 3 dans `src/overlay.rs`) ; Badge absent tant que non obtenu.
- Clippy (hors `double_must_use` préexistant), build, fmt OK ; tests verts.

## Review

### Round validation — 2026-11-30

- Verifier (4 lenses ✓) : 1 mineur — [structure] la ligne Contribution du glossaire ne citait pas « Créateur du village ».
- Corrigé (PM, doc seule) : nom ajouté à la liste de la ligne Contribution. Aucun code modifié.

## Verification

autopilot : app non lancée, build + tests seulement.

## Feedback
