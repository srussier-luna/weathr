---
issue: 10
status: to-test
wiki: [[animation]], [[scene]], [[mail]]
note: "Découpé de #3. Nouveaux Habitants, arrivée comme #4 (à la lecture de leur 1re Lettre)."
created: 2026-10-26
---

## Context / Decisions

> nouveaux Habitants de la saison 2

- Sprint **Saison 2**. Blocked by:
  - #8: the season 2 Lettres that introduce them (names, days) and the choices whose answers pick variants.
  - #4: Habitants arrive by Jour de jeu (`StoryEvent::Arrival`), not by reading. Hens and goat use the same mechanism.
  - #9: the Potager scene they also live in.
- **No spoilers**: names, arrival days and variants come from #8's Lettres. Task, PR and commits never summarise them.
- **3 hens and 1 goat**, new Habitants.
  - Each arrives on the Jour de jeu of the Lettre that introduces it. Before: absent from both scenes.
  - Players updating late: Habitants already due are present at once (same as #4).
- **Present in both scenes at once**: garden and Potager each draw the same hens and goat.
- **Garden**: right of the fence. Poulailler and goat shelter behind the fence. No room → not drawn, no crash.
- **Potager**: drawn in its top-down view (#9): hens peck between the beds, goat beside them, their shelters seen from above.
- **Shelters**: hens in the poulailler, goat in its shelter at night, in rain and thunderstorm (like Biscuit's doghouse). Outside otherwise, snow included.
- **Variants**: season 2 answers (#8) about hens or goat change their look (`Choices`). Unanswered → default.
- Forced modes (`--demo`, `--simulate`, …): every hen and the goat present.
- Out of scope: ruche, Potager growth (#9), other garden variants (#20).

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all green.
- [ ] Before a hen's or the goat's Jour de jeu: absent from garden and Potager. From that day's `courrier.heure`: present in both (`--day`).
- [ ] Late player past every arrival day: 3 hens and the goat at once.
- [ ] Garden, clear day: hens and goat right of the fence, poulailler and shelter behind it.
- [ ] Narrow terminal: no hens, goat or shelters drawn, no crash.
- [ ] Potager, clear day: same hens and goat visible.
- [ ] Night, rain or thunderstorm: hens in the poulailler, goat in its shelter, in both scenes. Snow by day: outside.
- [ ] Each season 2 answer about hens or goat shows its variant; unanswered → default.

## Implementation

stacked on: wa/9-ajouter-ruches-et-potager @ 81516c2

- `src/animation/farmyard/` (mod, hen, goat, roamer). `Thing::Hens` story day 72, `Thing::Goat` 82 (first Lettre of each, shifted by `SeasonTwo`); test against `season_two::LETTERS`. Poulailler arrives with the hens.
- Garden: shelters sit just above the fence (Poulailler 7 + shed 6 = fence 13 cols, compile-time check). Animals roam from fence end +1 to 1 col before water. < 16 cols free → nothing drawn: shows from ~160 cols.
- Potager (#9 view): Poulailler, shed, goat on grass left of the Carrés; hens in the aisles. No room → nothing.
- Shelters: `WeatherConditions::is_shelter_time()` (night, rain, storm), shared with the dog. Eyes in the openings in the garden. Snow by day → outside.
- One source for both scenes: `Roamer` keeps position as a share of the path, each scene maps it. Update in `render_garden` (runs off-garden too), Potager calls `render_potager_farmyard`.
- Forced modes: `with_every_habitant` / `without_habitants` include hens + goat.
- Variants: `coop` 1 red / 2 green / none wood grey roof · `rooster` 1 = extra rooster / else 3 hens · `goat_bell` 1 golden bell / 2 pink ribbon / none · `goat_rope` 1 tied to the pine (12-col rope, garden only) / 2 free over the whole garden / none right of the fence.
- Glossary to add: goat shed (`SHED`). ASCII art provisional.
- Proof: fmt ✅, build ✅, tests ✅ 1294. Clippy: pre-existing `double_must_use` + `VILLAGE_LETTER_COUNT` (fixed on #8 round 2).

## Review

## Verification

manual validation — not run by agent (no surface, never `cargo run`)

## Feedback
