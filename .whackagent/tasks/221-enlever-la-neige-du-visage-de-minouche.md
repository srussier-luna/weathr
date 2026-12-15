---
issue: 221
status: to-close
wiki: [[animation]], [[scene]]
note: "il y a de la neige dans le visage de minouche — la neige des montagnes"
created: 2026-12-09
---

## Context / Decisions

> la neige des montagnes recouvre son visage quand elle passe devant

- Cause : sur le toit, `Cat::render_on_roof` (`src/animation/cat.rs`) dessine le visage `( o.o )` avec `garden::draw`, qui saute les espaces. Les deux espaces du visage laissent voir la neige des montagnes (`*`, `src/scene/mountains.rs`) derrière la maison.
- Aujourd'hui, montagnes enneigées :
  ```
   /\_/\
  (*o.o*)
  ```
- Voulu :
  ```
   /\_/\
  ( o.o )
  ```
- Correction : peindre les espaces intérieurs du visage, comme Minouche à la fenêtre (`garden::draw_solid` au lieu de `garden::draw` pour la ligne du visage).
- Les trois visages : `( o.o )`, `( O.O )`, `( -.- )`.
- Inchangé : oreilles ` /\_/\ `, rien de peint hors du contour du chat, Minouche à la fenêtre, chatons, nœud, `zZ`.

## Acceptance criteria

- Montagnes enneigées, Minouche sur le toit : aucun `*` entre `(` et `)` de son visage.
- Vrai pour les trois visages : yeux ouverts, fixes (regard du voisin), endormie.
- Les cases autour du chat (à gauche de `(`, à droite de `)`) montrent le décor comme avant.
- Minouche à la fenêtre : inchangée.

## Implementation

- Branche : `wa/221-enlever-la-neige-du-visage-de-minouche`, depuis `sprint/1-9`.
- `src/animation/cat.rs` `render_on_roof` : oreilles toujours via `garden::draw` ; ligne du visage (y + 1) via `garden::draw_solid`, qui peint les espaces entre `(` et `)`. Aucun espace avant `(` ni après `)` : le décor autour reste visible.
- Pas de test unitaire : `TerminalRenderer::new()` exige un terminal, pas de constructeur de test (hors périmètre).
- Build : clippy OK (`-A clippy::double_must_use`), build OK, tests 0 échec, fmt OK.
- BEHAVIOR: sur le toit, plus de neige des montagnes entre `(` et `)` du visage de Minouche, yeux ouverts, fixes ou endormie.

## Review

- 2026-12-09 · wa-verifier, diff cumulé `origin/sprint/1-9...5b2663d` : clean · style ✓ elegance ✓ structure ✓ correctness ✓ · 0 finding.
- Wiki : `animation.md` (Minouche sur le toit, visage `draw_solid`).

## Verification

round 1: build + tests only — jeu non piloté (TUI sans terminal). run: yours.

## Feedback
