---
issue: 201
status: to-close
wiki: [[mail]]
note: "dans L ajoute un onglet calendrier de l'avent — suite de l'écart de #197 (mots lus via [c], pas relisibles dans [l])"
created: 2026-11-27
---

## Context / Decisions

- Bloquée par #197 (mots de Chocolutin, lus via `[c]`, aujourd'hui pas relisibles).
- Nouvel onglet **Avent** dans le Courrier `[l]`, après les onglets existants.
- Il liste les **mots de Chocolutin déjà lus**, datés (« Mot de Chocolutin du 2 décembre »), le plus récent en haut, relisibles comme les Lettres (flèches, `[<]` `[>]` dans l'onglet).
- Relire un mot montre le même contenu (mot + carte du chocolat) sans redonner le chocolat.
- La grille du calendrier reste sur `[v]` ; l'onglet ne la montre pas.
- Visible dès qu'un mot a été lu, comme les autres onglets ; reste ensuite toute l'année.
- Nouveau champ de sauvegarde : jours dont le mot a été lu (par année), `#[serde(default)]`. Les chocolats reçus en personne (Chocolutin au jardin) ne sont pas des mots : pas dans l'onglet.
- La liste `[l]` suit la timeline par jour d'histoire : intégrer l'onglet sans casser `letters_read`, les compteurs « Lettre n/total », `entry_beside` ni l'Album.
- Sprint Avent, livré en 1.8.3.
- Ligne de glossaire au close : Onglet Avent.

## Acceptance criteria

- (round 6) Une partie commencée le 5 décembre ne reçoit pas de mots pour les jours 1 à 4 ; une partie plus ancienne absente du 1er au 4 les reçoit.

- (round 5) Après plusieurs jours d'absence, [c] montre dans l'ordre : chocolat du jour 1, courrier du jour 1, chocolat du jour 2, courrier du jour 2, … puis le courrier du jour ; ←/→ suivent ce même ordre ; Echap ferme sans ouvrir [l].

- (round 4, remplace round 3) Les mots de Chocolutin font partie du courrier du jour : avec [c] on ne voit que ceux du jour (jours manqués depuis la dernière visite), ←/→ passent de l'un à l'autre (flèches jaunes, « [c] suivante  [<] [>] parcourir  [Echap] fermer »), Echap ferme sans ouvrir [l]. Les jours plus anciens se relisent dans l'onglet Avent.

- (round 2) Après le premier passage de Chocolutin, [l] montre l'onglet Avent avec ce jour ; chaque jour reçu (en personne ou par mot) y est listé, le plus récent en haut ; l'ouvrir montre sa phrase (ou son mot) et son chocolat. Remplace « avant tout mot lu : pas d'onglet » et « un chocolat reçu en personne n'apparaît pas ».

- Avant tout mot lu : pas d'onglet Avent dans `[l]`.
- Lire le mot du 2 décembre via `[c]` → `[l]` montre l'onglet Avent avec « Mot de Chocolutin du 2 décembre ».
- Ouvrir ce mot depuis l'onglet → même mot + carte du chocolat n° 2 ; le calendrier ne change pas.
- Deux mots lus → ordre du plus récent au plus ancien ; les flèches passent de l'un à l'autre sans sortir de l'onglet.
- Un chocolat reçu en personne n'apparaît pas dans l'onglet.
- Les compteurs et la navigation des autres onglets sont inchangés.
- En janvier, l'onglet et ses mots sont toujours là.

## Implementation


- Sauvegarde : `chocolutin_notes_read: BTreeMap<i32, BTreeSet<u32>>` (`#[serde(default)]`), `mark_chocolutin_note_read(date)`, `read_chocolutin_notes()` (dernière année avec des mots lus, du plus récent au plus ancien). Écrit seulement à la lecture via `[c]`.
- `src/story/content/tabs.rs` : `Tab::Advent` « Avent », dernier onglet, hors timeline ; `visible_tabs`, `opening_tab`, `switch_tab`, `has_neighbours` prennent la liste des mots.
- `src/views.rs` : lignes « > Mot de Chocolutin du 2 décembre » dans l'onglet Avent.
- `src/advent/view.rs` : `reread_note_view(date)` (pied de page de relecture, sans `[c]`).
- `src/app.rs` : `Overlay::RereadChocolutinNote(usize)` ; flèches dans l'onglet ; `[c]` sans effet en relecture ; Echap → onglet Avent sur le même mot. Relire ne change ni le calendrier ni la sauvegarde.
- Timeline intacte : `read_entries`, `letters_read`, `entries_in`, `entry_beside`, `album_pages`, « Lettres reçues (n) ».
- Choix : seule la dernière année avec des mots lus est affichée.
- Build : clippy OK (avec et sans dev-date), build OK, fmt OK ; tests sans 185 + 696, avec 189 + 701 (+ suites annexes), 0 échec.

## Review

### Round validation (après tours 2–6) — 2026-11-30

- Verifier round 3 : 1 majeur [correctness] lot des mots du jour perdu à la relance alors que les Lettres du jour sont sauvegardées · 4 mineurs [correctness] flèches jaunes Lettre/mot à règles différentes · [structure] cycle tabs ↔ advent · [elegance] `chocolutin_notes_read` par année inutile · [structure] logique du courrier dans app.rs.
- Autofix 1 : `today_notes_on` + `today_notes` sauvegardés (`TodaysNotes::on_day`) ; une règle de flèches `today_mail().beside(item, ±1)` ; tabs prennent `advent_count` ; `chocolutin_notes_read` en `BTreeSet` remis à zéro avec `advent_days` (ancien format par année accepté au chargement) ; `TodaysNotes`/`today_mail` dans story/today_mail.rs.
- Round 4 : 1 mineur [structure] import progress → advent (boucle). Autofix 2 : `advent::deliveries_in`, `missed_notes`, `settle_todays_notes` côté advent ; progress n'importe plus advent.
- Round 5 : clean. Clippy OK avec et sans `dev-date`, tests 0 échec (un test réseau météo instable, passé au 2e essai).

### Round validation — 2026-11-30

- Rebase : sur `sprint/avent` après la fusion de #196, #197, #203, #198 ; PR #205 rebasée sur `sprint/avent`.
- Verifier round 1 (4 lenses ✓) : 1 majeur [correctness] l'onglet Avent s'ouvrait sur le mot le plus ancien · 2 mineurs [structure] comptage d'un onglet répété 3 fois · [elegance] garde morte dans `Tab::holds`.
- Autofix (implementer) : `index_opening` (Avent → 0, le plus récent) + test `test_advent_tab_opens_on_the_newest_note` ; `tabs::count_in` partagé ; garde retirée.
- Round 2 : clean. Clippy OK avec et sans `dev-date`, tests 0 échec.
- Wiki : mail.md (onglet Avent), glossaire (Onglet Avent).

## Verification

round 6: manual validation — not run by agent.

round 5: manual validation — not run by agent.

round 4: manual validation — not run by agent.

round 3: manual validation — not run by agent.

round 2: manual validation — not run by agent.

round 1: manual validation — not run by agent.

## Feedback

### Round 2 — 2026-11-30

- Asked : « quand je fais L je n'ai aucun onglet Avent même après 3 jours » · choix : l'onglet montre « tout ce que dit Chocolutin ».
- Triage : ajustement (critères mis à jour).
- Changes (implementer) : `advent::Delivery` (en personne / par mot) + `advent::deliveries` dérivés des jours reçus, sans nouveau champ ; `Progress::advent_deliveries()` remplace `read_chocolutin_notes` ; `Overlay::RereadAdventDay` (ex-`RereadChocolutinNote`) ; carte « en personne » = phrase du jour + « — Chocolutin » + chocolat (Frame::Gift) ; `day_beside` ; onglet ouvert sur le jour le plus récent. Fichiers : src/advent/{mod,chocolutin,view}.rs, src/progress/mod.rs, src/story/content/tabs.rs, src/views.rs, src/app.rs.
- Wiki/glossaire mis à jour.
- Review : à refaire au close. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 752 + 201, avec 757 + 205 (+ suites annexes), 0 échec.

### Round 3 — 2026-11-30

- Asked : « il n'y a toujours pas les flèches sur les chocolats reçus dans la boîte aux lettres » → précisé : mot ouvert avec [c].
- Triage : ajustement (critère ajouté).
- Changes (implementer) : `browse_from_note` — ←/→ sur un mot ouvert avec [c] ouvre le jour voisin en relecture (`RereadAdventDay`), dans l'ordre de l'onglet Avent ; flèches jaunes (`render_with_chevrons`) ; `browsable_note_view` (pied de page de navigation seulement s'il y a des voisins). Après une flèche, Echap ramène à l'onglet Avent.
- Inline (PM) : pied de page dans l'ordre des Lettres « [c] suivante  [<] [>] parcourir  [Echap] fermer ».
- Review : à refaire au close. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 755 + 201, avec 760 + 205 (+ suites annexes), 0 échec.

### Round 4 — 2026-11-30

- Asked : « je lis c, j'ai tous les mots y compris ceux lus un jour précédent ; je fais Echap, ça ouvre L alors que je n'ai jamais cliqué sur L ; … les chocolats doivent être dans le courrier du jour et le fermer ne doit pas ouvrir L ».
- Triage : défaut du tour 3 + ajustement (critère remplacé).
- Changes (implementer, src/app.rs) : `TodaysNotes` (jours manqués à la date du jour, en session, sans champ de sauvegarde ; recalculé au changement de jour) ; ←/→ sur un mot [c] restent dans ce lot et dans `ChocolutinNote` ; Echap sur un mot [c] ferme vers la scène ; `browse_from_note` du tour 3 retiré ; `first_chocolutin_note` réutilise le lot.
- Note : → sur un mot du jour pas encore lu le lit (et donne son chocolat), comme pour les Lettres ; revenir sur un mot déjà lu ne donne rien.
- Review : à refaire au close. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 756 + 201, avec 761 + 205 (+ suites annexes), 0 échec.

### Round 5 — 2026-11-30

- Asked : « absence 1 je reçois du chocolat et du courrier, absence 2 …, absence 3 … ; à mon retour quand j'ouvre C je vois chocolat 1 courrier 1, chocolat 2 courrier 2, chocolat 3 courrier 3 — c'est pas la première fois que je te demande de faire ça ».
- Triage : ajustement (ordre de [c] ; critère ajouté).
- Changes (implementer) : nouveau `src/story/today_mail.rs` (`MailItem` mot/Lettre, `TodayMail` trié par date : mot du jour D avant les Lettres de D ; `next` pour [c], `beside` pour ←/→, `has_unread_after`) ; date d'une Lettre = `clock.date_of(timeline.mail_at(index))` (pauses comprises) ; `MailOpening`/`mail_opening` et l'ancien parcours du tour 4 retirés ; `TodayLetters::letters(available)`. Fichiers : src/story/{today_mail,mod,today_letters,postman_note}.rs, src/app.rs.
- Notes : le mot du Facteur garde sa place juste avant la Lettre suivante (hors des flèches) ; → sur un élément non lu le lit.
- Review : à refaire au close. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 759 + 201, avec 764 + 205 (+ suites annexes), 0 échec.

### Round 6 — 2026-11-30

- Asked : « si quelqu'un commence le jeu le 5 décembre, il reçoit 5 chocolats des jours avant le début, c'est pas logique » · choix : A, rattrapage seulement depuis le début de la partie.
- Triage : ajustement (change une décision de #197 ; critère ajouté).
- Changes (implementer) : `advent::missed_days(received, today, start)` — jour D seulement si Dec D ≥ date de début ; `todays_notes` passe `progress.start_date()` ; tout le reste (signal du courrier, [c], flèches) en découle. Test #197 remplacé par deux tests (partie du 5 / partie plus ancienne).
- Note : une très vieille sauvegarde reçoit une date de début au chargement ; « sans limite » ne vaut qu'en mémoire/tests.
- Wiki : mail.md (règle de rattrapage, ordre de [c]).
- Review : à refaire au close. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 761 + 201, avec 766 + 205 (+ suites annexes), 0 échec.

