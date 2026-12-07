---
issue: 222
status: todo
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

## Review

## Verification

## Feedback
