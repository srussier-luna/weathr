---
issue: 120
status: grilling
wiki: [[mail]]
note: "Découpé de #113 (parapluie « Ajouter un secret »), sprint « Le secret ». Saison 2, débloquée par la piste de #119, après la saison 1 (#116)."
created: 2026-12-15
---

## Context / Decisions

> Spoiler : ce fichier décrit le secret. Ticket, PR et commits restent vagues (« Lettres du second secret »).

- Blocked by #119 (piste qui débloque la saison 2) pour le déblocage seulement. Ici : le texte, ses choix, ses illustrations, son intégration.
- **Brief de l'utilisateur·rice (16/11, section 6)** : saison 2 « Le Paradoxe du Magicien de poche », sous-titre « Le monde est plus grand à l'intérieur ». Science-fantasy, aventure dimensionnelle, mystère cosmique, humour étrange. Un vieux magicien (distinct de l'Arcano-Facteur) transporte un royaume entier dans sa poche ; le royaume grandit et quelque chose frappe de l'intérieur. 21 Arcanes, une aventure autonome chacune, une anomalie révélée peu à peu. Retournement : le royaume est dans la carte du Mat ; c'est le monde qui a inventé le magicien pour se déplacer ; le joueur a ouvert une fenêtre entre deux réalités. Fin A « Le Dépliage » / Fin B « La Miniature ». Illustrations : perspectives impossibles, bocaux, portes, cartes, mondes miniatures.
- **Grill du 2026-12-15** (toutes les recommandations validées) :
  1. **Lien saison 1** : le royaume est dans la carte sans numéro de la fin de saison 1. L'introduction de l'Arcano-Facteur change d'une phrase selon la Fin A / B de la saison 1, et d'une autre selon carte gardée / reposée. Le reste de la saison est identique pour tous.
  2. **Auteurs** : chaque Arcane est écrite par un habitant du royaume, voix propre. Le magicien n'écrit jamais ; on le voit à travers eux jusqu'au retournement.
  3. **Liste des Arcanes** : seuls n° 1 (Bateleur, fabricant de petits mondes) et n° 21 (Monde, le contenant et le contenu) sont imposés. Claude propose les 19 autres à l'étape 2.
  4. **Magicien** : sans nom. « le Magicien » ou « le Vieux ».
  5. **Axe des choix** : déplier / contenir (ouvrir, agrandir, laisser sortir ↔ garder petit, protéger, refermer). Fin A « Le Dépliage » : le royaume sort de la carte et devient un vrai monde à côté du nôtre, la fenêtre reste ouverte, le magicien s'efface. Fin B « La Miniature » : le royaume reste petit, la fenêtre devient hublot, le magicien continue ses voyages. Aucune n'est la bonne.
  6. **Rôle du joueur** : la fenêtre s'est ouverte quand le joueur a répondu à la première lettre de la saison 1 (vrai quel que soit le choix sur la carte). Les coups frappés de l'intérieur, c'est le royaume qui frappe à cette fenêtre.
  7. **Livraison** : même facteur du soir, même onglet Arcanes, numéros 1 à 21 avec le titre de la saison, même cadre Nuit étoilée ; seules les illustrations changent.
  8. **Méthode et forme** identiques à #116 : architecture → tableau des 21 Arcanes → écriture par lots (1–7, 8–14, 15–21 + fins) → intégration → tests, chaque étape validée par l'utilisateur·rice. 6 à 10 lignes courtes par Arcane, `tu`, 80 colonnes, [1] / [2] non moraux, une phrase variable dans l'Arcane suivante, variable cachée cumulée, égalité tranchée par le n° 20, réponses dans `Progress` (`#[serde(default)]`), typographie U+202F.
- Hors périmètre : piste et déblocage (#119), saison 1 (#116), Badge.

## Acceptance criteria

- Étapes 1 et 2 (architecture, tableau des 21 Arcanes) validées par l'utilisateur·rice avant l'écriture.
- Saison 2 débloquée → introduction de l'Arcano-Facteur (variantes selon fin et carte de la saison 1), puis Arcanes n° 1 à 21 de la saison 2 dans l'ordre, chacune avec son illustration, sa carte et son choix [1] / [2].
- Arcane sans réponse → la suivante n'arrive pas ; après la réponse → elle arrive au passage suivant.
- Même Arcane répondue [1] puis [2] (deux parties) → une phrase de l'Arcane suivante diffère.
- Deux jeux de réponses → Fin A « Le Dépliage » ou Fin B « La Miniature » au n° 21.
- Chaque Arcane : 6 à 10 lignes hors titre et choix.
- Toutes les Arcanes et les deux fins relues et validées avant la fusion.
- Sauvegarde de saison 1 → se charge, aucune réponse de saison 2 ; réponses de saison 1 intactes.
- Tests unitaires : 21 Arcanes, variantes de l'introduction, variante selon la réponse précédente, fin selon la variable cachée, largeur des lignes.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings -A clippy::double_must_use`, `cargo test --bin weathr` verts.

## Implementation

### Brouillon — Saison 2 « Le Paradoxe du Magicien de poche »

*Le monde est plus grand à l'intérieur*

#### 1. Architecture (à valider)

**Synopsis**
- Un vieux magicien sans nom porte un royaume dans sa poche. Les habitants l'appellent « le Vieux ». Il descend chez eux par une échelle de corde, répare, apporte des souvenirs du dehors, repart.
- Le ciel du royaume est une étoffe violette, la Doublure ; l'horizon est une couture. Quand le Vieux marche, le sol tangue un peu : c'est le temps qu'il fait.
- Depuis quelque temps, le royaume grandit. Chaque nuit, les chemins rallongent, la Couture craque, le Vieux boite sous le poids.
- Et quelque chose frappe. Trois petits coups, chaque soir, qui semblent venir d'au-delà du ciel.
- Depuis le même moment, une lumière rectangulaire aux coins arrondis s'allume le soir dans la Doublure, toujours à la même heure. Les habitants l'appellent la Lune Carrée. Parfois, un œil immense y passe. C'est le joueur.
- Une boîte aux lettres est apparue sous la Lune Carrée. Les habitants y glissent des lettres pour « toi, derrière la Lune Carrée ». L'Arcano-Facteur les livre.
- Chaque habitant raconte un événement du royaume, un détail qui cloche, puis demande l'avis du joueur ([1] / [2]). Les avis cumulés décident de ce que fera le royaume.

**Retournement** (révélations réservées aux n° 18 à 20, indices dès le n° 1)
- Hypothèse des habitants : « quelqu'un, dehors, frappe pour entrer ».
- Vérité 1 (n° 18) : c'est le royaume lui-même qui frappe, pour sortir. « On croyait que quelqu'un frappait pour entrer. C'était nous, qui frappions pour sortir. »
- Vérité 2 (n° 19) : le royaume n'est pas dans une poche, mais dans une carte. Le bord du monde, enfin cartographié, est un rectangle aux coins arrondis. Au dos du ciel, peint à l'envers, un voyageur avec un baluchon et un petit chien. Pas de numéro. C'est le Mat, la carte que le joueur a eue en main à la fin de la saison 1.
- Vérité 3 (n° 20) : c'est le monde qui a inventé le magicien pour se déplacer. Les archives gardent ses brouillons (un Vieux à trois mains, un Vieux trop grand pour passer les portes). Chaque voyage « de son idée » était une idée du royaume.
- Le joueur a ouvert une fenêtre entre deux réalités en répondant à la première lettre de la saison 1. La Lune Carrée, c'est cette fenêtre, vue de l'intérieur. Le joueur n'est pas un élu : la fenêtre s'est ouverte là où quelqu'un a répondu.
- n° 21 : le Monde écrit lui-même. Il est le contenant et le contenu. Il a grandi au point de ne plus tenir dans un magicien ; il demande par où continuer.

**Indices**

| Indice | Arcanes (provisoire, fixé à l'étape 2) |
|---|---|
| Plus grand dedans que dehors (bocal, armoire, maison) | 1, 3, 7, 14 |
| Le royaume grandit : chemins plus longs, Couture qui craque | 2, 5, 10, 16 |
| Trois coups chaque soir, « de dehors » | 1, 6, 9, 12, 15 |
| La Lune Carrée : s'allume le soir, toujours à la même heure | 4, 8, 13, 17 |
| Bord du monde rectangulaire, coins arrondis, rien n'a de numéro | 2, 11, 16 |
| Le Vieux : pas de souvenirs d'avant, ombre qui tombe vers l'intérieur, manteau taillé dans la Doublure, toujours pile la bonne taille | 3, 6, 10, 12, 15 |
| Les idées du Vieux arrivent toujours après un tremblement du sol | 5, 9, 14 |
| Silhouette à l'envers dans le ciel : baluchon, petit chien | 8, 13, 17 |
| Les cartes du royaume se plient toutes seules | 4, 11, 16 |

**Variable cachée**
- Deux compteurs : déplier (D) et contenir (C). Réponses n° 1 à 20 → +1 à D ou C.
- n° 21 : D > C → Fin A, C > D → Fin B. Égalité 10–10 → réponse au n° 20 tranche.
- [1] n'est pas toujours « déplier » : on alterne comme en saison 1.
- Choix du n° 21 hors variable.

**Fin A — « Le Dépliage »**
- Le joueur laisse la fenêtre ouverte ; le royaume se déplie hors de la carte, pli après pli, et devient un vrai monde à côté du nôtre.
- Les habitants découvrent un ciel sans couture. Les distances deviennent normales.
- Le Vieux n'a plus de raison d'exister. Il ne meurt pas : il se plie en quatre, comme une lettre, et c'est la dernière que livre l'Arcano-Facteur.
- Revers : les perspectives impossibles s'arrêtent. Le bocal du Bateleur n'est plus qu'un bocal.

**Fin B — « La Miniature »**
- Le royaume choisit de rester petit. La fenêtre se referme en hublot : on peut regarder, plus passer.
- Les coups s'arrêtent. Le Vieux reprend la carte, la glisse dans sa poche et repart en voyage, avec un monde qui a décidé d'être porté.
- Revers : personne, de ce côté, ne verra jamais le royaume en entier.

**Arcano-Facteur** : introduction en tête du n° 1. Signature en fin de n° 21, rien d'autre.

> Bonsoir. Je croyais ma tournée finie.
> {Fin A} J'ai essayé mon pouvoir d'une porte par nuit sur ta carte. Elle ne s'ouvre pas de ce côté.
> {Fin B} J'étais en voyage, après les seuils. Les seuils, ça vous rattrape.
> {gardée} La carte sans numéro que tu as gardée frappe, la nuit. Trois petits coups.
> {reposée} La carte sans numéro que tu as reposée dans l'herbe est revenue sur ton seuil. Elle frappe, la nuit.
> Et des lettres arrivent d'un endroit que je ne trouve sur aucune carte.
> Vingt et une encore, une par soir, à condition de répondre.
> Je ne lis toujours pas le courrier. Celui-là pèse plus lourd que son enveloppe.
> Avec mes respects, l'Arcano-Facteur.
