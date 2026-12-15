---
issue: 120
status: to-close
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
- **Branchement #119** (PR #238, branche `claude/project-thread-965uwg`) : Progress expose `second_secret_unlocked_on`, `second_secret_unlocked_date()`, `is_second_secret_unlocked()` ; et `arcanes_finished_on` posé par `ArcanePost::finish(today)` à la réponse de la dernière Arcane. ArcanePost multi-saison : garder `arcanes_finished_on` pour la saison 1 (la piste compte 7 jours depuis). Intégration à partir de la sprint une fois #238 fusionnée.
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

- 2026-12-15, après le lot 1 : l'utilisateur·rice ne veut pas se spoiler. Lot 1 validé ; lots 2, 3 et fins écrits sans relecture, à sa demande. Critère « toutes les Arcanes relues avant la fusion » levé par elle. Ne jamais recopier les textes dans le fil.
- Textes définitifs dans `src/story/content/pocket_arcanes.rs` (les brouillons ci-dessous s'arrêtent au lot 1). Options à l'impératif adressé à l'habitant, comme en saison 1 (« Perce le couvercle »).
- Intégration : saison 2 = suite de numéros du même `ArcanePost` (n° 22 à 42, affichés « Arcane de poche n° 1 à 21 »). Voir [[mail]]. Branché sur #238 (#119), fusionnée dans cette branche.
- Ouvert (hérité de #116) : une Arcane fait plus de 40 lignes d'écran avec l'en-tête de saison ; terminal court → bas coupé.
- 2026-12-15, après les tests : passage du mage changé (décision de l'utilisateur·rice) : à partir de 17 h quelle que soit l'Heure du Facteur, livré à la première ouverture du soir ; le mage reste jusqu'à la lecture ou minuit, puis part (soir sans ouverture = pas d'Arcane, l'histoire prend un jour de plus, voulu). « [c] Courrier » clignote en violet quand les Lettres sont lues mais pas l'Arcane. Carte du tarot et carte qui frappe : « Ce soir, à partir de 17 h » / « Dès maintenant » / « Demain soir, à partir de 17 h ».
- Preuve : `cargo fmt -- --check` ok · clippy `-D warnings` 0 · `cargo test --bin weathr` 910/910.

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

#### 2. Tableau des 21 Arcanes (à valider)

D = +1 déplier · C = +1 contenir. Variantes dans l'Arcane suivante, voix de son habitant. Longueurs ajustées à l'étape 3.

**n° 1 · Le Bateleur** — fabricant de petits mondes
- Événement : son nouveau bocal est plus grand dedans que tout l'atelier ; il y est entré chercher son chapeau, ressorti trois heures plus tard.
- Fonction : ouvre la saison, présente le Vieux, la Lune Carrée, la boîte aux lettres.
- Indice : plus grand dedans ; trois coups « de dehors » pendant qu'il écrit.
- Étrange : le couvercle du bocal a des coins arrondis.
- Choix : « Le bocal grandit encore. Je perce le couvercle pour qu'il respire, ou je le visse bien ? » [1] percer → D · [2] visser → C
- Variantes n° 2 : [1] « Le bocal percé du Bateleur souffle un petit vent. Il sent la pluie d'un pays qu'on n'a pas. » · [2] « Le bocal vissé du Bateleur tourne la nuit, comme une toupie. On l'entend d'ici. »
- Illustration : bocal dont la petite maison dépasse du verre sans le casser.

**n° 2 · La Papesse** — archiviste de l'Atlas du royaume
- Événement : l'Atlas doit être refait chaque semaine, les chemins rallongent ; cette nuit, une page s'est ajoutée seule à la fin, blanche, coins arrondis.
- Indice : le royaume grandit ; bord rectangulaire ; rien n'a de numéro (« c'est le Vieux qui coud des numéros sur nos lettres pour qu'elles partent »).
- Étrange : l'Atlas pèse plus lourd chaque matin.
- Choix : « Je retire la page blanche, pour que l'Atlas reste comme avant, ou je l'ajoute ? » [1] retirer → C · [2] ajouter → D
- Variantes n° 3 : [1] « La page blanche, retirée de l'Atlas, est revenue sous ma porte, pliée en quatre. » · [2] « La nouvelle page de l'Atlas porte déjà un chemin. Il mène à ma serre. »
- Illustration : atlas ouvert, une page en trop qui dépasse.

**n° 3 · L'Impératrice** — jardinière du royaume
- Événement : sa courge dépasse la serre sans la casser ; elle pousse « vers l'intérieur ».
- Indice : plus grand dedans ; le Vieux : elle a rapiécé son manteau, même étoffe violette que la Doublure.
- Étrange : les graines germent avant d'être semées.
- Choix : « Ma courge ne tient plus dans la serre. Je démonte la serre, ou je taille la courge ? » [1] démonter → D · [2] tailler → C
- Variantes n° 4 : [1] « Depuis qu'on a démonté la serre, la courge pousse dans la rue. Elle a dépassé ma statue. » · [2] « La courge taillée a repoussé dans la nuit, exactement à la même taille. »
- Illustration : serre en verre, courge plus grosse que la serre.

**n° 4 · L'Empereur** — le Roi des Mesures
- Événement : le mètre officiel est plus long chaque matin ; il prépare un décret « tout reste à sa taille ».
- Indice : la Lune Carrée s'allume toujours à la même heure (il règle l'horloge royale dessus) ; ses cartes se replient seules dans leur étui.
- Étrange : sa couronne lui va toujours, alors que sa tête… non, rien.
- Choix : « Je promulgue le décret, ou je le déchire ? » [1] promulguer → C · [2] déchirer → D
- Variantes n° 5 : [1] « Le décret du Roi est affiché : tout doit rester à sa taille. L'affiche a grandi depuis. » · [2] « Le Roi a déchiré son décret. Chaque morceau fait la taille de l'ancien. »
- Illustration : couronne posée sur une règle graduée sans chiffres.

**n° 5 · Le Pape** — le Crieur des idées du Vieux
- Événement : ce matin, le sol a tremblé ; une heure après, le Vieux a annoncé « j'ai une idée : on part vers la mer ». C'est toujours dans cet ordre.
- Indice : les idées du Vieux suivent un tremblement ; le royaume grandit (la mer est plus loin qu'annoncé).
- Étrange : le Vieux ne se souvient pas de la mer d'avant.
- Choix : « Je crie que le sol a eu l'idée avant lui, ou je me tais ? » [1] crier → D · [2] se taire → C
- Variantes n° 6 : [1] « Le Crieur a crié que le sol avait eu l'idée avant le Vieux. Le Vieux a ri. Le sol, non. » · [2] « Le Crieur n'a rien dit. Il fait la tête depuis, et sa cloche aussi. »
- Illustration : cloche et porte-voix sur un sol fissuré.

**n° 6 · Les Amoureux** — un passeur et une lavandière, de chaque côté d'un pli du pays
- Événement : mariage ; depuis la croissance, le pli entre leurs maisons est devenu un vallon ; les trois coups pendant la cérémonie, tout le monde s'est tourné vers la porte.
- Indice : trois coups ; le Vieux, témoin, a une ombre qui tombe vers l'intérieur.
- Étrange : la bague tient dans les deux mains à la fois.
- Choix : « Nous recousons le pli pour nous rapprocher, ou nous bâtissons un pont sur le vallon ? » [1] recoudre → C · [2] pont → D
- Variantes n° 7 : [1] « Le pli est recousu. Les mariés se font signe d'une fenêtre à l'autre. » · [2] « On a bâti un pont sur le nouveau vallon. Il rallonge un peu chaque nuit. »
- Illustration : deux maisons, un pli cousu entre elles.

**n° 7 · Le Chariot** — le Cocher de la diligence
- Événement : sa tournée prenait un jour, elle en prend trois ; il a coupé par une armoire et ressorti à l'autre bout du royaume.
- Indice : plus grand dedans (l'armoire).
- Étrange : ses chevaux reconnaissent des routes qu'ils n'ont jamais prises.
- Choix : « Je pousse jusqu'au bout de la route pour voir où elle s'arrête, ou je fais demi-tour ? » [1] pousser → D · [2] demi-tour → C
- Variantes n° 8 : [1] « Le Cocher est allé au bout de la route. Il n'est pas encore rentré. Ses chevaux, si. » · [2] « Le Cocher a fait demi-tour. Il dit que la route l'a regardé partir. »
- Illustration : diligence sortant d'une armoire ouverte.

**n° 8 · La Justice** — la Juge du royaume
- Événement : procès de la Lune Carrée, accusée d'espionnage (un œil y passe). « Tu es le principal intéressé ; je te demande quand même. »
- Indice : Lune Carrée à heure fixe ; quand elle s'allume, on devine une silhouette à l'envers sur la Doublure.
- Étrange : la balance penche du côté vide.
- Choix : « Je la condamne à un rideau, ou je l'acquitte ? » [1] rideau → C · [2] acquitter → D
- Variantes n° 9 : [1] « La Lune Carrée a maintenant un rideau. On le voit bouger quand elle s'allume. » · [2] « La Lune Carrée est acquittée. Je lui fais un petit salut, le soir. »
- Illustration : balance sous un rectangle lumineux aux coins arrondis.

**n° 9 · L'Hermite** — gardien de la lanterne, au bord de la Couture
- Événement : il compte les coups, toujours trois, toujours à la même heure ; ce soir, il a répondu. Il a cru que la réponse venait d'en bas. « L'écho, sûrement. »
- Indice : trois coups ; le sol a tremblé avant que le Vieux « ait l'idée » de lui rendre visite.
- Étrange : sa lanterne éclaire mieux quand on la cache.
- Choix : « Je continue de répondre aux coups, ou j'arrête avant que ça devienne une conversation ? » [1] continuer → D · [2] arrêter → C
- Variantes n° 10 : [1] « L'Hermite répond toujours aux coups. Hier, il y en a eu quatre. » · [2] « L'Hermite ne répond plus. Les coups ont frappé plus fort, pour voir. »
- Illustration : lanterne au pied d'une couture en zigzag.

**n° 10 · La Roue de Fortune** — la Meunière
- Événement : le moulin tourne seul, de plus en plus vite, poussé par le vent de la croissance.
- Indice : le royaume grandit ; le Vieux toujours pile la bonne taille : son échelle touche le sol alors que le royaume est plus profond.
- Étrange : la farine retombe en cercle parfait.
- Choix : « Je serre le frein, ou je laisse tourner ? » [1] frein → C · [2] laisser → D
- Variantes n° 11 : [1] « Le moulin est freiné. Le vent qu'il ne prend plus s'est couché dans mes collines. » · [2] « Le moulin tourne si vite qu'on ne voit plus ses ailes. Mes collines ont peur. »
- Illustration : moulin, ailes en spirale.

**n° 11 · La Force** — la Bergère des collines (les collines du royaume sont des bêtes qui dorment)
- Événement : une colline s'est sauvée ; elle l'a suivie jusqu'au bord du monde, qui fait un coin. Arrondi.
- Indice : bord rectangulaire, coin arrondi ; sa carte du coin s'est pliée toute seule dans sa poche.
- Étrange : la colline ronronne.
- Choix : « Je ramène la colline au troupeau, ou je la laisse dans son coin ? » [1] ramener → C · [2] laisser → D
- Variantes n° 12 : [1] « La colline est rentrée au troupeau. Elle a gardé un brin d'herbe du coin. » · [2] « D'ici, je vois la colline dans son coin. Elle dort, la tête contre le bord. »
- Illustration : colline couchée dans un angle arrondi.

**n° 12 · Le Pendu** — l'Acrobate, pendu à la Doublure par un pied
- Événement : monté par l'échelle du Vieux, il s'est accroché au ciel. À l'envers, il voit le royaume autrement : l'ombre du Vieux tombe vers l'intérieur, et les coups ne viennent pas d'en haut.
- Indice : trois coups (direction douteuse) ; ombre du Vieux.
- Étrange : ses poches se vident vers le haut.
- Choix : « Je reste pendu pour voir encore, ou je redescends ? » [1] rester → D · [2] redescendre → C
- Variantes n° 13 : [1] « L'Acrobate est toujours pendu à la Doublure. Il me fait signe, à l'envers. » · [2] « L'Acrobate est redescendu. Il marche encore un peu la tête en bas. »
- Illustration : silhouette suspendue à une étoffe, tête en bas.

**n° 13 · L'Arcane sans nom** — le Plieur (ce qui finit, on le plie et on le range)
- Événement : il devait plier la vieille tour ; elle s'est dépliée toute seule. Plus rien ne veut rester plié.
- Indice : en pliant un grand coupon de Doublure, il a vu, à l'envers, un baluchon peint ; la Lune Carrée s'est allumée à l'heure, comme toujours.
- Étrange : ses plis ont des coins arrondis.
- Choix : « Je laisse la tour dépliée, ou je la replie une dernière fois ? » [1] laisser → D · [2] replier → C
- Variantes n° 14 : [1] « La vieille tour est restée dépliée. Elle a pris un étage cette nuit. » · [2] « La tour est repliée dans un tiroir. Le tiroir ne ferme plus. »
- Illustration : tour à moitié pliée comme une feuille.

**n° 14 · La Tempérance** — la Cuisinière
- Événement : elle a versé une marmite entière dans un dé à coudre ; tout y est entré.
- Indice : plus grand dedans ; la soupe a frémi avant que le Vieux dise « on part ».
- Étrange : le dé est encore tiède le lendemain.
- Choix : « Je sers la soupe dans des dés à coudre pour tout le monde, ou dans les grands bols comme avant ? » [1] dés → C · [2] bols → D
- Variantes n° 15 : [1] « On a mangé la soupe dans des dés à coudre. Personne n'avait plus faim après. » · [2] « Les grands bols sont revenus. Un peu plus grands qu'avant. »
- Illustration : marmite qui se verse dans un dé.

**n° 15 · Le Diable** — le Marchand de place
- Événement : il vend de la place, en boîtes ; il a vendu une poche entière au Vieux, qui n'a pas reconnu la sienne.
- Indice : trois coups dans la boîte vendue ; le Vieux ne sait pas d'où vient son chapeau, ni d'où il vient lui-même.
- Étrange : les boîtes vides sont plus lourdes que les pleines.
- Choix : « Je mets la place en vente libre, ou je la garde en réserve à la cave ? » [1] vente → D · [2] réserve → C
- Variantes n° 16 : [1] « Le Marchand vend de la place au coin des rues. On en a tous pris un peu. » · [2] « Le Marchand garde sa place à la cave. La cave dépasse du jardin. »
- Illustration : boîte entrouverte d'où sort un paysage.

**n° 16 · La Maison Dieu** — l'Architecte de la tour du Ciel
- Événement : sa tour touche enfin la Doublure ; la Couture a craqué, un fil pend. Par la fente, un coin, arrondi.
- Indice : la Couture craque ; bord rectangulaire ; ses plans se replient seuls.
- Étrange : sa tour est plus haute vue d'en haut.
- Choix : « Je recouds la déchirure, ou je l'agrandis pour voir derrière ? » [1] recoudre → C · [2] agrandir → D
- Variantes n° 17 : [1] « La déchirure du ciel est recousue. Il reste un fil qui pend. Les enfants tirent dessus. » · [2] « La déchirure du ciel s'est agrandie. Le soir, il en tombe un peu plus de lumière. »
- Illustration : tour qui perce une étoffe.

**n° 17 · L'Étoile** — la Faiseuse de vœux
- Événement : les enfants font des vœux à la Lune Carrée ; un soir, elle s'est allumée en retard, tout le monde a eu peur.
- Indice : Lune Carrée ; dans sa lumière, la silhouette à l'envers : un baluchon, un petit chien.
- Étrange : un vœu est revenu par la boîte aux lettres, exaucé à l'envers.
- Choix : « Je t'envoie les vœux des enfants, ou je les garde dans la boîte ? » [1] envoyer → D · [2] garder → C
- Variantes n° 18 : [1] « Les vœux des enfants sont partis par la boîte. Ils sont légers, ils voyagent bien. » · [2] « Les vœux sont restés dans la boîte. La nuit, ils chuchotent. »
- Illustration : étoile à quatre branches dans un rectangle.

**n° 18 · La Lune** — la Veilleuse — RÉVÉLATION 1
- Événement : elle a dormi l'oreille contre le sol ; les coups viennent d'en dessous. Le sol lui-même frappe. « On croyait que quelqu'un frappait pour entrer. C'était nous, qui frappions pour sortir. »
- Choix : « Je laisse le royaume croire à un visiteur, ou je lui dis que c'est lui qui frappe ? » [1] laisser croire → C · [2] dire → D
- Variantes n° 19 : [1] « Le royaume croit toujours à un visiteur. La Veilleuse et moi, on sait. » · [2] « Tout le royaume sait que c'est lui qui frappe. Ça s'entend mieux, depuis. »
- Illustration : oreille contre le sol, trois traits d'onde.

**n° 19 · Le Soleil** — l'Allumeur du jour (il soulève l'ourlet du ciel chaque matin) — RÉVÉLATION 2
- Événement : il a fait le tour du bord : un rectangle aux coins arrondis. En contre-jour, au dos du ciel, un voyageur peint à l'envers, baluchon, petit chien. Pas de numéro. « Nous sommes dans une carte. »
- Choix : « Je soulève l'ourlet un peu plus chaque matin, ou je le laisse comme il est ? » [1] soulever → D · [2] laisser → C
- Variantes n° 20 : [1] « L'Allumeur soulève l'ourlet un peu plus chaque matin. Il fait jour plus tôt. » · [2] « L'ourlet est resté à sa place. Le jour entre comme avant, par le bas. »
- Illustration : carte à jouer en perspective impossible, un soleil sur sa tranche.

**n° 20 · Le Jugement** — le Greffier des archives — RÉVÉLATION 3
- Événement : dans les archives, les brouillons du Vieux (un à trois mains, un trop grand pour les portes). Le Vieux les a lus et a hoché la tête : « Je me disais aussi. » C'est le monde qui l'a inventé pour voyager. Le royaume vote demain ; la voix de la fenêtre compte double, c'est le règlement.
- Choix (bris d'égalité) : « Le royaume sort par ta fenêtre, ou reste porté ? » [1] sortir → D · [2] rester → C
- Variantes n° 21 : [1] « Le royaume a voté pour sortir, sur ton avis. » · [2] « Le royaume a voté pour rester porté, sur ton avis. »
- Illustration : trompette et rouleau d'archives, croquis d'un bonhomme à trois mains.

**n° 21 · Le Monde** — le royaume lui-même, le contenant et le contenu
- Fin A « Le Dépliage » : « Tes vingt avis penchent vers le dehors. » Je me déplie, pli après pli ; derrière ton village, une colline de plus. Le Vieux se plie en quatre, comme une lettre : c'est celle-ci. Le bocal du Bateleur n'est plus qu'un bocal.
- Fin B « La Miniature » : « Tes vingt avis penchent vers le dedans. » La fenêtre devient un hublot ; les coups s'arrêtent. Le Vieux remet la carte dans sa poche et repart, avec un monde qui a choisi d'être porté. Personne, de ton côté, ne me verra jamais en entier.
- Signature : « Le Monde, le contenant et le contenu — porté par l'Arcano-Facteur ».
- Question (hors variable) : « Le soir, tu laisses la fenêtre allumée, ou tu tires le rideau ? » [1] « Je la laisse allumée » · [2] « Je tire le rideau ». Une phrase d'adieu par fin et par réponse.
- Illustration : un monde rond dans un rectangle aux coins arrondis, lui-même dans le monde.

#### 3. Écriture — lot 1 (intro, n° 1 à 7, à relire)

Étapes 1 et 2 validées le 2026-12-15. Précision n° 6 : la terre du royaume a des plis, « comme une vieille carte » (dit dans la lettre). Brouillon en espaces ordinaires ; U+202F posées à l'intégration.

**Introduction — l'Arcano-Facteur**
```
Bonsoir. Je croyais ma tournée finie.
{Fin A} J'ai essayé mon pouvoir d'une porte par nuit sur ta carte. Elle ne s'ouvre pas de ce côté.
{Fin B} J'étais en voyage, après les seuils. Les seuils, ça vous rattrape.
{gardée} La carte sans numéro que tu as gardée frappe, la nuit. Trois petits coups.
{reposée} La carte sans numéro que tu as reposée dans l'herbe est revenue sur ton seuil. Elle frappe, la nuit.
Et des lettres arrivent d'un endroit que je ne trouve sur aucune carte.
Vingt et une encore, une par soir, à condition de répondre.
Je ne lis toujours pas le courrier. Celui-là pèse plus lourd que son enveloppe.
Avec mes respects, l'Arcano-Facteur.
```

**n° 1 · Le Bateleur**
```
      .-----.
      |_____|
     /\     |
    /  \    |
   | [] |   |
   |____|___|
```
```
Bonsoir, toi, derrière la Lune Carrée.
Je fabrique des petits mondes en bocal. Un village, un lac, trois nuages, un couvercle.
Hier, mon dernier bocal était plus grand dedans que tout mon atelier.
Je suis entré chercher mon chapeau. Je suis ressorti trois heures plus tard, sans chapeau.
Son couvercle a des coins arrondis. Je ne fais jamais de coins arrondis.
Le Vieux dit que ce n'est rien : tout grandit un peu, en ce moment, même le royaume.
Ce soir encore, trois petits coups, de l'autre côté du ciel. Personne n'ouvre : il n'y a pas de porte.
Sous ta lumière, une boîte aux lettres a poussé. Alors j'écris.
Le Bateleur, fabricant de petits mondes
```
Question : « Le bocal grandit encore. Je perce le couvercle pour qu'il respire, ou je le visse bien ? » [1] Percer le couvercle · [2] Le visser bien

**n° 2 · La Papesse**
```
   _____ _____
  |     |     |__
  | ~~~ | ~~~ |  )
  | ~~~ | ~~~ |  )
  |_____|_____|__)
```
```
Bonsoir. Je tiens l'Atlas du royaume, et l'Atlas ne tient plus.
{[1] Le bocal percé du Bateleur souffle un petit vent. Il sent la pluie d'un pays qu'on n'a pas.}
{[2] Le bocal vissé du Bateleur tourne la nuit, comme une toupie. On l'entend d'ici.}
Chaque semaine, je redessine les chemins : ils rallongent tous un peu.
Cette nuit, une page s'est ajoutée toute seule à la fin. Blanche, avec des coins arrondis.
Ici, rien n'a de numéro. C'est le Vieux qui coud des numéros sur nos lettres, pour qu'elles partent.
L'Atlas pèse plus lourd chaque matin. Je l'ai pesé. Deux fois.
Je garde les secrets du royaume. Celui-là, je ne sais pas où le ranger.
La Papesse, archiviste de l'Atlas
```
Question : « La page blanche : je la retire, pour que l'Atlas reste comme avant, ou je l'ajoute ? » [1] La retirer · [2] L'ajouter

**n° 3 · L'Impératrice**
```
     /\_______/\
    / |   |   | \
   |  (~~~~~~~)  |
   | (  ~~~~~  ) |
   |__(_______)__|
```
```
Bonsoir. Je suis jardinière, et ma courge a un problème de taille.
{[1] La page blanche, retirée de l'Atlas, est revenue sous ma porte, pliée en quatre.}
{[2] La nouvelle page de l'Atlas porte déjà un chemin. Il mène à ma serre.}
Elle dépasse la serre de partout, et la serre n'a pas une fêlure. Elle pousse vers l'intérieur.
Mes graines germent avant que je les sème. Je les trouve dans ma poche, déjà vertes.
Ce matin, j'ai rapiécé le manteau du Vieux. Même violet que le ciel, même trame.
Il m'a dit merci, puis : « C'est drôle, je ne me rappelle pas l'avoir acheté. »
L'Impératrice, jardinière du royaume
```
Question : « Ma courge ne tient plus dans la serre. Je démonte la serre, ou je taille la courge ? » [1] Démonter la serre · [2] Tailler la courge

**n° 4 · L'Empereur**
```
      _/\_/\_/\_
     |  o  o  o |
     |__________|
  |''''|''''|''''|''''|
```
```
Bonsoir. Ici le Roi des Mesures. Je fixe la taille officielle des choses.
{[1] Depuis qu'on a démonté la serre, la courge pousse dans la rue. Elle a dépassé ma statue.}
{[2] La courge taillée a repoussé dans la nuit, exactement à la même taille.}
Le mètre-étalon est plus long chaque matin. Je le mesure avec lui-même : ça ne règle rien.
Mon horloge royale, je la règle sur ta Lune Carrée. Elle s'allume toujours à la même heure.
Mes cartes du royaume se replient seules dans leur étui. J'ai cru à un courant d'air.
Ma couronne me va toujours. Ma tête a grandi, pourtant. Enfin, je crois.
J'ai rédigé un décret : « Tout reste à sa taille. » Il ne manque que mon sceau.
L'Empereur, Roi des Mesures
```
Question : « Je promulgue le décret, ou je le déchire ? » [1] Le promulguer · [2] Le déchirer

**n° 5 · Le Pape**
```
        _|_
       /   \
      /     \
     /_______\
         o
  ___/\___/\/\___
```
```
Bonsoir. Je suis le Crieur. Quand le Vieux a une idée, c'est moi qui l'annonce.
{[1] Le décret du Roi est affiché : tout doit rester à sa taille. L'affiche a grandi depuis.}
{[2] Le Roi a déchiré son décret. Chaque morceau fait la taille de l'ancien.}
Ce matin, le sol a tremblé. Une heure après, le Vieux a dit : « J'ai une idée : on part vers la mer. »
J'ai relu mon cahier. Le sol tremble toujours avant. Jamais après.
Nous sommes partis vers la mer. Elle était plus loin qu'annoncé. Tout est plus loin qu'annoncé.
J'ai demandé au Vieux comment était la mer, avant. Il ne se souvient d'aucun avant.
Ma cloche sonne juste. C'est l'ordre des choses qui sonne faux.
Le Pape, Crieur des idées du Vieux
```
Question : « Je crie partout que le sol a eu l'idée avant lui, ou je me tais ? » [1] Le crier · [2] Me taire

**n° 6 · Les Amoureux**
```
   /\         /\
  /  \       /  \
  |[]|  x x  |[]|
  |__|_/x x\_|__|
```
```
Bonsoir. On t'écrit à deux. On n'est pas d'accord sur la première phrase.
{[1] Le Crieur a crié que le sol avait eu l'idée avant le Vieux. Le Vieux a ri. Le sol, non.}
{[2] Le Crieur n'a rien dit. Il fait la tête depuis, et sa cloche aussi.}
Chez nous, la terre a des plis, comme une vieille carte. On habite chacun d'un côté du même.
Avant, on se passait le sel par-dessus. Depuis que tout grandit, le pli est devenu un vallon.
Hier, c'était notre mariage. Le Vieux était témoin. Son ombre tombait du mauvais côté.
Au moment du oui, trois petits coups. Tout le monde s'est tourné vers la porte. Personne.
La bague tient dans nos deux mains à la fois. On ne cherche plus à comprendre.
Les Amoureux, le passeur et la lavandière
```
Question : « Nous recousons le pli pour nous rapprocher, ou nous bâtissons un pont sur le vallon ? » [1] Recoudre le pli · [2] Bâtir un pont

**n° 7 · Le Chariot**
```
   ________
  |  |  |  |___
  |  | =|==|  _\__
  |  |  |  |_|____|
  |__|__|__| O    O
```
```
Bonsoir. Je conduis la diligence. Ma tournée prenait un jour, elle en prend trois.
{[1] Le pli est recousu. Les mariés se font signe d'une fenêtre à l'autre.}
{[2] On a bâti un pont sur le nouveau vallon. Il rallonge un peu chaque nuit.}
Mardi, j'étais en retard. J'ai coupé par une armoire.
Je suis entré au château. Je suis ressorti à l'autre bout du royaume, poussiéreux, mais à l'heure.
Mes chevaux reconnaissent des routes qu'ils n'ont jamais prises.
Au bout de la grand-route, il y a toujours un peu plus de route. Personne n'est allé voir.
Le Chariot, cocher de la diligence
```
Question : « Je pousse jusqu'au bout de la route pour voir où elle s'arrête, ou je fais demi-tour ? » [1] Aller au bout · [2] Faire demi-tour
