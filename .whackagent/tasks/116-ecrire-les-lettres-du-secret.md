---
issue: 116
status: to-close
wiki: [[mail]]
note: "Découpé de #113 (parapluie « Ajouter un secret »), sprint « Le secret ». Arcanes livrées par l'Arcano-Facteur de #114."
created: 2026-11-16
---

## Context / Decisions

> Spoiler : ce fichier décrit le secret. Ticket, PR et commits restent vagues (« Lettres du secret »).

- Blocked by #114 (livraison, Courrier, numérotation, cadre Nuit étoilée). Ici : le texte, ses choix, ses illustrations.
- **Brief de l'utilisateur·rice (16/11)** : deux saisons cachées. Cette tâche = **saison 1** ; la saison 2 et sa deuxième piste ont leurs tickets.
- **Saison 1 — « Le Syndicat des Dieux au chômage »**, sous-titre « Les divinités ont perdu leur vocation ».
  - Pitch : les dieux ne sont pas morts, plus personne ne leur demande rien (le dieu des moissons est devenu comptable, la déesse des carrefours tient une auberge, le dieu des rêves travaille dans une fabrique de nuages). Ils ont rejoint le Syndicat des Divinités Déclassées, qui enquête sur pourquoi ses membres perdent leur raison d'exister. L'Arcano-Facteur apporte les 21 lettres de l'enquête.
  - **Arcano-Facteur** = ancien dieu des passages, des seuils et des correspondances, presque sans pouvoirs, dernier messager encore officiellement en activité. Narrateur d'introduction seulement : déblocage (scène #117), courte introduction avant l'Arcane n° 1, éventuellement la conclusion. Ancien, fatigué mais curieux, poli à l'ancienne, solennel devant l'absurde, en sait plus qu'il ne dit, ne ment jamais, n'explique jamais tout. Interventions courtes.
  - Arcanes (ordre et inspiration imposés) : 1 Bateleur, dieu des commencements · 2 Papesse, gardienne des secrets divins · 3 Impératrice, déesse de la fertilité des mondes · 4 Empereur, ancien souverain des constellations · 5 Pape, dieu des croyances oubliées · 6 Amoureux, divinité des liens et séparations · 7 Chariot, dieu des voyages célestes · 8 Justice, juge des divinités · 9 Hermite, dernier allumeur d'étoiles · 10 Roue de Fortune, déesse de la chance · 11 Force, gardienne des créatures primordiales · 12 Pendu, dieu qui a refusé de redescendre · 13 Arcane sans nom, ancien dieu des fins · 14 Tempérance, alchimiste des éléments · 15 Diable, dieu des petites tentations · 16 Maison Dieu, architecte des cieux · 17 Étoile, déesse des souhaits · 18 Lune, gardienne des rêves · 19 Soleil, ancien dieu de la lumière · 20 Jugement, responsable des convocations · 21 Monde, dernier dieu encore en fonction.
  - Chaque Arcane : un personnage à voix propre, un problème concret, un **événement** (pas une présentation), un lien discret avec l'intrigue, au moins un détail étrange, une information nouvelle.
  - **Retournement** : les dieux n'ont pas été oubliés, ils ont **accompli leur mission** ; le monde fonctionne sans eux. Le dernier dieu en fonction est celui des passages : il attend quelqu'un à qui transmettre son dernier passage. Révélations majeures réservées aux Arcanes 18 à 20 ; indices dès les premières.
  - **Fin A — La Nouvelle Mythologie** : le joueur rétablit les dieux, le monde retrouve une dimension divine, l'Arcano-Facteur retrouve une part de ses pouvoirs. **Fin B — La Retraite des Dieux** : le joueur accepte leur libération, ils choisissent leur existence, l'Arcano-Facteur garde son balai et devient voyageur. Aucune n'est « la bonne ».
- **Ton** : mystère d'abord, touche de SF absurde et de fantasy cosmique (inspirations d'ambiance seulement, rien de copié) ; humour discret, pince-sans-rire, jamais expliqué ; images poétiques simples ; détails concrets plutôt que grandes explications ; le joueur n'est pas un élu.
- **Forme** : 6 à 10 lignes courtes par Arcane (hors titre et choix), lisibles en 80 colonnes, `tu`, typographie du projet ; pas de jargon SF, ni marque ni personne réelle.
- **Choix** : [1] / [2] sur chaque Arcane, dilemmes non moraux (conserver / transmettre, comprendre / accepter, protéger / libérer, observer / participer, se souvenir / laisser partir). Chaque choix change une phrase de l'Arcane suivante (variante naturelle) et une **variable cachée** cumulée ; la variable choisit la fin à l'Arcane n° 21. Pas de branches. Réponses dans `Progress` (`#[serde(default)]`). L'Arcane suivante n'arrive qu'une fois le choix fait.
- **Illustrations ASCII** compactes par Arcane (saison 1 : symboles divins, astres, couronnes, objets anciens), lisibilité d'abord.
- **Méthode** (validée à chaque étape par l'utilisateur·rice, qui relit tout, fin comprise) :
  1. architecture : synopsis, retournement, indices, deux fins ;
  2. tableau des 21 Arcanes : événement, personnage, fonction, indice, choix, deux variantes de la phrase suivante ;
  3. écriture par lots (1–7, 8–14, 15–21 + fins) ;
  4. intégration dans `src/story/content/` (ex. `arcanes.rs`), sans nouvelle mécanique inutile ;
  5. tests : deux parcours, variantes, fins.
- Hors périmètre : saison 2 et sa piste, piste 1 (#115), scène (#117), Badge.

## Acceptance criteria

- Étapes 1 et 2 (architecture, tableau des 21 Arcanes) validées par l'utilisateur·rice avant l'écriture.
- `weathr --arcane` (secret débloqué), soirs successifs → introduction de l'Arcano-Facteur, puis Arcanes n° 1 à 21 dans l'ordre, chacune avec son illustration, sa carte et son choix [1] / [2].
- Arcane sans réponse → la suivante n'arrive pas ; après la réponse → elle arrive au passage suivant.
- Même Arcane répondue [1] puis [2] (deux parties) → une phrase de l'Arcane suivante diffère.
- Deux jeux de réponses → Fin A « La Nouvelle Mythologie » ou Fin B « La Retraite des Dieux » à l'Arcane n° 21.
- Chaque Arcane : 6 à 10 lignes hors titre et choix, aucune ligne au-delà de 80 colonnes.
- Toutes les Arcanes et les deux fins relues et validées avant la fusion.
- Ancienne sauvegarde → se charge, aucune réponse d'Arcane.
- Tests unitaires : 21 Arcanes, variante selon la réponse précédente, fin selon la variable cachée, largeur des lignes.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings -A clippy::double_must_use`, `cargo test --bin weathr` verts.

## Implementation

Étapes 1 et 2 validées par l'utilisateur·rice le 2026-12-14, avec les 6 recommandations des points ouverts. Étape 3 : écriture par lots (1–7, 8–14, 15–21 + fins), chaque lot relu.

- Typographie : `\u{202F}` avant : ; ? ! et dans « », comme `secret_trail.rs`, posées à l'étape 3. Brouillon en espaces ordinaires.
- 40 phrases de variante mesurées : ≤ 78 colonnes, aucune ponctuation double.
- [1] ≠ toujours « rétablir » : [1] = libérer aux n° 3, 6, 8, 11, 14, 16, 18.
- « 22 cartes » s'appuie sur la rumeur existante `ARCANE_RUMORS` (21 Arcanes + le Mat).
- Lot 1 relu le 2026-12-14 : « pli » → « enveloppe » partout ; variantes au-delà de 80 colonnes acceptées par l'utilisateur·rice (n° 2 après [2] : 99, n° 3 après [2] : 83). Étape 4 : vérifier que le cadre Nuit étoilée renvoie ces lignes à la ligne.
- Lot 2 relu le 2026-12-14, écarts au tableau acceptés : n° 13 manche nu (paille prêtée au facteur, « Il n'a jamais fini. ») ; n° 14 « Vingt dernières demandes », 21e ligne vide ; n° 10 dernière demande la veille de chaque démission ; n° 12 devise lue à l'envers = image.
- Lot 3 relu le 2026-12-14 : pont vote/fin au n° 21 gardé ; n° 16 [2] « Je l'ai punaisé au mur » ; question n° 21 à 85 colonnes gardée ; Fin B « Le Pendu viendra un jeudi. » (vrai quel que soit le choix au n° 12). Étape 3 terminée.
- Étapes 4-5 faites le 2026-12-14. Passe de lisibilité (limite source 100 colonnes) relue et validée ; écran : cadre Nuit étoilée = 59 colonnes, `wrap()` renvoie à la ligne, U+202F jamais coupé.
- Fichiers : `src/story/content/arcanes.rs` (21 `Card`, intro, variantes, questions, options, `Lean::{Restore, Release}`, `Ending::{NewMythology, GodsRetirement}`, `ending()`), `src/story/arcane.rs` (`answers`, `answer(number, option)`, `delivers_on` attend la réponse), `src/progress.rs` (`arcane_answers`, `#[serde(default)]`), `src/app.rs` (touches 1/2 sur `Overlay::Arcane`), `src/story/content/mod.rs` (test du titre).
- Réponses lues par le contenu via `ReadContext.progress.arcane_answers()`. Égalité sans réponse au n° 20 → Fin B (impossible en jeu). `--arcane` (n° 0) accepte 1/2 en mémoire, jamais sauvé.
- Ajouts de sens validés : trésorier présenté au n° 4 (« l'ancien dieu des moissons ») ; nappe du n° 6 « toute déchirée ».
- Ouvert : une Arcane fait 33 à 41 lignes d'écran, sans défilement. Terminal < ~43 lignes → question et [1]/[2] coupés. À voir dans weathr-test ; défilement ↑/↓ comme les Nouveautés si besoin.
- Preuve : `cargo fmt -- --check` ok · clippy `-D warnings` 0 · `cargo build` ok · `cargo test --bin weathr` 404/404. Goldens inchangés.

### Brouillon — Saison 1 « Le Syndicat des Dieux au chômage »

*Les divinités ont perdu leur vocation*

#### 1. Architecture

**Synopsis**
- Les dieux ne sont pas morts : plus personne ne leur demande rien.
- Ils ont pris des métiers ordinaires et fondé le Syndicat des Divinités Déclassées.
- Le Syndicat se réunit le jeudi à l'Auberge des Quatre Chemins, tenue par l'ancienne déesse des carrefours.
- L'ancien dieu des moissons, devenu comptable, est le trésorier : il tient le registre des demandes.
- Le Syndicat enquête : pourquoi ses membres ont-ils perdu leur raison d'exister ?
- Son règlement exige un témoin extérieur, sans préciser lequel : celui ou celle qui a ramassé la carte.
- Chaque soir, un dieu écrit au témoin : un événement, un détail qui cloche, puis il demande son avis ([1] / [2]).
- Les avis, cumulés, décident de ce que fera le Syndicat à la fin.

**Retournement**
- Hypothèse de départ, jamais mise en doute avant le n° 12 : « on nous a oubliés ».
- Vérité : les dieux ont accompli leur mission ; le monde tourne seul parce qu'ils l'ont bien fait.
- Mise en place : chaque dieu constate qu'une chose qu'il faisait marche sans lui, et le vit comme un affront.
- Motif récurrent : « je l'ai trop bien fait », dit comme une plainte.
- Objet clé : 21 enveloppes scellées (ordres de mission), sceau = cercle fermé, lu « zéro » par le Syndicat.
- Règle des enveloppes : une enveloppe ne s'ouvre que « quand c'est fini ». 20 enveloppes froides, 1 tiède.
- n° 18 Lune : premier rêve commun des dieux = un monde qui se réveille sans eux. C'était leur but.
- n° 19 Soleil : première enveloppe ouverte, « Éclaire-les jusqu'à ce qu'ils aient leurs lampes. Ensuite, repose-toi. » Cercle = « accompli ».
- n° 20 Jugement : appel final, 20 dieux « mission accomplie », un seul « en fonction » : le dieu des passages, qui distribue ce courrier. Il attend quelqu'un à qui remettre son dernier passage : l'enveloppe tiède.

**Indices**

| Indice | Arcanes |
|---|---|
| « Trop bien fait » : la chose marche sans le dieu | 1, 3, 4, 9, 11 |
| Cercle fermé (sceau, constellation, roue, couronne) | 2, 4, 10, 16, 21 |
| Enveloppes scellées, « quand c'est fini », enveloppe tiède | 2, 8, 16, 19 |
| Registre : « en attente » vide, « exaucées » pleine, jamais lue | 5, 10, 14, 15 |
| Gestes qui survivent sans les dieux | 5, 6, 17 |
| Facteur du soir jamais démissionnaire, « encore un passage » | 7, 9, 11, 13, 17 |
| Porte, seuil, carrefour sans nom | 6, 16, 17, 18 |
| Lecture à l'envers : « on n'a plus rien à nous demander » | 12 |
| « Ce n'est pas une fin » | 13 |
| 22e carte sans numéro, chez le témoin | 12, 20, 21 |

**Variable cachée**
- Deux compteurs : rétablir (R) et libérer (L). Réponses n° 1 à 20 → +1 à R ou L.
- Arcane n° 21 : R > L → Fin A, L > R → Fin B. Égalité 10–10 → réponse au n° 20 tranche.
- Choix du n° 21 hors variable.

**Fin A — « La Nouvelle Mythologie »**
- Le témoin renvoie le dernier passage vers le haut, la porte des dieux se rouvre.
- Dieux « à mi-temps » : une étoile allumée à la main, une chance qui tombe juste, un rêve signé.
- L'Arcano-Facteur retrouve une part de ses pouvoirs : ouvrir n'importe quelle porte, une fois par nuit.
- Revers : « Demandes reçues ce matin : trois. Ça recommence. »

**Fin B — « La Retraite des Dieux »**
- Le témoin garde le dernier passage, la porte s'ouvre vers le dehors.
- Les dieux choisissent leur existence : le comptable reste comptable (« il aime les colonnes »), l'auberge reste ouverte.
- L'Arcano-Facteur garde son balai, rend son titre, part en voyageur.
- Revers : plus personne n'allume d'étoile à la main ; le ciel est un peu plus ordinaire.

**Arcano-Facteur** : introduction en tête du n° 1, conclusion = n° 21.

> Bonsoir. Pardonne l'heure : le soir est la seule tournée qu'on m'a laissée.
> Je porte le courrier d'un Syndicat un peu particulier. Son règlement exige
> un témoin extérieur ; il ne précise pas lequel. Tu as ramassé la carte.
> Vingt et une lettres, une par soir, à condition de répondre.
> Je ne lis jamais le courrier. Je sais seulement ce qu'il pèse.
> Avec mes respects, l'Arcano-Facteur.

#### 2. Tableau des 21 Arcanes

R = +1 rétablir · L = +1 libérer. Variantes dans l'Arcane suivante, voix de son dieu.

**n° 1 · Le Bateleur** — dieu des commencements
- Aujourd'hui : étal « Tout pour bien commencer » au marché ; personne n'achète.
- Événement : il veut lancer le lever du soleil à la main ; le soleil se lève sans lui, 4 min en avance.
- Fonction : ouvre l'enquête, membre n° 1 du Syndicat.
- Indice : inventaire « commencements en stock : aucun » ; il croit à un vol, tout a servi.
- Étrange : sa pièce retombe toujours sur la tranche.
- Info : le Syndicat existe et cherche un témoin.
- Choix : « Il me reste une clé de départ. Je la garde, ou je la laisse sur l'étal ? » [1] garder → R · [2] laisser → L
- Variantes n° 2 : [1] « Le Bateleur garde sa clé dans sa manche. Il dit que c'est sur ton avis. » · [2] « La clé du Bateleur a disparu de l'étal. Un enfant l'a récupérée. Il l'essaie sur toutes les portes. »
- Illustration : clé ancienne à anneau entre deux petites étoiles.

**n° 2 · La Papesse** — gardienne des secrets divins
- Aujourd'hui : vestiaire de la bibliothèque.
- Événement : inventaire de la voûte, 21 enveloppes scellées d'un cercle, lu « zéro ».
- Fonction : installe les enveloppes. Indice : « ne s'ouvre que quand c'est fini ».
- Étrange : une enveloppe est tiède. Info : un ordre de mission par dieu.
- Choix : « L'enveloppe tiède : je la garde contre moi, ou je la range avec les autres ? » [1] garder → R · [2] ranger → L
- Variantes n° 3 : [1] « La Papesse garde l'enveloppe tiède contre elle. Elle dit que tu l'as voulu. » · [2] « La Papesse a rangé l'enveloppe tiède avec les autres. Elle chauffe toute l'étagère. »
- Illustration : enveloppe scellée d'un cercle sous une tiare.

**n° 3 · L'Impératrice** — déesse de la fertilité des mondes
- Aujourd'hui : graines au poids au marché couvert.
- Événement : un monde semé dans un pot germe avant l'arrosage et refuse son eau.
- Fonction : premier « ça pousse sans moi ». Indice : « Je les ai trop bien semés. »
- Étrange : la pousse porte une lune minuscule. Info : réunion le jeudi à l'Auberge des Quatre Chemins.
- Choix : « Je la plante dehors, ou je la rempote dans plus grand ? » [1] dehors → L · [2] rempoter → R
- Variantes n° 4 : [1] « La plante de l'Impératrice pousse dehors, près du fossé. Elle ne demande rien. » · [2] « Le pot de l'Impératrice trône à l'auberge. Sa petite lune fait de l'ombre. »
- Illustration : pot, tige, petite lune au bout.

**n° 4 · L'Empereur** — ancien souverain des constellations
- Aujourd'hui : gardien de nuit d'un parking, compte les voitures comme des étoiles.
- Événement : du toit, vérifie le ciel toute la nuit ; rien n'a bougé depuis son départ, ça le vexe.
- Fonction : l'ordre tient sans souverain. Indice : « Je les ai trop bien attachées. » + constellation neuve en cercle.
- Étrange : sa couronne est une casquette de gardien. Info : chaque dieu a démissionné le lendemain de sa « dernière demande ».
- Choix : « Ce soir, je redonne un ordre au ciel, ou je le regarde sans rien dire ? » [1] ordre → R · [2] regarder → L
- Variantes n° 5 : [1] « L'Empereur a crié un ordre au ciel. Une étoile a cligné, par politesse. » · [2] « L'Empereur a regardé le ciel sans un mot. Il dit que c'était reposant. »
- Illustration : couronne à cinq pointes, petit cercle d'étoiles au-dessus.

**n° 5 · Le Pape** — dieu des croyances oubliées
- Aujourd'hui : objets trouvés de la gare.
- Événement : catalogue des rites trouvés (toucher du bois, vœu sur un cil), « toujours en service, propriétaire inconnu ».
- Fonction : les gestes survivent. Indice : « Ils n'ont pas oublié les gestes. Ils ont oublié de nous les rendre. »
- Étrange : un parapluie qui ne s'ouvre qu'à l'intérieur. Info : registre, colonne « en attente » vide, l'autre jamais lue.
- Choix : « Je réclame ces gestes au nom du Syndicat, ou je les laisse à leurs propriétaires ? » [1] réclamer → R · [2] laisser → L
- Variantes n° 6 : [1] « Le Pape a réclamé ses gestes. Personne n'a compris, mais on a touché du bois. » · [2] « Le Pape a laissé les gestes à leurs propriétaires. Ils leur vont bien. »
- Illustration : clé croisée avec un parapluie, triple couronne.

**n° 6 · L'Amoureux** — divinité des liens et des séparations
- Aujourd'hui : rubans au mètre dans une mercerie.
- Événement : à l'auberge, deux inconnus se rencontrent et se quittent bons amis ; fil et ciseaux inutiles.
- Fonction : les liens se font seuls ; rencontre de la patronne.
- Indice : carrefour sans nom sur la carte de la déesse des carrefours, « un passage ».
- Étrange : ses ciseaux ne coupent que les ombres. Info : l'auberge garde la plus vieille nappe du Syndicat.
- Choix : « La vieille nappe du Syndicat : j'en fais des rubans pour tout le monde, ou je la recouds ? » [1] rubans → L · [2] recoudre → R
- Variantes n° 7 : [1] « La vieille nappe est partie en rubans. J'en ai noué un à mon rétroviseur. » · [2] « La nappe du Syndicat est recousue. Les taches d'ambroisie sont d'origine. »
- Illustration : deux anneaux noués d'un fil, ciseaux ouverts.

**n° 7 · Le Chariot** — dieu des voyages célestes
- Aujourd'hui : chauffeur de la navette de l'observatoire.
- Événement : veut ramener une comète égarée, elle connaissait la route ; double le facteur du soir, qui refuse encore d'être conduit.
- Fonction : premier portrait indirect de l'Arcano-Facteur. Indice : « Il dit qu'il a encore un passage à faire. »
- Étrange : ses deux chevaux sont devenus ses deux phares, l'un éclaire de moins en moins.
- Info : le facteur n'est pas au Syndicat, il n'a jamais démissionné.
- Choix : « Je lui propose encore de le conduire, ou je le laisse voler seul ? » [1] proposer → R · [2] laisser → L
- Variantes n° 8 : [1] « Le Chariot a encore proposé de conduire le facteur. Refus poli, consigné. » · [2] « Le Chariot laisse le facteur voler seul. Il le suit des phares, de loin. »
- Illustration : char de face, deux phares ronds, comète au-dessus.

**n° 8 · La Justice** — juge des divinités
- Aujourd'hui : juge des concours de confitures.
- Événement : audience « Syndicat contre Oubli », accusé absent faute d'adresse ; ordonne l'ouverture des enveloppes, la Papesse refuse.
- Fonction : cadre l'ouverture des enveloppes (n° 18–20). Indice : « Une enveloppe ne s'ouvre que quand c'est fini. Donc ce n'est pas fini. Mais pour qui ? »
- Étrange : sa balance reste d'équerre, même vide. Info : 20 enveloppes froides, 1 tiède.
- Choix : « Je classe l'affaire faute de coupable, ou je condamne l'Oubli par défaut ? » [1] classer → L · [2] condamner → R
- Variantes n° 9 : [1] « L'affaire de l'Oubli est classée. La Justice est retournée à ses confitures. » · [2] « L'Oubli a été condamné par défaut. Personne ne sait où envoyer l'amende. »
- Illustration : balance à plateaux égaux, pot de confiture sur l'un.

**n° 9 · L'Hermite** — dernier allumeur d'étoiles
- Aujourd'hui : tournée des réverbères d'une ville automatique ; chaque lampe s'allume juste avant lui.
- Événement : monte allumer la dernière étoile à la main, déjà allumée : « elle avait appris ».
- Fonction : milieu de l'enquête, tout a été transmis.
- Indice : carnet, chaque ligne finit par « n'a plus besoin de moi », lu comme une insulte.
- Étrange : une étoile se promène la nuit avec un balai. Info : il a connu le facteur « quand il avait encore un titre ».
- Choix : « Je garde ma lanterne allumée, ou je la souffle pour regarder ? » [1] allumée → R · [2] souffler → L
- Variantes n° 10 : [1] « L'Hermite garde sa lanterne allumée. On la voit du haut de ma roue. » · [2] « L'Hermite a soufflé sa lanterne. Il dit qu'on voit mieux les autres. »
- Illustration : lanterne au bout d'un bâton, étoile dedans.

**n° 10 · La Roue de Fortune** — déesse de la chance
- Aujourd'hui : grande roue de la fête foraine.
- Événement : la roue s'arrête, toutes les nacelles en haut ; pas en panne, elle a fini son tour.
- Fonction : « fini » ≠ « cassé », le Syndicat en rit. Indice : cercle = tour accompli.
- Étrange : chaque ticket gagne le même lot, un ticket. Info : chaque dernière demande tombe le jour d'une démission.
- Choix : « Je relance la roue, ou je la laisse arrêtée là-haut ? » [1] relancer → R · [2] laisser → L
- Variantes n° 11 : [1] « La grande roue tourne de nouveau. Mes bêtes la regardent sans comprendre. » · [2] « La grande roue est arrêtée en haut. Mes bêtes y dorment, c'est plus calme. »
- Illustration : roue à huit rayons, nacelles toutes en haut.

**n° 11 · La Force** — gardienne des créatures primordiales
- Aujourd'hui : un deux-pièces avec le premier vent, le premier orage, un dragon de la taille d'un chat.
- Événement : l'orage sort seul, fait son travail, rentre sécher.
- Fonction : le monde n'a plus besoin de laisse. Indice : ses bêtes suivent le balai du facteur chaque nuit.
- Étrange : le dragon ne mange que des tartines brûlées. Info : le facteur s'arrête à chaque seuil, comme pour compter.
- Choix : « Je laisse la porte ouverte, ou je leur remets leur collier ? » [1] ouverte → L · [2] collier → R
- Variantes n° 12 : [1] « La porte de la Force est restée ouverte. Un petit dragon dort sur ma branche. » · [2] « Les bêtes de la Force ont repris leur collier. D'ici, je vois leurs laisses. »
- Illustration : tête de lion stylisée sous un huit couché.

**n° 12 · Le Pendu** — dieu qui a refusé de redescendre
- Aujourd'hui : pendu par un pied à une branche depuis la dissolution, écrit à l'envers.
- Événement : relit la devise « On ne nous demande plus rien » à l'envers : « On n'a plus rien à nous demander ».
- Fonction : premier énoncé du retournement, pris pour une lubie.
- Indice : phrase retournée + « il manque la carte sans numéro, elle est chez toi ».
- Étrange : une ligne tête en bas (point ouvert 5). Info : seul à n'avoir jamais signé de démission.
- Choix : « Je reste ici, ou je redescends ? » [1] rester → R · [2] redescendre → L
- Variantes n° 13 : [1] « Le Pendu est toujours sur sa branche. On passe à côté, par respect. » · [2] « Le Pendu est redescendu. Il marche un peu de travers, ça lui passera. »
- Illustration : branche en T, silhouette tête en bas, mains dans le dos.

**n° 13 · L'Arcane sans nom** — ancien dieu des fins
- Aujourd'hui : au marché, dit « on ferme » et baisse les rideaux.
- Événement : seul calme à l'assemblée : « Ceci n'est pas une fin. Je m'y connais. »
- Fonction : fin ≠ achèvement. Indice : « Ce que vous avez là sent le travail rendu. »
- Étrange : sa faux n'est plus qu'un manche ; la lame, devenue paille de balai, prêtée au facteur « pour qu'il finisse sa tournée ».
- Info : le balai du facteur vient du dieu des fins.
- Choix : « Le vieux manche : je le garde en souvenir, ou il chauffe l'auberge ? » [1] garder → R · [2] brûler → L
- Variantes n° 14 : [1] « Le vieux manche est accroché au-dessus de mon comptoir. Personne n'y touche. » · [2] « Le vieux manche a chauffé l'auberge hier. Il a brûlé bleu, puis plus rien. »
- Illustration : manche nu sans lame contre un sablier.

**n° 14 · La Tempérance** — alchimiste des éléments
- Aujourd'hui : serveuse au comptoir de l'auberge.
- Événement : plomb en or pour la caisse du Syndicat ; obtient « du plomb, mais content ».
- Fonction : rien perdu, tout passé ailleurs.
- Indice : deux cruches, vide / pleine ; le trésorier lit enfin « exaucées » : 21 dernières demandes, toutes exaucées.
- Étrange : elle verse d'une cruche à l'autre sans que l'eau touche l'air. Info : les demandes ont été satisfaites.
- Choix : « Je laisse l'eau dans la nouvelle cruche, ou je reverse tout dans la vieille ? » [1] laisser → L · [2] reverser → R
- Variantes n° 15 : [1] « L'eau est restée dans la nouvelle cruche. Pas une goutte renversée. » · [2] « La Tempérance a tout reversé dans la vieille cruche. Ça a débordé un peu. »
- Illustration : deux cruches inclinées, filet d'eau suspendu.

**n° 15 · Le Diable** — dieu des petites tentations
- Aujourd'hui : vend « la dernière part » dans une pâtisserie.
- Événement : propose de fausses demandes pour se redonner du travail ; l'assemblée est tentée.
- Fonction : Fin A au rabais, pose le dilemme. Indice : fausses demandes revenues tamponnées du cercle, « déjà exaucée ».
- Étrange : chaîne en trombones. Info : il préfère être demandé plutôt qu'utile.
- Choix : « Tu signes ma demande, ou tu en fais un avion ? » [1] signer → R · [2] avion → L
- Variantes n° 16 : [1] « Ta signature est sur la fausse demande. Elle tenait mieux que mes murs. » · [2] « Ton avion de papier s'est posé sur mon chantier. Je l'ai gardé pour l'épure. »
- Illustration : petites cornes au-dessus d'une part de gâteau, chaîne de trombones.

**n° 16 · La Maison Dieu** — architecte des cieux
- Aujourd'hui : chef de chantier, répare des toits.
- Événement : foudre venue d'en bas, voûte fendue ; sceau des 20 enveloppes froides fendu : prêts.
- Fonction : déclenche les révélations. Indice : « J'avais prévu la fissure. Elle ne s'ouvre que quand tout est livré. »
- Étrange : l'éclair monte. Info : l'enveloppe tiède n'a pas de nom, juste le dessin d'une porte.
- Choix : « Je laisse la fissure ouverte, ou je répare la voûte ? » [1] ouverte → L · [2] réparer → R
- Variantes n° 17 : [1] « Par la fissure de la voûte, on voit une étoile. La mienne, je crois. » · [2] « La voûte est réparée. La fissure revient chaque nuit, un peu plus fine. »
- Illustration : tour fendue par un éclair qui monte, couronne qui saute.

**n° 17 · L'Étoile** — déesse des souhaits
- Aujourd'hui : trieuse des vœux sans adresse, au fond d'un bureau de poste.
- Événement : vœux de la nuit adressés à personne, chacun exaucé au matin par qui l'a fait.
- Fonction : les gestes suffisent, dernier calme. Indice : le facteur s'arrête à chaque seuil : « Il en reste une ».
- Étrange : sa cruche verse de la lumière prise pour des veilleuses. Info : c'est le facteur qui apporte les vœux.
- Choix : « Et toi ? Tu fais un vœu, ou tu gardes ta pièce ? » [1] vœu → R · [2] garder → L
- Variantes n° 18 : [1] « Ton vœu est arrivé chez moi cette nuit. Je ne l'ai pas lu, c'est la règle. » · [2] « Tu as gardé ta pièce. Elle brille dans tes rêves, je l'ai vue passer. »
- Illustration : étoile à huit branches au-dessus d'une cruche qui verse.

**n° 18 · La Lune** — gardienne des rêves (révélation 1)
- Aujourd'hui : équipe de nuit à la fabrique de nuages.
- Événement : premier rêve commun des dieux : un monde qui se réveille sans eux et fait son petit-déjeuner.
- Fonction : leur but était de devenir inutiles. Indice : dernière image, une porte, un balai appuyé contre.
- Étrange : nuages déjà en forme de moutons. Info : le rêve est signé du cercle.
- Choix : « Je lâche ce rêve dans les nuages de demain, ou je le range aux archives ? » [1] lâcher → L · [2] ranger → R
- Variantes n° 19 : [1] « Les nuages de ce matin avaient une drôle de forme. Celle d'un rêve, à peu près. » · [2] « Le vieux rêve est rangé aux archives. Je l'ai relu sous la lampe, à l'ancienne. »
- Illustration : croissant de lune sur un nuage, deux tours dessous.

**n° 19 · Le Soleil** — ancien dieu de la lumière (révélation 2)
- Aujourd'hui : projectionniste d'un petit cinéma.
- Événement : ouvre son enveloppe le premier : « Éclaire-les jusqu'à ce qu'ils aient leurs lampes. Ensuite, repose-toi. » Les autres enveloppes : même forme.
- Fonction : mission accomplie, pas d'oubli. Indice résolu : cercle = « accompli ».
- Étrange : son enveloppe est de sa propre main. Info : l'enveloppe tiède dit « Dernier passage — à remettre ».
- Choix : « Je rallume le projecteur pour eux, ou j'éteins et je prends ma journée ? » [1] rallumer → R · [2] journée → L
- Variantes n° 20 : [1] « Le Soleil a rallumé son projecteur. Ma convocation s'est lue sans lampe. » · [2] « Le Soleil a pris sa journée. J'ai lu ma convocation à la bougie. »
- Illustration : soleil rond à rayons droits, bobine de film.

**n° 20 · Le Jugement** — responsable des convocations (révélation 3)
- Aujourd'hui : annonce les trains en gare.
- Événement : appel final, 20 « mission accomplie », un seul « en fonction » : le dieu des passages, qui distribue ce courrier.
- Fonction : révèle l'Arcano-Facteur et ce qu'il attend ; le règlement dit « le témoin ».
- Indice résolu : 22 cartes, la 22e sans numéro, celle de qui passe.
- Pas d'élu : « Ç'aurait pu être n'importe qui. C'est tombé sur toi, ce qui n'est pas pareil. »
- Étrange : son clairon ne sonne que les noms.
- Choix (avis final, départage l'égalité) : « Le Syndicat reprend du service, ou signe sa retraite ? » [1] reprendre → R · [2] retraite → L
- Variantes n° 21 : [1] « Le Syndicat a voté la reprise, sur ton avis. Le café était froid. » · [2] « Le Syndicat a signé sa retraite, sur ton avis. Personne n'a pleuré. Presque. »
- Illustration : clairon avec bannière, enveloppes ouvertes dessous.

**n° 21 · Le Monde** — dernier dieu en fonction : l'Arcano-Facteur
- Raccord : au n° 20, seul le dieu des passages reste « en fonction » ; le Monde, c'est lui.
- Carte : couronne = cercle des enveloppes refermé ; la silhouette au centre se tient sur le seuil.
- Conclusion : sa seule lettre après l'introduction, la première signée de son ancien titre.
- Événement : remet son dernier passage au témoin, poli, solennel, n'explique pas tout.
- Corps : Fin A ou Fin B selon la variable, une phrase selon la réponse au n° 20.
- Choix (hors variable) : « La carte sans numéro : tu la gardes, ou tu la reposes dans l'herbe pour qui passera ? » [1] garder · [2] reposer
- Effet : une phrase d'adieu sous l'Arcane après la réponse (point ouvert 2).
- Illustration : couronne de feuilles ovale, porte au centre, balai appuyé contre.

### Points ouverts (recommandation en premier)

1. Monde = Arcano-Facteur : oui, n° 21 = sa conclusion. Alt : dieu du Monde distinct, double emploi.
2. Choix du n° 21 sans Arcane suivante : phrase d'adieu sous l'Arcane après réponse. Alt : pas de choix, contraire au critère.
3. Introduction : en tête de l'Arcane n° 1, ligne vide, hors des 6 à 10 lignes. Alt : livraison à part, mécanique en plus.
4. Égalité 10–10 : la réponse au n° 20 tranche. Alt : Fin B par défaut.
5. Ligne tête en bas du Pendu : remplacée par une phrase disant qu'il écrit à l'envers. Alt : rendu spécial.
6. Figures du pitch : comptable (trésorier) et déesse des carrefours (patronne) récurrents sans Arcane ; dieu des rêves → la Lune (n° 18), au féminin.

### Lot 1 — introduction et Arcanes n° 1 à 7 (brouillon, à relire)

`{VARIANTE}` = phrase qui dépend de la réponse à l'Arcane précédente. (R) = rétablir, (L) = libérer.

#### Introduction (en tête du n° 1)

```
Bonsoir. Pardonne l'heure : le soir est la seule tournée qu'on m'a laissée.
Je porte le courrier d'un Syndicat un peu particulier. Son règlement exige
un témoin extérieur ; il ne précise pas lequel. Tu as ramassé la carte.
Vingt et une lettres, une par soir, à condition de répondre.
Je ne lis jamais le courrier. Je sais seulement ce qu'il pèse.
Avec mes respects, l'Arcano-Facteur.
```

#### Arcane n° 1 · Le Bateleur

```
 *                       *
      .--.
     / .. \_______________
     \ '' /     |_|  |_|
      '--'
 *                       *
```

```
Ce matin, j'ai voulu lancer le lever du soleil moi-même, comme avant.
J'avais la baguette, le geste, le petit discours. Il s'est levé sans moi,
quatre minutes en avance. Personne n'a applaudi. Personne n'a rien vu.
À mon étal « Tout pour bien commencer », l'inventaire est formel :
« Commencements en stock : aucun. » On m'a volé, c'est la seule explication.
J'ai porté plainte au Syndicat des Divinités Déclassées. Membre n° 1.
Le règlement réclame un témoin extérieur. Te voilà.
J'ai lancé ma pièce pour décider. Elle est encore retombée sur la tranche.
Le Bateleur, membre n° 1 (à jour de cotisation)
```

- Question : Il me reste une clé de départ. Je la garde, ou je la laisse sur l'étal ?
- Options : `[1] Garde-la    [2] Laisse-la sur l'étal`

#### Arcane n° 2 · La Papesse

```
          .^.
         (===)
         (===)
   .---------------.
   |\     (o)     /|
   | '-._______.-' |
   '---------------'
```

```
Chut. Je t'écris du vestiaire de la bibliothèque, entre deux manteaux.
{VARIANTE}
Cette nuit, j'ai fait l'inventaire de la voûte : vingt et une enveloppes
scellées, une par dieu, chacune un ordre de mission. Même sceau sur toutes :
un cercle fermé. Le Syndicat a voté qu'il voulait dire « zéro ».
Je n'ai pas voté. Je garde les secrets, je ne les interprète pas.
Au-dessus de la porte : « Ne s'ouvre que quand c'est fini. »
Un détail, que je ne note nulle part : l'une des enveloppes est tiède.
La Papesse, vestiaire, ticket n° 2
```

- Après [1] : Le Bateleur garde sa clé dans sa manche. Il dit que c'est sur ton avis.
- Après [2] : La clé du Bateleur a disparu de l'étal. Un enfant l'a récupérée. Il l'essaie sur toutes les portes.
- Question : L'enveloppe tiède : je la garde contre moi, ou je la range avec les autres ?
- Options : `[1] Garde-la contre toi    [2] Range-la avec les autres`

#### Arcane n° 3 · L'Impératrice

```
           _
          ( `
           |
         \ | /
          \|/
      .---------.
       \_______/
```

```
Je vends des graines au poids, au marché couvert. Ça occupe les mains.
{VARIANTE}
Hier, pour ne pas perdre la main, j'ai semé un monde dans un pot de yaourt.
Il a germé avant que je trouve l'arrosoir. Puis il a refusé mon eau.
Poliment, je dois dire. Il s'est penché de l'autre côté.
Ce matin, au bout de la tige, il y avait une lune. Petite comme un pépin.
Je les ai trop bien semés, voilà le problème.
Je l'apporterai jeudi à l'Auberge des Quatre Chemins. Tu verras bien.
L'Impératrice, graines au poids
```

- Après [1] : La Papesse garde l'enveloppe tiède contre elle. Elle dit que tu l'as voulu.
- Après [2] : La Papesse a rangé l'enveloppe tiède avec les autres. Elle chauffe toute l'étagère.
- Question : Je la plante dehors, ou je la rempote dans plus grand ?
- Options : `[1] Plante-la dehors    [2] Rempote-la`

#### Arcane n° 4 · L'Empereur

```
         *  .  *
       .         .
         *  '  *
    _/\__/\__/\__/\__/\_
    \                  /
     \________________/
```

```
Rapport de nuit. Poste : toit du parking, niveau 6. Quarante-deux voitures.
De minuit à l'aube, j'ai inspecté le ciel, constellation par constellation.
Rien n'a bougé depuis mon départ. Pas d'un cheveu. C'est vexant.
Je les ai trop bien attachées. Je le consigne, à contrecœur.
Anomalie : une constellation neuve, en cercle. Je ne l'ai pas posée.
{VARIANTE}
Le trésorier note que chacun de nous a démissionné le lendemain
de sa dernière demande. Il trouve ça curieux. Moi aussi, à titre privé.
Je te transmets, témoin, pour information. Repos.
L'Empereur, casquette réglementaire
```

- Après [1] : La plante de l'Impératrice pousse dehors, près du fossé. Elle ne demande rien.
- Après [2] : Le pot de l'Impératrice trône à l'auberge. Sa petite lune fait de l'ombre.
- Question : Ce soir, je redonne un ordre au ciel, ou je le regarde sans rien dire ?
- Options : `[1] Donne un ordre    [2] Regarde`

#### Arcane n° 5 · Le Pape

```
           .^.
          {===}
          {===}
    ,---.       _
   /_____\     (o)
      |         |\
      J         |/
```

```
Objets trouvés de la gare, guichet 5. Registre du jour, extrait :
« Un geste : toucher du bois. Toujours en service. Propriétaire inconnu. »
« Un vœu sur un cil, intact. Même mention. » J'en ai trois tiroirs pleins.
Aussi trouvé : un parapluie qui ne s'ouvre qu'à l'intérieur. Je le garde.
Ils n'ont pas oublié les gestes. Ils ont oublié de nous les rendre.
{VARIANTE}
Le trésorier confirme : colonne « en attente », vide depuis longtemps.
Il y a une autre colonne. Personne ne la lit : elle est à droite.
Si tu as perdu un geste, passe au guichet. On ne pose pas de questions.
Le Pape, objets trouvés
```

- Après [1] : L'Empereur a crié un ordre au ciel. Une étoile a cligné, par politesse.
- Après [2] : L'Empereur a regardé le ciel sans un mot. Il dit que c'était reposant.
- Question : Je réclame ces gestes au nom du Syndicat, ou je les laisse à qui s'en sert ?
- Options : `[1] Réclame-les    [2] Laisse-les`

#### Arcane n° 6 · L'Amoureux

```
    .--.    .--.
   /    \  /    \
   \    /><\    /
    '--'    '--'
        o   o
         \ /
         / \
```

```
Je vends des rubans au mètre. On me demande surtout du gros-grain.
{VARIANTE}
Hier soir, à l'auberge, deux inconnus se sont assis à la même table.
Ils ont parlé du temps, puis d'autre chose, puis se sont quittés bons amis.
J'avais mon fil et mes ciseaux. Je n'ai servi à rien. Tu aurais aimé voir ça.
Mes ciseaux, de toute façon, ne coupent plus que les ombres.
La patronne, l'ancienne déesse des carrefours, m'a montré sa carte.
Un carrefour n'a pas de nom. « Un passage », dit-elle. Rien de plus.
Au fond d'un tiroir, elle garde la plus vieille nappe du Syndicat.
L'Amoureux, mercerie, rayon rubans
```

- Après [1] : Le Pape a réclamé ses gestes. Personne n'a compris, mais on a touché du bois.
- Après [2] : Le Pape a laissé les gestes à leurs propriétaires. Ils leur vont bien.
- Question : La vieille nappe : j'en fais des rubans pour tout le monde, ou je la recouds ?
- Options : `[1] Fais des rubans    [2] Recouds-la`

#### Arcane n° 7 · Le Chariot

```
              *~~~~~
    .----------------.
    |  ____________  |
    | |            | |
    |(O)----------(O)|
    '--'          '--'
```

```
Dernière navette de l'observatoire, 23 h 40. Personne à bord, comme d'habitude.
Dans le virage du col, une comète égarée. J'ouvre la portière :
« Je te ramène ? » Elle connaissait la route. Elle est partie devant.
Mes deux chevaux sont devenus mes deux phares. Le gauche faiblit. Il boude.
{VARIANTE}
En redescendant, j'ai doublé le facteur du soir, sur son balai. Tu le connais.
Je lui ai proposé de monter. Refus poli, comme chaque fois :
« Merci. J'ai encore un passage à faire. » Il n'est pas du Syndicat ;
il n'a jamais démissionné. Je ne sais pas qui lui paie ses heures.
Le Chariot, navette de nuit
```

- Après [1] : La vieille nappe est partie en rubans. J'en ai noué un à mon rétroviseur.
- Après [2] : La nappe du Syndicat est recousue. Les taches d'ambroisie sont d'origine.
- Question : Je lui propose encore de le conduire, ou je le laisse voler seul ?
- Options : `[1] Propose encore    [2] Laisse-le voler`

### Lot 2 — Arcanes n° 8 à 14 (brouillon, à relire)

#### Arcane n° 8 · La Justice

```
             _
      ______( )______
      |      |      |
      |      |    [===]
    \___/    |   \_____/
           __|__
```

```
Audience du jeudi, arrière-salle de l'auberge. Affaire Syndicat contre Oubli.
{VARIANTE}
L'accusé ne s'est pas présenté. Faute d'adresse, il n'a jamais été convoqué.
J'ai ordonné l'ouverture des enveloppes. La Papesse a refusé, règlement en main.
« Une enveloppe ne s'ouvre que quand c'est fini. » Donc ce n'est pas fini.
Reste à savoir pour qui. Vingt enveloppes sont froides. Une seule est tiède.
Ma balance, posée vide sur la table, est restée parfaitement droite.
Le reste de la semaine, je juge les confitures à la foire. Même rigueur.
Témoin, ta présence a été notée. Ton avis le sera aussi.
La Justice, présidente de séance
```

- Après [1] : Le Chariot a encore proposé de conduire le facteur. Refus poli, consigné.
- Après [2] : Le Chariot laisse le facteur voler seul. Il le suit des phares, de loin.
- Question : Je classe l'affaire faute de coupable, ou je condamne l'Oubli par défaut ?
- Options : `[1] Classe l'affaire    [2] Condamne l'Oubli`

#### Arcane n° 9 · L'Hermite

```
   ______________
                 |
               .-+-.
               | * |
               |   |
               '---'
```

```
Je fais toujours ma tournée de réverbères, avec ma lanterne et ma perche.
{VARIANTE}
La ville est passée à l'automatique. Chaque lampe s'allume juste avant moi.
Hier, je suis monté allumer la dernière étoile à la main, comme autrefois.
Elle brillait déjà. Elle avait appris toute seule, à force de me regarder.
Dans mon carnet, chaque ligne finit pareil : « n'a plus besoin de moi ».
Je l'écris en appuyant fort sur le crayon.
Cette nuit, une lumière est passée au ras des toits, assise sur un balai.
Le facteur du soir. Je l'ai connu quand il avait encore un titre.
L'Hermite, allumeur, en tournée
```

- Après [1] : L'affaire de l'Oubli est classée. La Justice est retournée à ses confitures.
- Après [2] : L'Oubli a été condamné par défaut. Personne ne sait où envoyer l'amende.
- Question : Je garde ma lanterne allumée, ou je la souffle pour mieux voir ?
- Options : `[1] Garde-la allumée    [2] Souffle-la`

#### Arcane n° 10 · La Roue de Fortune

```
       [] [] [] []
      .-----------.
     / \    |    / \
    |   \   |   /   |
    |----- (o) -----|
     \   /  |  \   /
      '-----------'
```

```
Approchez ! Pardon, l'habitude. Je tiens la grande roue de la fête foraine.
{VARIANTE}
Hier soir, elle s'est arrêtée. Toutes les nacelles en haut, en même temps.
Le mécanicien dit que c'est impossible. Il a raison, et pourtant.
Elle n'est pas en panne. Elle a fini son tour, voilà tout.
Je l'ai dit au Syndicat. Ils ont ri : un cercle, ça ne finit pas, paraît-il.
À mon stand, chaque ticket gagne le même lot : un autre ticket.
Le trésorier a tout recompté, à ma demande. Pas une démission sans
une dernière demande la veille. Vingt sur vingt. Il trouve ça trop rond.
La Roue de Fortune, manège n° 10
```

- Après [1] : L'Hermite garde sa lanterne allumée. On la voit du haut de ma roue.
- Après [2] : L'Hermite a soufflé sa lanterne. Il dit qu'on voit mieux les autres.
- Question : Je relance la roue, ou je la laisse arrêtée là-haut ?
- Options : `[1] Relance-la    [2] Laisse-la là-haut`

#### Arcane n° 11 · La Force

```
         .-.   .-.
        (   `-'   )
         '-'   '-'
       ,,,,,,,,,,,
      { (o)   (o) }
       {   \_/   }
        '''''''''
```

```
Je vis dans un deux-pièces avec le premier vent, le premier orage
et un dragon de la taille d'un chat. Il ne mange que des tartines brûlées.
{VARIANTE}
Hier, j'ai appelé l'orage pour sa sortie du soir. Il n'est pas venu.
Il était déjà dehors. Il a fait son travail tout seul, proprement,
puis il est rentré sécher sur le radiateur. Sans laisse. Sans moi.
La nuit, mes bêtes se mettent à la fenêtre et suivent le balai du facteur.
Lui s'arrête devant chaque porte du village. Même la tienne. Il compte.
La Force, gardienne, troisième étage
```

- Après [1] : La grande roue tourne de nouveau. Mes bêtes la regardent sans comprendre.
- Après [2] : La grande roue est arrêtée en haut. Mes bêtes y dorment, c'est plus calme.
- Question : Je laisse la porte ouverte, ou je leur remets leur collier ?
- Options : `[1] Laisse la porte ouverte    [2] Remets les colliers`

#### Arcane n° 12 · Le Pendu

```
  =================
         |
        _|_
       / | \
         |
        ( )
```

```
Je t'écris la tête en bas, pendu par un pied à ma branche. Ça ne gêne pas.
{VARIANTE}
Je ne suis jamais redescendu, et je n'ai jamais signé de démission.
Je suis le seul. Ça laisse du temps pour relire.
Au mur de l'auberge, la devise du Syndicat : « On ne nous demande plus rien. »
Vue d'ici, à l'envers, elle dit autre chose :
« On n'a plus rien à nous demander. » Ils ont dit que j'avais le sang à la tête.
Autre chose : dans le jeu de cartes du Syndicat, il en manque une.
Celle qui n'a pas de numéro. Elle est chez toi, je crois.
Le Pendu, branche du milieu
```

- Après [1] : La porte de la Force est restée ouverte. Un petit dragon dort sur ma branche.
- Après [2] : Les bêtes de la Force ont repris leur collier. D'ici, je vois leurs laisses.
- Question : Je reste ici, ou je redescends ?
- Options : `[1] Reste là-haut    [2] Redescends`

#### Arcane n° 13 · L'Arcane sans nom

```
     |    _____
     |    \   /
     |     \ /
     |     / \
     |    /___\
    _|_
```

```
Au marché, c'est moi qui dis « on ferme ». Puis je baisse les rideaux.
{VARIANTE}
Tu aurais vu l'assemblée, jeudi : tout le monde s'agitait. Pas moi.
Je leur ai dit : « Ceci n'est pas une fin. Je m'y connais.
Une fin, ça sent la poussière. Ici, ça sent le travail rendu. »
Ils ont changé de sujet.
Je balaie la fin du marché avec un manche nu. La paille, je l'ai prêtée
au facteur du soir, il y a longtemps, pour qu'il finisse sa tournée.
Il ne l'a jamais rendue. Il n'a jamais fini.
L'Arcane sans nom (inutile de chercher)
```

- Après [1] : Le Pendu est toujours sur sa branche. On passe à côté, par respect.
- Après [2] : Le Pendu est redescendu. Il marche un peu de travers, ça lui passera.
- Question : Le vieux manche : je le garde en souvenir, ou il chauffe l'auberge ?
- Options : `[1] Garde-le    [2] Brûle-le à l'auberge`

#### Arcane n° 14 · La Tempérance

```
     ___
    /   \__
    |     ~~~~.     ___
    \___/     :    /   \
              '.   |   |
                   \___/
```

```
Je sers au comptoir de l'auberge. Je mélange, je dose, j'essuie.
{VARIANTE}
Pour la caisse du Syndicat, j'ai voulu changer du plomb en or.
J'ai obtenu du plomb, mais content. Le trésorier l'a refusé quand même.
Puis il a lu, pour la première fois, la colonne de droite du registre :
« exaucées ». Vingt dernières demandes. Toutes exaucées.
La vingt et unième ligne est vide. Il l'a regardée longtemps.
Ce soir, j'ai versé l'eau de la vieille cruche dans une nouvelle.
Elle n'a pas touché l'air. Rien ne se perd. Ça passe ailleurs, c'est tout.
La Tempérance, au comptoir
```

- Après [1] : Le vieux manche est accroché au-dessus de mon comptoir. Personne n'y touche.
- Après [2] : Le vieux manche a chauffé l'auberge hier. Il a brûlé bleu, puis plus rien.
- Question : Je laisse l'eau dans la nouvelle cruche, ou je reverse tout dans la vieille ?
- Options : `[1] Laisse-la    [2] Reverse tout`

### Lot 3 — Arcanes n° 15 à 21 et fins (brouillon, à relire)

#### Arcane n° 15 · Le Diable

```
       \)       (/
        \\_____//
         .-----.
        / ~~~~~ \
       /_________\
    oO=oO=oO=oO=oO
```

```
Je vends la dernière part, à la pâtisserie du coin. Personne n'y résiste.
{VARIANTE}
Jeudi, j'ai proposé au Syndicat une petite chose, rien de grave :
écrire nous-mêmes quelques demandes, les signer d'un autre nom,
et se remettre au travail. L'assemblée a hésité. C'était délicieux.
Cette nuit, j'en ai posté trois. Elles sont revenues au matin,
tamponnées d'un cercle : « déjà exaucée ». Même les fausses.
Je préfère qu'on me demande. Être utile, c'est autre chose.
J'en ai gardé une pour toi. Il ne manque que ta signature.
Le Diable, chaîne en trombones (je l'enlève quand je veux)
```

- Après [1] : L'eau est restée dans la nouvelle cruche. Pas une goutte renversée.
- Après [2] : La Tempérance a tout reversé dans la vieille cruche. Ça a débordé un peu.
- Question : Tu signes ma demande, ou tu en fais un avion ?
- Options : `[1] Je signe    [2] J'en fais un avion`

#### Arcane n° 16 · La Maison Dieu

```
           ^^^
          (___)
        .---/---.
        |  /    |
        |  \    |
        |   /   |
        '--/----'
```

```
Chef de chantier. Je répare les toits du quartier, un par un, sans échelle.
{VARIANTE}
Cette nuit, la foudre est tombée sur la voûte des enveloppes.
Elle est venue d'en bas. Elle est montée. Je l'ai vue faire.
La voûte s'est fendue du sol jusqu'en haut. Rien d'autre n'a bougé.
Les vingt enveloppes froides ont le sceau fendu. Elles sont prêtes.
Ne t'inquiète pas : j'avais prévu la fissure. C'est moi qui ai bâti la voûte.
Elle ne devait s'ouvrir que quand tout serait livré.
L'enveloppe tiède est intacte. Pas de nom dessus. Juste le dessin d'une porte.
La Maison Dieu, architecte (toitures, voûtes, cieux)
```

- Après [1] : Ta signature est sur la fausse demande. Elle tenait mieux que mes murs.
- Après [2] : Ton avion de papier s'est posé sur mon chantier. Je l'ai punaisé au mur.
- Question : Je laisse la fissure ouverte, ou je répare la voûte ?
- Options : `[1] Laisse-la ouverte    [2] Répare la voûte`

#### Arcane n° 17 · L'Étoile

```
        \  |  /
      --- (*) ---
        /  |  \
          ___
         (   )__.
          \_/   :
                '
```

```
Je trie les vœux sans adresse, au fond du bureau de poste. Service de nuit.
{VARIANTE}
Cette nuit, j'en ai compté trois cent douze. Tous adressés à « personne ».
Au matin, chacun était exaucé. Par celui qui l'avait fait, en général.
Une dame voulait une lettre de son frère. Elle a fini par lui écrire.
Ces vœux, c'est le facteur du soir qui me les apporte. Il ne les lit pas.
Il s'arrête devant chaque porte du village. Hier, il m'a dit :
« Il en reste une. » Une porte, j'imagine. Il n'a pas précisé.
Ma cruche verse de la lumière. Les gens la prennent pour des veilleuses.
L'Étoile, tri des vœux, guichet du fond
```

- Après [1] : Par la fissure de la voûte, on voit une étoile. La mienne, je crois.
- Après [2] : La voûte est réparée. La fissure revient chaque nuit, un peu plus fine.
- Question : Et toi ? Tu fais un vœu, ou tu gardes ta pièce ?
- Options : `[1] Je fais un vœu    [2] Je garde ma pièce`

#### Arcane n° 18 · La Lune

```
        _..
      .' .'
     (  (    .--.
      '. '._(    ).
        ''-(_______)
     |^|         |^|
     | |         | |
```

```
Équipe de nuit, fabrique de nuages. Ils sortent déjà en forme de moutons.
{VARIANTE}
Entre deux machines, j'ai rangé les archives des rêves. Tout au fond,
une boîte plus vieille que les autres : le premier rêve des dieux,
fait tous ensemble, la même nuit, quand le monde était neuf.
On y voit un monde qui se réveille sans nous. Il fait son petit-déjeuner.
Personne ne nous appelle. Et dans le rêve, nous sommes contents.
Dernière image : une porte, avec un balai appuyé contre.
Le rêve est signé d'un cercle fermé. Le même que sur les enveloppes.
La Lune, équipe de nuit
```

- Après [1] : Ton vœu est arrivé chez moi cette nuit. Je ne l'ai pas lu, c'est la règle.
- Après [2] : Tu as gardé ta pièce. Elle brille dans tes rêves, je l'ai vue passer.
- Question : Je lâche ce rêve dans les nuages de demain, ou je le range aux archives ?
- Options : `[1] Lâche-le    [2] Range-le`

#### Arcane n° 19 · Le Soleil

```
         \  |  /
       --  ( )  --
         /  |  \
       .---------.
      ( o  (_)  o )
       '---------'
```

```
Projectionniste dans un petit cinéma. Je règle la lumière, encore.
{VARIANTE}
Je suis le doyen : j'ai ouvert mon enveloppe en premier. Sans forcer.
Dedans, une seule phrase, de ma propre écriture :
« Éclaire-les jusqu'à ce qu'ils aient leurs lampes. Ensuite, repose-toi. »
Les autres ont ouvert la leur. Chacun sa phrase, toutes finissent pareil.
Le cercle ne voulait pas dire « zéro ». Il voulait dire « accompli ».
On ne nous a pas oubliés. On a fini. Ce n'est pas pareil, il faut s'y faire.
Reste l'enveloppe tiède. Dessus, on lit : « Dernier passage. À remettre. »
Le Soleil, cabine de projection
```

- Après [1] : Les nuages de ce matin avaient une drôle de forme. Celle d'un rêve, à peu près.
- Après [2] : Le vieux rêve est rangé aux archives. Je l'ai relu sous la lampe, à l'ancienne.
- Question : Je rallume le projecteur pour eux, ou j'éteins et je prends ma journée ?
- Options : `[1] Rallume    [2] Prends ta journée`

#### Arcane n° 20 · Le Jugement

```
   ,=========.
  ((=========))====<
   '========='
     |~~~~~|
     |_____|
   [\/] [\/] [\/]
```

```
J'annonce les trains en gare. Mon clairon ne sonne que les noms.
{VARIANTE}
Hier soir, appel final. Vingt noms, vingt fois « mission accomplie ».
Il restait une ligne sur ma liste. Un seul dieu encore en fonction :
le dieu des passages, des seuils et des correspondances.
C'est lui qui t'apporte ces lettres. Il attend quelqu'un à qui remettre
son dernier passage. Le règlement dit : « le témoin ». Donc toi.
Ç'aurait pu être n'importe qui. C'est tombé sur toi, ce n'est pas pareil.
Il y a vingt-deux cartes. La dernière n'a pas de numéro. Tu l'as.
Le Jugement, voie 20
```

- Après [1] : Le Soleil a rallumé son projecteur. Ma convocation s'est lue sans lampe.
- Après [2] : Le Soleil a pris sa journée. J'ai lu ma convocation à la bougie.
- Question : Dernier avis, témoin : le Syndicat reprend du service, ou signe sa retraite ?
- Options : `[1] Reprendre du service    [2] Signer la retraite`

#### Arcane n° 21 · Le Monde (Fin A, La Nouvelle Mythologie)

```
      .-~~~~~~~-.
    .'   .---.   '.
   (     |   |  /  )
   (     |  o| /   )
    '.   |___|#   .'
      '-~~~~~~~-'
```

```
Bonsoir. C'est la dernière lettre que je t'apporte sous ce nom-là.
{VARIANTE}
Un vote, c'est une chose. Tes vingt avis en sont une autre : je les ai pesés.
Ils penchent vers le haut. Tu m'as rendu mon dernier passage sans le savoir,
et la porte des dieux s'est rouverte. Elle grince un peu, c'est normal.
Ce soir, l'Hermite rallume une étoile à la main. La Roue triche, en bien.
Moi, je retrouve un pouvoir : ouvrir n'importe quelle porte, une fois par nuit.
Le trésorier a déjà noté : « Demandes reçues ce matin : trois. Ça recommence. »
Je ne dirai pas si c'est une bonne nouvelle. Ce n'est pas mon rôle.
L'Arcano-Facteur, dieu des passages, des seuils et des correspondances
```

- Après [1] : Le Syndicat a voté la reprise, sur ton avis. Le café était froid.
- Après [2] : Le Syndicat a signé sa retraite, sur ton avis. Personne n'a pleuré. Presque.
- Question : La carte sans numéro : tu la gardes, ou tu la reposes dans l'herbe pour qui passera ?
- Options : `[1] Je la garde    [2] Je la repose dans l'herbe`
- Adieu après [1] : Garde-la. Si une porte te résiste, pose la carte devant. Je passerai.
- Adieu après [2] : Dans l'herbe, alors. Quelqu'un d'autre la trouvera. Je repasserai, moi aussi.

#### Arcane n° 21 · Le Monde (Fin B, La Retraite des Dieux)

```
Bonsoir. C'est la dernière lettre que je t'apporte sous ce nom-là.
{VARIANTE}
Un vote, c'est une chose. Tes vingt avis en sont une autre : je les ai pesés.
Ils penchent vers le dehors. L'enveloppe tiède est à toi, maintenant.
Dedans, rien de magique : l'habitude de tenir une porte pour qui passe.
Les autres choisissent leur vie. Le trésorier reste comptable.
Il aime les colonnes. L'auberge reste ouverte. Le Pendu viendra un jeudi.
Je garde mon balai, je rends mon titre. Je vais voir après les seuils.
Le ciel sera un peu plus ordinaire. Je ne sais pas si c'est mieux.
L'Arcano-Facteur, ancien dieu des passages, des seuils et des correspondances
```

- Après [1] : Le Syndicat a voté la reprise, sur ton avis. Le café était froid.
- Après [2] : Le Syndicat a signé sa retraite, sur ton avis. Personne n'a pleuré. Presque.
- Question : La carte sans numéro : tu la gardes, ou tu la reposes dans l'herbe pour qui passera ?
- Options : `[1] Je la garde    [2] Je la repose dans l'herbe`
- Adieu après [1] : Garde-la. Elle ne fait rien. C'est très bien, une carte qui ne fait rien.
- Adieu après [2] : Dans l'herbe, alors. Je ne serai plus là pour la livrer. Quelqu'un passera bien.

## Review

## Verification

manual validation — not run by agent. Build + tests = preuve (TUI non lancé).

## Feedback
