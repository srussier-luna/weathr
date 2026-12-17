---
issue: 44
status: to-test
wiki: [[mail]], [[animation]], [[weather]], [[render]]
note: "dans la saison 2 ajouter aussi la gestion du potager avec des voisins qui donnent des outils ; le Potager doit amener des badges, action d'arroser, la pluie arrose aussi"
created: 2026-10-26
---

## Context / Decisions

> dans la saison 2 ajouter aussi la gestion du potager avec des voisins qui donnent des outils
> Le potager doit amener des badges, action d'arroser, la pluie arrose aussi

- Sprint **Saison 2**. Blocked by:
  - #9: the Potager scene (Lieux menu `m`, top-down view, real weather, winter rest). #9 no longer grows the Potager by Jour de jeu: it opens with 9 empty beds; growth is this task.
  - #46: the Inventaire (seeds, tools and vegetables live there).
- Seeds come from the bird (#45). The Voisin's help (help offer after 3 days, take-over at 30 %, « J'ai arrosé ton potager » when the Boîte is full) is a separate task, blocked by this one.
- **No spoilers**: which Voisin gives the tools and when come from the season 2 Lettres (#8).
- **9 Carrés** in the Potager scene (3 × 3 beds in #9's view).
- **Controls** (Potager scene only):
  - Arrows → select a Carré (visible highlight).
  - `Entrée` → the action of the moment: empty → sow (small list of held seeds, `↑`/`↓` + `Entrée`, `Esc` cancels) · planted → water · ripe → harvest.
  - `o` → « s'occuper du Potager »: water every plant, harvest every ripe one, sow free Carrés with held seeds (most-held seed first).
  - Keys shown in the scene footer / Aide only while in the Potager.
- **Tools** (Inventaire, #46): Arrosoir needed to water, Transplantoir needed to sow. Both given when the Potager opens. Without the tool the action is not offered (`o` skips it too).
- **Seeds per vegetable**: radis, salade, petits pois, tomate, courgette, haricot — one seed item per vegetable (`graines-<légume>` ids) and one vegetable item each, in the Inventaire catalog.
- **Jour de plante** = a day weathr is opened (first launch of the day). Days the app stays closed do not count: holidays never kill plants.
  - Growth: a plant is ripe after **5** watered Jours de plante.
  - Water: watering covers the current Jour de plante. **3** Jours de plante without water → **fanée** (drawn wilted, growth paused). Watering a fanée plant revives it, growth resumes.
  - **3** more Jours de plante fanée without water → **morte**: the Carré frees, seed lost.
- **Rain waters**: real rain (Open-Meteo, current conditions or the day's precipitation) on a Jour de plante waters every plant of that day.
- **Seasons**: sow, water and grow in spring and summer. Autumn: no sowing, remaining plants can still ripen and be harvested. Winter: Potager asleep (#9), no plant, nothing counted.
- **Harvest** → 1 vegetable of that kind into the Inventaire, Carré frees.
- **Badges** (new, Badge table):
  - Première récolte — first vegetable harvested by the player.
  - Main verte — all 9 Carrés planted by the player at the same time.
  - Merci la pluie — a plant watered by real rain.
  - Potager complet — each of the 6 vegetables harvested at least once.
- Save: Carrés (seed, sown by, Jours de plante watered, days without water, state), last Jour de plante date — in `Progress`, `#[serde(default)]`.
- Forced modes (`--demo`, `--simulate`, …): Potager shown, no Jour de plante counted, no Badge.
- Wording: `{conventions}/wording.md` — village voice for item descriptions; footer keys short.

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo test` green.
- [ ] Potager open, spring, Arrosoir + Transplantoir + `graines-radis` held: arrows move the highlight over 9 Carrés; `Entrée` on an empty one lists held seeds; picking radis sows it, seed count −1.
- [ ] `Entrée` on a planted Carré waters it; `o` waters all, harvests ripe ones, sows free Carrés with held seeds.
- [ ] Without Arrosoir: no water action, `o` doesn't water. Without Transplantoir: no sow action.
- [ ] 5 watered Jours de plante → ripe; `Entrée` harvests: radis +1 in the Inventaire, Carré free.
- [ ] 3 Jours de plante without water → fanée (drawn wilted, no growth); watering → back to normal; 3 more without water → morte, Carré free.
- [ ] Days weathr stays closed don't count (no wilting after a week away).
- [ ] Rain on a Jour de plante → all plants count as watered.
- [ ] Autumn: no sowing; existing plants still ripen and harvest. Winter: no plant, nothing counted.
- [ ] Badges Première récolte, Main verte, Merci la pluie, Potager complet awarded on their conditions, not in forced modes.
- [ ] Unit tests: Jour de plante counting, growth / fanée / morte transitions, rain watering, `o` order, badge conditions.

## Implementation

stacked on: wa/9-ajouter-ruches-et-potager @ fbed732

- Logic `src/potager/` (mod, bed, tending, vegetable), no drawing. Drawing `src/scene/potager/` (mod, plant), moved from #9's `potager.rs`.
- Jour de plante = first run on a calendar day, closed when the next starts (a week away = one day). Watered → +1 watered; else +1 dry. Ripe at 5 watered; fanée at 3 dry; morte at 6 dry (Carré freed). Watering revives a fanée plant. Ripe plants never wilt.
- Seasons: winter = `holiday.is_winter` (Dec–Feb): first winter Jour de plante clears every bed. Autumn: no sowing, growth goes on.
- Rain: current Open-Meteo condition (`is_raining`, online), checked every frame. No daily precipitation fetch.
- `o`: water, harvest, sow (most-held seed first). Freshly sown not watered in the same press.
- Tools: Arrosoir + Transplantoir added once (`has_received_tools`) on first frame after `unlocks().potager`, no toast, no Voisin named.
- Seeds: no source until the bird (#45). Nothing gives seeds yet.
- Forced modes: no tools, Jour de plante, rain watering or Badge. `--day`: tools in memory to test sowing.
- Badges: `first_harvest` Première récolte, `thanks_rain` Merci la pluie (Commun), `green_thumb` Main verte (Rare), `full_potager` Potager complet (Épique). Risk: locked Badge names visible to season 1 players (spoiler).
- Barre du bas in Potager: `[Entrée] Semer/Arroser/Récolter` when possible, `[o] S'occuper` (not in winter); `[r]` hidden there. Aide lines only in Potager.
- Drawing: selected Carré yellow planks, watered soil darker, sprouts `, v Y`, fanée dull yellow `,`, ripe glyph per vegetable. Provisional (no 2–3 options step in autopilot).
- Inventaire: 14 new items (tools, 6 seeds, 6 vegetables), village-voice descriptions to review. Sowing window « Semer ».
- Save: `Progress.potager` (`#[serde(default)]`): beds, `last_plant_day`, `has_received_tools`, harvested, rain flag. Old saves load empty (tested).
- Glossary to add: Arrosoir, Transplantoir, vegetables (`Vegetable`), fanée (`Stage::Wilted`), Jour de plante (`begin_day`, `last_plant_day`). Wiki not updated.
- Proof: fmt ✅, build ✅, tests ✅ 1324. Clippy: pre-existing `double_must_use` + `VILLAGE_LETTER_COUNT` warning (fixed in #8 round 2, comes with the next rebase).

- Round 2 (feedback): rebased on #9 over the new #8 (one import conflict in app.rs resolved). The 4 Potager Badges wrapped in `in_season_two(...)` (#8 mechanism): hidden from list and totals until the save's season 2 starts. Test `test_potager_badges_stay_hidden_until_season_two_starts`; 7 count assertions adjusted (−4 in season 1). Proof: fmt ✅, build ✅, tests ✅ 1331.

## Review

## Verification

manual validation — not run by agent (no surface, never `cargo run`)

## Feedback

- 2026-12-17: ne pas afficher les Badges de la saison 2 tant qu'elle n'a pas commencé. → fait, round 2.
