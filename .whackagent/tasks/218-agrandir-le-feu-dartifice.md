---
issue: 218
status: to-close
wiki: [[animation]]
note: "faire un feu d'artifice le 31 décembre au soir, s'inspirer de https://www.asciiart.eu/themes/new-year/2026 — les feux actuels sont trop peu nombreux et multicolores, une couleur chacun, comme sur l'image du joueur ; pour la 1.9"
created: 2026-12-01
---

## Context / Decisions

> faire un feu d'artifice le 31 decembre au soir — s'inspire de https://www.asciiart.eu/themes/new-year/2026

- Le jeu a déjà un feu d'artifice (`src/animation/fireworks.rs`) : la nuit, 14 juillet et ±7 jours autour du 1er janvier, petites fusées + bannière colorée (`src/animation/new_year.rs`).
- Modèle visuel du joueur (capture) : plusieurs gerbes en même temps dans le ciel nocturne, **chaque gerbe d'une seule couleur** (cyan, magenta, vert, rouge, jaune…), étincelles `*` `+` `.`, **fusées visibles** qui montent avec leur traînée (`^`, `|`, `:`), grande bannière jaune au milieu du ciel.
- **Pour tous les feux d'artifice** (Nouvel An et 14 juillet) :
  - plus de gerbes à la fois (aujourd'hui `MAX_ROCKETS = 3`, trop peu) ;
  - une couleur par gerbe (fini les étincelles multicolores dans une même gerbe) ;
  - **plein de couleurs différentes d'une gerbe à l'autre** : rouge, vert, bleu, jaune, et aussi orange, rose, cyan, violet, blanc… ; deux gerbes voisines n'ont pas la même couleur (demande du joueur : « plein de couleurs différentes, du rouge, du vert, du bleu, du jaune ») ;
  - fusée visible pendant la montée, avec traînée ;
  - étincelles variées `*` `+` `.` qui s'éteignent.
- **Bannière « BONNE ANNÉE »** en grandes lettres jaunes au milieu du ciel, **toute la journée** le 31 décembre et le 1er janvier (choix du joueur au code) ; elle remplace la petite bannière ces deux jours-là ; les autres jours de la fenêtre gardent la petite bannière.
- Dessins : idées sur asciiart.eu, jamais copiés tels quels (règle `conventions/generic.md` « ASCII drawings ») ; propositions de lettres de la bannière dans un bloc de code avant de coder si besoin.
- Toujours la nuit seulement, comme aujourd'hui ; pas de rendu cassé sur petit terminal (bannière cachée si elle ne tient pas).
- Sprint 1.9.
- Lignes de glossaire au close : Feu d'artifice, Bannière « Bonne année ».

## Acceptance criteria

- Nuit du 14 juillet ou autour du Nouvel An : plusieurs gerbes à la fois (au moins 5), chacune d'une seule couleur.
- Les gerbes à l'écran ont des couleurs variées (rouge, vert, bleu, jaune et d'autres) ; deux gerbes en même temps n'ont pas la même couleur.
- On voit chaque fusée monter avec sa traînée avant d'éclater.
- Les étincelles mélangent `*`, `+` et `.` et s'éteignent.
- 31 décembre et 1er janvier, toute la journée : « BONNE ANNÉE » en grandes lettres jaunes au milieu du ciel ; les autres jours, la petite bannière actuelle.
- Terminal trop petit : pas de bannière, pas de débordement.
- Le jour (hors nuit) : rien ne change.

## Implementation

- `src/animation/fireworks.rs` : `Burst { color, sparks }` (une couleur par gerbe) ; palette de 10 (rouge, vert, bleu, jaune, orange, rose, cyan, violet, magenta, blanc ; orange/rose/violet en RGB) ; couleur prise parmi celles absentes du ciel ; jusqu'à 10 tirs dont 5 fusées ; fusée `^` (couleur de la gerbe) + traînée `|` jaune et `:` jaune foncé, jamais sous l'horizon ; étincelles `*`/`+` puis `.` à 60 % de vie ; montée en 24 frames max (≥ 5 gerbes même sur grand terminal).
- `src/animation/new_year.rs` : `render_big` — « BONNE ANNÉE » 4 × 51 en demi-blocs jaunes, centré dans le ciel, seulement si largeur ≥ 55 et ciel ≥ 8 lignes.
- `src/holiday.rs` : `is_new_year_eve_or_day` (31 déc. et 1er janv.) ; `Holiday::new_year(year)` (démo) le met à vrai.
- `src/animation_manager.rs` : grande bannière toute la journée ces deux jours (feux toujours la nuit seulement), petite bannière sinon ; test `test_new_year_eve_and_day_hold_at_noon`.
- Notes : terminal sans couleurs RGB → orange/rose/violet peuvent ressembler au blanc ; le 31 avant l'aube compte aussi ; terminal trop petit le 31/1er → aucune bannière ; orage → bannière visible, feux cachés (comme avant).
- Build : clippy OK (`-A clippy::double_must_use`), build OK, fmt OK, tests 0 échec. Pas de `dev-date` sur cette base (sprint/1-9 antérieure à #203).

## Review

round validation — 2026-12-03 — lenses: style ✓ · elegance ✓ · structure ✓ · correctness ✓
- 🟡 [correctness] `src/holiday.rs` : test `test_new_year_eve_and_day_hold_at_noon` circulaire → supprimé (pas de point d'injection propre pour un test côté `animation_manager`). fixed
- 🟡 [structure] `src/animation/fireworks.rs` : champ `Spark.glyph` homonyme de la méthode `glyph()` → renommé `bright_glyph`. fixed
- Autofix : 1 tour, clippy + build + tests + fmt OK. Verdict : clean.

## Verification

round 1: build + tests only — jeu non piloté. À tester : run: yours (démo `--holiday` / Nouvel An).

round 2: testé par le joueur (`--fireworks --simulate clear`) : « c'est parfait ».

## Feedback
