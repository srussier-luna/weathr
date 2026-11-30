---
issue: 209
status: to-close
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

- Badge `streak_advent` (`CHOCOLUTIN_FRIEND`), « Ami de Chocolutin », rangée Fidélité après `streak_365`, indice « accueilli Chocolutin 24 jours » ; champ `only_in_december` (constructeur `december_only`).
- Visibilité : `badges::is_shown(badge, earned, is_december)` ; `collection` et `collection_progress` prennent `is_december` (source `state.holiday.is_december`, comme `[v]`). Non obtenu → seulement en décembre, total compris.
- Album : un Badge `only_in_december` sort de la grille, sur sa propre ligne repliée sous la rangée (comme Sur les traces de Sam), indice visible même non obtenu ; la grille Fidélité garde ses colonnes.
- Sauvegarde : `chocolutin_visits` (`#[serde(default)]`), même `advent_year` et même remise à zéro que `advent_days` ; `receive_chocolutin_visit(year, day)` remplit aussi la case.
- Visite en personne enregistrée seulement dans `bring_chocolate` (carte ouverte par Chocolutin) ; ni Mot de Chocolutin ni Calendrier.
- Attribution : `advent::is_complete(days)` (1 à 24) puis `App::award` (jamais en `--day`/démo).
- Modifiés : `src/badges.rs`, `src/progress/mod.rs`, `src/advent/mod.rs`, `src/app.rs`, `src/overlay.rs`.
- Build OK, fmt OK, tests 703 + autres suites, 0 échec. Clippy : seul `double_must_use` déjà présent (`src/weather/provider.rs`, hors tâche).

## Review

### Round validation — 2026-11-30

- Verifier (4 lenses ✓), round 1 : 1 majeur, 3 mineurs.
  - [correctness] majeur : l'indice dans la case élargit la grille Fidélité (3 colonnes → 1) et déborde du cadre en largeur étroite.
  - [style] indice à l'impératif, hors du modèle maison (participe passé en minuscule).
  - [elegance] `is_shown` testait l'id du Badge.
  - [style] test qui ne faisait que recopier la constante.
- Choix du joueur sur le majeur : indice sur sa propre ligne sous la grille.
- Autofix (implementer) : ligne à part via `wrap_cell` + test de largeur à 50 ; indice « accueilli Chocolutin 24 jours » ; `Badge.only_in_december` ; test supprimé.
- Round 2 : clean. Build, fmt, clippy (hors `double_must_use` préexistant) OK, tests 703 + autres suites, 0 échec.

## Verification

round 1: manual validation — not run by agent.

## Feedback
