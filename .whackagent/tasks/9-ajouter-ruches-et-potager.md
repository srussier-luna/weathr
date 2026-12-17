---
issue: 9
status: to-test
wiki: [[scene]], [[animation]], [[mail]]
note: "Découpé de #3. Ruches de Nadia et Claire près du verger, potager qui pousse au fil des Lettres."
created: 2026-10-26
---

## Context / Decisions

> Ruches de Nadia et Claire près du verger, potager qui pousse au fil des Lettres.

- Sprint **Saison 2**. Blocked by:
  - #8: the season 2 Lettres that introduce ruche and Potager, and the choices whose answers pick variants.
  - #13: both appear as `StoryEvent::Arrival` beats, on the Jour de jeu of the Lettre that explains them.
  - #21: the scene switch used by the Potager scene.
- **No spoilers**: arrival days and variants come from the Lettres #8 writes. Task, PR and commits never summarise them.
- **Ruche in your garden**, a gift from Nadia and Claire.
  - Placed between the extra pine and the pond. No extra pine (narrow terminal) or no room → no ruche.
  - 2–3 bees fly around it: day only, no rain, no snow, not in winter. Same guards as the butterflies.
  - Nadia and Claire's own rucher belongs to the fête scene (#11), not here.
- **Potager = its own scene**, reached through the Lieux menu of #21 (`m`, `Esc` back to the garden). Not drawn in the garden.
  - Listed in the Lieux menu only from the Potager's Arrival.
  - **Top-down view at an angle** (~45°): beds seen from above, receding slightly. Not the garden's side view.
  - **No sky** (Place without sky, #21): no sun, moon, stars or shooting stars. Real weather still shows: rain and snow fall over the beds, day/night light on the ground.
  - **9 empty Carrés** (3 × 3 tilled beds) from the Potager's Arrival. No growth by Jour de jeu: sowing, watering, growth and harvest are #44 (grill 2026-10-26).
  - **Real seasons** on top: winter → bare, mulched beds.
- **Variants**: season 2 answers (#8) about ruche or Potager change their look here (`Choices`). Unanswered → default variant.
- Forced modes (`--demo`, `--simulate`, …): ruche and Potager present (Potager with its 9 empty Carrés).
- Out of scope: hens and goat (#10), other season 2 garden variants (#20), fête scene (#11).

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all green.
- [ ] Before the ruche's Jour de jeu: no ruche. From that day's `courrier.heure`: ruche between the extra pine and the pond (`--day`).
- [ ] Narrow terminal with no extra pine: no ruche, no crash.
- [ ] Ruche present, summer day, clear sky: bees fly around it. Night, rain or winter: no bees.
- [ ] Before the Potager's Arrival: Potager not in the Lieux menu (`m`).
- [ ] After: `m` → Potager opens the scene, seen from above at an angle, no sky; `Esc` returns to the garden.
- [ ] Potager, rain: raindrops over the beds. Night: ground darker.
- [ ] Potager after its Arrival, summer: 9 empty tilled Carrés (3 × 3), whatever the Jour de jeu.
- [ ] Potager in winter: bare mulched beds.
- [ ] Each season 2 answer about ruche or Potager shows its variant; unanswered → default.

## Implementation

stacked on: wa/8-ajouter-les-lettres-saison-2 @ deeec9f

- Arrival story days (shifted by `SeasonTwo`, via village ARRIVALS): Potager 66, Ruche 79 (= `hive` echo_letter), bordure (`fence`) 97, épouvantail (`scarecrow`) 110. Test in village.rs checks them against `season_two::CHOICES`. Decision: bordure and épouvantail appear with their Lettre, not with the Potager.
- Variants in `Choices`: `blue_hive` = hive 2, `lavender_hedge` = fence 2, `pinwheels` = scarecrow 2. Unanswered or 1 → default. `seeds` not drawn: sowing is #44, beds stay empty.
- Ruche: `src/animation/hive.rs`, box 7×4, centered between pine end +1 and first water −1 (`hive_x`). No pine or no room → no Ruche, no bees. Shows from ~181 columns (≥ 201 with the big house). May overlap the Fête des voisins table (one day a year), not handled.
- Bees: 2–3 golden `*` orbiting. Guard `WeatherConditions::is_dry_day` (day, no rain/storm/snow, not winter), now shared with butterflies and balloon.
- Potager: `src/scene/potager.rs`, `Place::Potager`, no sky, top-down 3×3 Carrés (back row smaller), between top and bottom bars. Night → RGB halved. Winter → mulch `%#;,`. Rain/snow from the foreground layer. `[Bed; 9]` (`Bed::Empty`) for #44 to extend.
- Forced modes without `--day`: Ruche + Potager present (`with_hive_and_potager`), no bordure/épouvantail.
- Refactors, same behavior: `decorations::pine_x`, `River::left_bank_below`.
- Lieux key is `p` (#21); task text and glossary say `m`.
- Glossary: Carré has no code name → `Bed` / `BedFrame`, row to add.
- ASCII designs picked without the 2–3 options step (autopilot): to validate.
- Proof: fmt ✅, build ✅, tests ✅ 1257. Clippy: pre-existing `double_must_use` (src/weather/provider.rs:23) + `dead_code` warning on `VILLAGE_LETTER_COUNT` from #8 (bin target) — #8's, not touched here.

## Review

## Verification

manual validation — not run by agent (no surface, never `cargo run`)

## Feedback
