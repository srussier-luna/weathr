---
issue: 8
status: to-test
wiki: [[mail]], [[animation]]
note: "Découpé de #3. Grill 23/10 : fil principal = fête du miel chez Nadia et Claire ; surprise de la fête = retour de Sam, qui ouvre une saison 3 ; le fil du n°13 continue (Lettres sous la porte tous les 4 jours). 60 Lettres jours 61–120, 12 choix [1]/[2]. Claude écrit, pas de résumé : Salomé découvre en jouant."
created: 2026-10-26
---

## Context / Decisions

> 60 Lettres, fête du miel, retour de Sam

- Sprint **Saison 2**, split from #3. Blocked by #12: new content lands in `src/story/` as sources + `MailContent`, not in today's `letters.rs`.
- **No spoilers**: Claude writes every text. Task, PR, reports and commits never summarise the story. Salomé discovers it by playing.
- **Village Lettres** 61 to 120, one per Jour de jeu, after the current 60.
  - Main thread: fête du miel at Nadia and Claire's. Surprise of the fête: Sam comes back, opening a season 3 (out of scope).
  - The n°13 thread goes on: creepy Lettres under the door every 4 days, through day 120.
- **Correspondents** go on over days 61–120: Voisins, Marcel, Habitants and every other current correspondent.
  - Sam keeps writing, never mentions coming back.
  - No Carte postale from Sam on days 107 to 120 (last two weeks).
- **12 choices** `[1]`/`[2]` in season 2 Lettres, same mechanism as season 1 (`Choice`, answers in `progress.json`).
  - Each one has an **echo**: a later Lettre recalls the answer.
  - Every choice has a visible target. `## Implementation` lists each choice id + its target: season 1 thing (#20), ruche or Potager (#9), hens or goat (#10). Ids and targets only, no story.
- Things that appear in the garden (ruches, potager, poules, chèvre, fête scene) are #9, #10, #11. #8 is text + choices + echoes only.
- `lettres.txt` override: same rule as today (`=== N` replaces Lettre N). A custom Lettre 61+ now replaces a season 2 Lettre.
- **Per-save start** (answer 2026-12-17): season 2 starts on a day stored once per save (`#[serde(default)]` field in `Progress`), = max(61, next Jour de jeu), like Rose's Lettre (`diet_letter_day`). Village Lettres 61–120, n°13, correspondents and the Carte postale gap shift by that offset. A save already past day 61 opens Lettre 61 on its next Jour de jeu. The fête (#11) and the Courrier season split (#76) follow the offset.
- **Cartes postales** (answer 2026-12-17): none on season 2 days 114–120 (the week before Sam comes back). They never come back after day 120: Sam is home.
- **Season 2 Cartes postales**: their own route, not the `CITIES` cycle (that list also counts for the travel Badge). Sam crosses the Caucasus and Central Asia, Géorgie and Kazakhstan included. Default route until Salomé picks: Mestia (Géorgie), Erevan (Arménie), Bakou (Azerbaïdjan), Ispahan (Iran), Samarcande (Ouzbékistan), Almaty (Kazakhstan), lac Issyk-Koul (Kirghizistan), Darvaza (Turkménistan). Not Tbilissi nor Mongolia: already in `CITIES`.
- **Longer season 2 Cartes postales** (answer 2026-12-17): 4 to 6 lines of Sam's text each, not the one-line note of season 1. Season 1 cards are lengthened too (answer 2026-12-17, in #8): the 40 `CITIES` notes become 4 to 6 lines each, same cities, same order (travel Badge).
- **Round 3 (answers 2026-12-17)**:
  - Badge « Toutes les lettres » renamed « Lettres saison 1 » (same condition 60 + 15, holders keep it). New Badge « Lettres saison 2 »: Lettres 61–120 + the 14 season 2 n°13 Lettres.
  - **Season 2 Badges hidden** (not listed, not even locked) until the save's season 2 has started. Generic mechanism, reused by #44's 4 Potager Badges.
  - **« The End — Saison 1 » animation**: full-screen ASCII, played once right after the player closes Lettre 60, then back to the garden. A save already past it sees it once at next launch, before anything of season 2.
  - **Gaston's 2 days off**: after season 1, the Facteur rests 2 Jours de jeu (he partied a lot). No mail on those 2 days. A note from Gaston says he's resting and comes back on <real calendar date of the season 2 start, computed>. Season 2 start = max(61, next Jour de jeu) + 2.
  - **Season 2 opening animation**: full-screen ASCII, played once on the first launch of the season 2 start day, before Lettre 61.
  - **`--animation`** (round 4, 2026-12-17): plays « The End — Saison 1 », waits 3 s, plays the season 2 opening, for testing (`weathr-test --animation`). Gated like `--day`.
  - **Scene look** (round 5, 2026-12-17): both scenes too sober. Proto « Animations de saison : propositions » (https://claude.ai/artifact/AVYhGxqfzxv4eF9pe9Y4Yb), 5 options each. Salomé picked **A2 « Gaston s'en va au couchant »** for The End and **B1 « Lever de soleil »** for the Saison 2 opening. Ported from the proto, other options dropped.
  - `--day N` still shows story day N (tests and weathr-test).
- Tone and wording: `{conventions}/wording.md`, village voice, `tu`.
- Out of scope: season 3, garden variants, new Habitants/props, fête scene.

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all green.
- [ ] Jour de jeu 61 to 120: exactly one new village Lettre per day, numbered 61 to 120 (test).
- [ ] n°13 Lettres keep their every-4-days rhythm through day 120 (test).
- [ ] Voisins, Marcel and the other correspondents have Lettres on days 61–120 (test).
- [ ] No Carte postale on season 2 days 114 to 120, nor after day 120 (test).
- [ ] Season 2 Cartes postales follow their own route, Géorgie and Kazakhstan included (test).
- [ ] 12 season 2 Lettres ask a `[1]`/`[2]` question; each answer is echoed in a later season 2 Lettre (test, like `echo_letter <= len`).
- [ ] An old save at Lettre 60 opens Lettre 61 on the next Jour de jeu; season 1 answers and echoes unchanged.
- [ ] No story summary in the task file, PR body or commit messages.

## Implementation

stacked on: claude/project-thread-1pq2m3 @ 10b2794 (PR #241)

- Per-save start: `Progress.season_two_day` (`#[serde(default)]`), set once at launch by `SeasonTwo::settle` = max(61, next Jour de jeu), before anti-cheat. `--day N` → 61 in memory. Backup `settle_on_launch` reads, never writes. API: `SeasonTwo::saved(&progress)`, `.day(n)` story day → save day, `holds(day)` (`src/story/season.rs`). #11 reads days 119/120 through it.
- Lettres 61–120 in `src/story/content/season_two.rs`; `VILLAGE_LETTER_COUNT` 120, `PREVIOUS_LETTERS` stays 60 (outdated check None past 60).
- n°13 Lettres 16–29, story days 65–117 every 4 days; season 1 ones unchanged (epilogue day 61 kept).
- Correspondents season 2 days: Sam 65/78/92/101/114, Nadia et Claire 64/74/85/98/111, Marcel 66/77/88/99/112.
- Courrier season split (`tabs`) takes a `SeasonTwo`: follows the offset.
- Cartes postales: season 2 = `Entry::RoutePostcard(stop)`, 8 slots story days 61–110 every 7 days: Mestia, Erevan, Bakou, Ispahan, Samarcande, Almaty, Lac Issyk-Koul, Darvaza. 4–5 lines each. None from story day 114, none after 120. Weather in `Progress.route_weather`. `CITIES` untouched.
- Badge « Toutes les lettres »: anti-cheat removal uses season 1 counts (60 + 15); earning it now needs 120 + 29 Lettres.
- `lettres.txt`: `=== 61` replaces season 2 Lettre 61; append from `=== 121`.
- Golden timeline recaptured: only lines day ≥ 61 changed.
- Choice ids → target: seeds, hive, fence, scarecrow → #9 (ruche/Potager) · coop, goat_bell, goat_rope, rooster → #10 · bench, flag, garland, vane → #20 (banc, cabane, guirlande, girouette).
- Open: new senders « Cocotte, la poule », « Capucine, la chèvre » missing from glossary and wiki/letters.md; wiki still says 60 Lettres. Album « tes réponses » doesn't scroll (24 answers). Lettre 120 assumes the fête surprise on the evening of day 119 (#11).
- Proof: `cargo fmt --check` ✅, `cargo build` ✅, `cargo test` ✅ 1223 passed. `cargo clippy --all-targets` ❌ pre-existing `clippy::double_must_use` in `src/weather/provider.rs:23` (`#[async_trait]`, clippy 0.1.99), file untouched, rest clean with that lint allowed on the command line.

- Round 2 (feedback): the 40 season 1 `CITIES` notes keep their first line and gain 4 more (5 lines each). Same cities, order, coordinates. `postcard_lines` unchanged (already splits lines). Test: all 48 cards have 4–6 lines. `save_37_golden` recaptured (only postcard continuation lines added). `VILLAGE_LETTER_COUNT` marked `#[cfg(test)]` (unused in bin, clippy warning).
- Proof round 2: fmt ✅, build ✅, tests ✅ 1223, clippy clean except pre-existing `double_must_use`.

- Round 3 (feedback): season 2 start = `(today+1).max(61) + 2` (fresh save 63, settled on day 100 → 103). Days off `start-2..start` (`SeasonTwo::rest_days`, `is_resting`, `delivery_day`, `start`); mail due then moves to the start day (`Resting` wrapper in `sources::registered`), arrivals don't move. Season 1 postcards stop at the first day off. `--day N` stores start 61: no days off, no note, no scenes (frozen clock).
- Scenes: `src/season_scene.rs`, `Overlay::SeasonScene(Showing)`; « The End / Saison 1 » once Lettre 60 is read (as soon as no overlay is open, or on next `c`); « Saison 2 » once The End is seen and day ≥ start. First Enter/Esc/Space shows all, second closes and saves. Flags `season_one_end_seen`, `rest_note_read`, `season_two_opening_seen` (`#[serde(default)]`). ASCII provisional.
- Rest note: `Overlay::RestNote`, `Frame::Notice`, signed `POSTMAN_SIGNATURE` « — Le Facteur », return date `day_and_month(clock.date_of(start))`. Waiting when The End is seen, note unread, today is a day off; before any other mail.
- Badges: `Badge.season: Season` (`in_season_two(...)`), `badges::Visibility { is_december, season }` in `is_shown` / `collection` / `collection_progress`; app season = Two once `season_two().holds(timeline_day)`. `all_letters` renamed « Lettres saison 1 » (`SEASON_ONE_LETTERS`), new `season_two_letters` « Lettres saison 2 » (Epic). Conditions from `letters::letters_of(Season)`. `VILLAGE_LETTER_COUNT` used again in bin.
- weathr-test saves with a stored `season_two_day` keep their old start (no days off).
- Proof round 3: fmt ✅, build ✅ (no warning), tests ✅ 1229, clippy clean except pre-existing `double_must_use`.

- Round 4 (feedback): `--animation` (feature `dev-date`, like `--today`): plays The End, holds 3 s, plays Saison 2, holds 3 s, quits (`season_scene::replay`). Enter/Esc/Space completes a scene then skips the hold; q / Ctrl-C quit. Runs before config, save, geolocation, weather: save untouched. Renderer setup factored into `open_renderer()` in main.rs. Tests: help + parse with dev-date, unknown without. Proof: fmt ✅, build ✅ (both), tests ✅ 1230 / 1240 with dev-date.

- Round 5 (feedback): scenes redrawn from the proto. The End = A2 « Gaston s'en va au couchant » (9 s): Facteur rides across a setting sun towing « < THE END · SAISON 1 > », Lettres fly behind, then « The End » + « Saison 1 ». Saison 2 = B1 « Lever de soleil » (8 s): stars fade, sun rises over the hills, « Saison 2 » comes down, « · le village se réveille · ». Pure frame functions on a 78×22 grid, centred, clipped when smaller; 30 fps; `RIDER` made pub in postman.rs. Proof: fmt ✅, build ✅ (both), tests ✅.

- Round 6 (feedback): both scenes full screen. 78×22 stays the reference layout: columns scale by w/78, rows by h/22; sun radius and rays scale with height; Gaston crosses the real width in 9 s; star count by area; glyphs and texts unscaled, centred; footer on the last row; resize redraws. Identical frames at 78×22 checked against round 5. Proof: fmt ✅, build ✅ (both), tests ✅.

- Round 7 (feedback): A2 slower: Gaston + banner cross the real width in 17 s (speed (w+44)/17 col/s), sun/Lettres/wheels slowed alike; The End from 17.3 s, « Saison 1 » 18.7 s, scene 20 s. Subtitles « Saison 1 » and « le village se réveille » in a 4-row figlet lettering, bold, orange, on a cleared box; fallback to one bold line when it doesn't fit (« le village se réveille » needs ≥ 94 columns). Renderer cells gain a bold flag (`render_bold_char`). Proof: fmt ✅, build ✅ (both), tests ✅.

## Review

## Verification

manual validation — not run by agent (no surface, never `cargo run`)

## Feedback

- 2026-12-17: le Facteur va trop vite, sous-titres saison 1 et 2 petits et peu lisibles. → fait, round 7.

- 2026-12-17: les animations doivent être en plein écran. → fait, round 6.

- 2026-12-17: animations trop sobres → proto de 5 propositions chacune, choix A2 + B1. → fait, round 5.

- 2026-12-17: `weathr-test --animation` joue la fin de la saison 1, attend 3 s, puis l'ouverture de la saison 2. → fait, round 4.

- 2026-12-17: Badges « Lettres saison 1 » / « Lettres saison 2 », Badges saison 2 cachés avant la saison 2, animations The End saison 1 et ouverture saison 2, 2 jours de congé de Gaston avec date de retour. → fait, round 3.

- 2026-12-17: allonger aussi les 40 Cartes postales de la saison 1 (4–6 lignes), mêmes villes, même ordre. → fait, round 2.
