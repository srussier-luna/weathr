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
- Choix du joueur : descendre le `?` d'une ligne (`horizon_y + 1`, dans le sol, sous le banc) et ajouter un `R` juste en dessous (`horizon_y + 2`), même colonne.
- Le `R` clignote avec le `?`, mêmes couleurs, même rythme (jaune/blanc, toutes les 10 frames).
- Ordre de dessin inchangé (pas demandé) ; la nouvelle ligne échappe au banc et aux personnages.
- Rien d'autre ne change : même apparition (jour seulement, attente), même touche `[r]`, même toast, même bouteille.
- Glossaire : « Objet trouvé » à ajouter au close s'il manque.

## Acceptance criteria

- Quand la Barre du bas affiche `[r] Objet`, on voit dans le sol, une ligne sous la ligne du banc, un `?` qui clignote jaune/blanc.
- Juste sous ce `?`, même colonne, un `R` clignote en même temps, mêmes couleurs.
- Le banc et les personnages du jardin ne cachent plus l'objet.
- `[r]` ramasse l'objet : `?` et `R` disparaissent ensemble, le toast « Objet trouvé » s'affiche comme avant.
- La nuit ou sans objet à trouver : ni `?` ni `R`.

## Implementation

## Review

## Verification

## Feedback
