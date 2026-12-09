---
issue: 222
status: to-close
wiki: [[animation]]
note: "bug fix on ne voit pas l'objet trouver, le bandeau en bas clignotte pour dire de cliquer sur r mais on le voit pas"
created: 2026-12-07
---

## Context / Decisions

> bug fix on ne voit pas l'objet trouver, le bandeau en bas clignotte pour dire de cliquer sur r mais on le voit pas

- Cause : l'objet trouvé est un seul `?` clignotant (jaune/blanc) posé au hasard sur la ligne d'horizon (`layout.horizon_y`, `src/animation/finds.rs` `Finds::render`). Sur cette ligne, le banc et les personnages du jardin (chat, bonhomme de neige, Facteur…) sont dessinés par-dessus : la Barre du bas annonce `[r] Objet !` mais rien ne se voit.
- Choix du joueur : le `?` reste sur la ligne d'herbe (`horizon_y`) ; un `R` est ajouté juste en dessous, dans la terre (`horizon_y + 1`), même colonne.
- Le `R` clignote avec le `?`, mêmes couleurs, même rythme (jaune/blanc, toutes les 10 frames).
- `?` et `R` sont dessinés par-dessus le banc et les personnages du jardin (choix du joueur) : jamais cachés.
- Position voulue :
  ```
          _||||_      ||    ^^^^^^^^^^^^^^^ === ^^^^^^^^^^^^^^^|_@__/___
  ^,^^^^^^^^^^^^^^^^^^?^^,^^^^^^^^^^^^^^*,^^^^,^^*^^^^*,^^^^,^^^^^^
    ~   .  ~~    ~  . R  ~   ~     ~      .  ~~   ~    .   ~    ~
  ```
- Rien d'autre ne change : même apparition (jour seulement, attente), même touche `[r]`, même toast, même bouteille.
- Glossaire : « Objet trouvé » à ajouter au close s'il manque.

## Acceptance criteria

- Quand la Barre du bas affiche `[r] Objet`, on voit sur la ligne d'herbe un `?` qui clignote jaune/blanc.
- Juste sous ce `?`, dans la terre, même colonne, un `R` clignote en même temps, mêmes couleurs.
- Ni le banc ni un personnage du jardin (chat, bonhomme de neige, Facteur…) ne cache le `?` ou le `R`.
- `[r]` ramasse l'objet : `?` et `R` disparaissent ensemble, le toast « Objet trouvé » s'affiche comme avant.
- La nuit ou sans objet à trouver : ni `?` ni `R`.

## Implementation

- Branche : `wa/222-rendre-visible-lobjet-trouve`, depuis `sprint/1-9` (l'ancienne `wa/222-montrer-lobjet-trouve` partait de `develop`).
- `src/animation/finds.rs` : `render` scindé en `render_bottle` (même place qu'avant) et `render_object` ; `object_cells(horizon_y)` → `?` en (x, horizon_y) et `R` en (x, horizon_y + 1), même couleur, clignotement jaune/blanc toutes les 10 frames ; `R` hors écran ignoré par `render_char`. 2 tests : `R` sous `?` même couleur (jaune frame 0, blanc frame 10) ; sans objet rien.
- `src/animation_manager.rs` : `render_object` appelé en fin de `render_garden`, après tous les personnages (banc, chat, chien, bonhomme de neige, Facteur, enfant…), avant la bannière du Nouvel An (en haut du ciel).
- Build : clippy OK (`-A clippy::double_must_use`), build OK, tests 0 échec, fmt OK.

## Review

- 2026-12-09 · wa-verifier, diff cumulé `origin/sprint/1-9...68f1469` : clean · style ✓ elegance ✓ structure ✓ correctness ✓ · 0 finding.
- Wiki : `mail.md` (Objet : `?` + `R`, jamais caché) ; glossaire : ligne « Objet trouvé ».

## Verification

round 1: build + tests only — jeu non piloté (TUI sans terminal). run: yours.

## Feedback
