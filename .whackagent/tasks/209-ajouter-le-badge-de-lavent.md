---
issue: 209
status: todo
wiki: [[mail]], [[animation]]
note: "ajouter des badges lié au calendrier de l'avent"
created: 2026-11-30
---

## Context / Decisions

- Sprint **Avent** (1.8.3). Base `sprint/avent`, qui contient déjà #196 et #197.
- Un seul Badge : **« Ami de Chocolutin »**, rangée **Fidélité**.
  - Paliers, calendrier complet et bébé renne écartés : grâce aux mots de #197, les 24 cases se remplissent toujours.
- Gagné quand Chocolutin a été **reçu en personne** les 24 jours (1er–24 décembre) d'une même année.
  - Une case remplie par un Mot de Chocolutin (jour manqué) ne compte pas.
  - Un jour manqué → plus possible cette année-là, retentable l'année suivante.
- Sauvegarde : noter les jours où Chocolutin est venu en personne, pour l'année en cours, même remise à zéro annuelle que `advent_days`. Champs `#[serde(default)]`.
- Id commençant par `streak_` (test : tous les Badges Fidélité ont cet id). Vérifier les tests qui filtrent `streak_` (`src/badges.rs` ~l.836) : ce Badge n'est pas une série de jours d'affilée.
- **Visibilité** (anti-divulgâchage) :
  - Obtenu → affiché et compté toute l'année.
  - Pas obtenu → affiché (verrouillé, avec son indice) et compté **seulement en décembre**.
  - Pas obtenu hors décembre → absent de l'Album et du total, comme un Badge Contribution non obtenu (`is_shown`).
- Indice proposé : « Accueillir Chocolutin chaque jour de l'Avent ».
- Attribution sur la date réelle (ou `--today` de #203), jamais en `--day`/démo (règle existante).
- Glossaire : aucune nouvelle ligne (Badge et Chocolutin y sont déjà).

## Acceptance criteria

- Chocolutin reçu en personne du 1er au 24 décembre → carte Badge « Ami de Chocolutin » le 24, à la carte du chocolat.
- Un jour manqué (mot lu ensuite) → pas de Badge cette année, même avec les 24 cases remplies.
- Badge non obtenu, en juin : l'Album ne le montre pas, le total de Badges ne le compte pas.
- Badge non obtenu, en décembre : rangée Fidélité, verrouillé, avec son indice.
- Badge obtenu : visible en juin comme en décembre.
- L'année suivante, avec un jour manqué l'année d'avant : 24 jours en personne → Badge gagné.
- `--day N` en décembre : jamais de Badge.
- Les anciennes sauvegardes chargent sans erreur.

## Implementation

## Review

## Verification

## Feedback
