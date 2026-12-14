# Glossary

> whackagent convention module. One word per thing, same word everywhere: UI strings, conversation, tasks, reports, PRs, wiki, code. Yours to edit — every skill and both agents read it. Rules below are plugin text, refreshed by `/wa-update`.

## Rules

- **One thing, one term.** Listed → use it. Never a word from `Never`.
- **Also** = words people say for it. Understand them, never write them.
- **Code** = its name in source. New type, file, variable for it → that name. Existing code named otherwise → never rename unasked.
- **Means** = one line, ≤ 12 words. Detail → `→ [[wiki page]]`.
- **Missing term** → propose the row, add on yes. Never coin a second word for a listed thing.
- Short: what users see or the team argues about. Not a dictionary.
- Review: UI string with a `Never` word → `correctness`. New type or variable off `Code`, or a `Never` word in code → `style`.

## Concepts

Product objects and notions, their states, roles, plans. Users see these: one column per UI language, source first.

| fr | Also | Never | Code | Means |
|---|---|---|---|---|
| Lettre | courrier | Message | `Entry` | courrier daté d'un habitant, livré par le Facteur |
| Carte postale | carte | | `City` | de Sam en voyage, une ville par carte |
| Ville | | | `location.city` | ville du joueur, détectée ou choisie dans les Réglages → [[weather]] |
| Carte de tarot | Arcane sans numéro | | `TarotCard` | carte violette du secret : apparaît au jardin après minuit, porte l'énigme qui débloque l'Arcano-Facteur → [[mail]] |
| Personnage mystérieux | | | `MYSTERY_RUMORS`, `mystery_allusion` | sujet des rumeurs et allusions du secret avant son déblocage → [[mail]] |
| Nuage | | | `Cloud` | traverse le ciel de gauche à droite ; blanc ciel clair, gris clair Éclaircies, gris foncé sinon → [[animation]] |
| Position auto | détection auto | | `location.auto` | Ville détectée seule : CoreLocationCLI, cache, puis IP → [[weather]] |
| Gazette | journal | | | chaque lundi : prévisions de la semaine, rumeurs, annonces, Énigme |
| Alerte météo | vigilance | | | ligne ⚠ de la Gazette : canicule, grand froid, vent fort, orage ; calculée sur les prévisions |
| Énigme | devinette | | `Riddle` | question de la Gazette, réponse touche `e` |
| Bouteille | message à la mer | | `bottle` | message dérivant sur la rivière |
| Badge | succès | | `Badge` | récompense : météo, fête, rare, fidélité, secret → [[mail]] |
| Fête | jour férié | | `Holiday` | jour spécial qui décore la scène → [[animation]] |
| Fête de la musique | | | `is_music_day` | 21 juin : notes aux fenêtres, chanteurs, Notes du ciel ; Badge dédié → [[animation]] |
| Notes du ciel | dessin de notes, croches | | `SkyNotes` | croche et deux doubles croches, remplace soleil ou lune → [[animation]] |
| Facteur | postier | | `Postman` | livre les Lettres à la boîte aux lettres |
| Arcano-Facteur | | second Facteur | `ArcanoPostman` | vieux mage violet sur un balai, vole 12 h après le Facteur et fait apparaître les Arcanes par magie → [[animation]] |
| Arcane | | | `Entry::Arcane` | Lettre de l'Arcano-Facteur, numérotée à part, cadre Nuit étoilée → [[mail]] |
| Heure du Facteur | heure du courrier | | `mail_hour` | heure de la tournée ; changée dans Réglages, effet le lendemain → [[mail]] |
| Jour de jeu | jour | | `StoryClock` | jour de l'histoire depuis le début, change à `courrier.heure` → [[mail]] |
| Timeline | | | `Timeline` | événements de l'histoire classés par Jour de jeu |
| Apparition | déblocage | | `Arrival` | objet ou Habitant qui arrive au jardin un Jour de jeu |
| Habitant | animal | | | animal du jardin (Minouche, Biscuit…), arrive à sa 1re Lettre |
| Voisin | | | | personne d'une autre maison du village (Sam, Nadia et Claire…) |
| Arbre | | | `Tree` | grand arbre à gauche de la maison, pousse du jour 1 au jour 12 |
| Puits | | | `well` | vieux puits réparé, à gauche du grand Arbre |
| Coffre | | | `chest` | coffre de Jeanne, à gauche du Puits |
| Traces de boue | pas | | `footprints` | `:` marron de l'Arbre à la porte, Jour de jeu 8 seulement |
| Traces mouillées | pas | | `wet_footprints` | `.` bleus du Puits à la porte, nuits 13, 14 et 30 |
| Cabane | | | `treehouse` | cabane de Léo, dans le feuillage de l'Arbre |
| Perséides | | | | étoiles filantes plus fréquentes la nuit, du 9 au 15 août ; Badge dédié |
| Géminides | | | | étoiles filantes plus fréquentes la nuit, du 10 au 16 décembre ; Badge dédié |
| Boîte pleine | | | | 7 Lettres du village non lues ; l'histoire se met en pause |
| Ruche | | | | cadeau de Nadia et Claire, entre le sapin et la mare |
| Poulailler | | | | abri des poules la nuit et sous la pluie, au jardin et au Potager |
| Carré | parcelle | case | | une des 9 planches du Potager : vide, plantée, fanée, mûre |
| Jour de plante | | | | jour où weathr est ouvert ; fait pousser et faner les plantes du Potager |
<!-- | Inbox | mailbox | Messages | `Inbox` | received mail, not archived, all accounts | -->
<!-- | Message | mail | Email | `Message` | one mail. States: Draft, Sent, Pending | -->

## Screens

One precise screen. Team names, in the discussion language. UI projects only.

| Name | Also | Code | Means |
|---|---|---|---|
| Courrier | boîte aux lettres, index | `index_view` | liste des Lettres reçues |
| Lettre | | `entry_view` | une Lettre ouverte, numéro / total |
| Album | | `album_pages` | Badges et souvenirs collectés |
| Aide | help | `help_view` | touches disponibles selon déblocages |
| Potager | | | scène du potager vue de dessus en biais, sans ciel ; pousse par Jour de jeu, suit les saisons |
| Fête du miel | scène de fête | | maison de Nadia et Claire, Jours de jeu 119–120 seulement |
| Lieux | menu des lieux | | menu touche m : Jardin, Potager, Fête du miel disponibles |
| Accueil | onboarding | `welcome` | Facteur arrive, bulle, note dépliée, bulle de départ ; une fois par joueur |
| Invocation | scène du secret | `invocation` | mage, étincelles violettes, Boîte violette qui apparaît, bulle, envol ; une fois, juste après l'énigme de la Carte de tarot |
| Réglages | | `settings_view` | écran ouvert par `s` : unités, Heure du Facteur, Barre du haut, Ville, Position auto → [[architecture]] |
<!-- | Login screen | login page | `LoginView` | email + password, forgot-password link | -->

## Parts

A named piece of UI, reused or talked about on its own. UI projects only.

| Name | Also | Code | On | Means |
|---|---|---|---|---|
| Barre du haut | HUD, ligne d'état | `cached_weather_info` | scène | heure, Jour de jeu, Lettre, Badges, aide, météo ; masquable (`--hide-hud`, Réglages) → [[render]] |
| Boîte violette | | `violet_mailbox` | jardin | mini boîte au-dessus de la boîte jaune, drapeau turquoise quand une Arcane attend |
| Nuit étoilée | | `Frame::StarryNight` | Courrier | cadre violet électrique des Arcanes : `.:*~*:.` en haut et en bas, bords `)` `(` |
| Toast | | `toasts` | scène | texte bref sur la ligne 0, 4 s, un à la fois → [[render]] |
<!-- | Composer | editor | `ComposerView` | Inbox, Thread | writes or replies to a message | -->

## Flows

Screens chained for one goal. Steps name **Screens**. UI projects only.

| Name | Also | Steps | Means |
|---|---|---|---|
<!-- | Login flow | sign-in | Welcome → Login screen → 2FA → Inbox | first sign-in, until Inbox | -->
