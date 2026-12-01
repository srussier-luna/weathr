---
issue: 218
status: todo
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
- **Bannière « BONNE ANNÉE »** en grandes lettres jaunes au milieu du ciel, le 31 décembre au soir et le 1er janvier ; elle remplace la petite bannière ces deux jours-là ; les autres jours de la fenêtre gardent la petite bannière.
- Dessins : idées sur asciiart.eu, jamais copiés tels quels (règle `conventions/generic.md` « ASCII drawings ») ; propositions de lettres de la bannière dans un bloc de code avant de coder si besoin.
- Toujours la nuit seulement, comme aujourd'hui ; pas de rendu cassé sur petit terminal (bannière cachée si elle ne tient pas).
- Sprint 1.9.
- Lignes de glossaire au close : Feu d'artifice, Bannière « Bonne année ».

## Acceptance criteria

- Nuit du 14 juillet ou autour du Nouvel An : plusieurs gerbes à la fois (au moins 5), chacune d'une seule couleur.
- Les gerbes à l'écran ont des couleurs variées (rouge, vert, bleu, jaune et d'autres) ; deux gerbes en même temps n'ont pas la même couleur.
- On voit chaque fusée monter avec sa traînée avant d'éclater.
- Les étincelles mélangent `*`, `+` et `.` et s'éteignent.
- 31 décembre au soir et 1er janvier la nuit : « BONNE ANNÉE » en grandes lettres jaunes au milieu du ciel ; les autres jours, la petite bannière actuelle.
- Terminal trop petit : pas de bannière, pas de débordement.
- Le jour (hors nuit) : rien ne change.

## Implementation

## Review

## Verification

## Feedback
