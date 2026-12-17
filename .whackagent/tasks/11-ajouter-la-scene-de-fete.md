---
issue: 11
status: to-test
wiki: [[scene]], [[animation]], [[mail]]
note: "Découpé de #3. Jours 119 et 120 : la scène montre la maison de Nadia et Claire (verger, ruches, stands, lampions) au lieu de ton jardin ; Sam arrive par surprise. Après la fête, une touche permet d'y retourner."
created: 2026-10-26
---

## Context / Decisions

> Jours 119 et 120 : la scène montre la maison de Nadia et Claire (verger, ruches, stands, lampions) au lieu de ton jardin ; Sam arrive par surprise. Après la fête, une touche permet d'y retourner.

- Sprint **Saison 2**. Blocked by:
  - #8: the season 2 Lettres announcing the fête (days 119–120).
  - #21: the scene switch.
  - #4 and #10: Habitants (season 1 and 2) come to the fête.
  - #14: `--day`, used by the acceptance criteria.
- **No spoilers** beyond what is written here: details of the fête come from #8's Lettres.
- **Fête scene** = Nadia and Claire's house: verger, their rucher, stands, lampions.
- **Jours de jeu 119 and 120**: weathr opens on the fête scene instead of the garden, from `courrier.heure`.
  - `Esc` goes back to the garden. The Lieux menu (`m`, #21) lists the Fête du miel, only on these two days.
- **After day 120: no way back.** The scene leaves the Lieux menu. Overrides the 23/10 note ("une touche permet d'y retourner").
- **Guests**: Nadia, Claire, the Voisins of the Lettres, and every Habitant already arrived.
- **Sam**: absent on day 119. Present from the start of day 120, with a suitcase.
- **Real weather**: same sky as the garden. Rain → stands under tarps. Night → lampions lit.
- Forced modes (`--demo`, `--simulate`, …): no fête unless `--day` 119/120.
- Out of scope: season 3, Badge for the fête, Nadia and Claire's house outside the fête.

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all green.
- [ ] `--day 118`: weathr opens on the garden, Fête du miel not in the Lieux menu.
- [ ] `--day 119`: weathr opens on the fête scene: house, verger, rucher, stands, lampions; Nadia, Claire, Voisins, arrived Habitants; no Sam.
- [ ] `--day 120`: same scene, Sam present with a suitcase.
- [ ] Day 119 or 120: `Esc` → garden; `m` → Fête du miel → back to the fête.
- [ ] `--day 121`: garden, Fête du miel not in the Lieux menu.
- [ ] Day 119, rain: stands under tarps. Night: lampions lit.

## Implementation

stacked on: wa/10-ajouter-poules-et-chevre @ 760b653

- `src/scene/honey_fair/` (mod: `FairDay`, `Fair`, `STORY_DAYS`, layout, stands, tarps, lampions, render · guests.rs). `Place::HoneyFair` « Fête du miel », sky shown, `PlaceContext.fair_day`, `place::opening()` opens it at launch on fair days.
- Days = story 119/120 mapped by `SeasonTwo` (save start 101 → 159/160). `--day 119/120` → fête; `--simulate`/`--demo` without `--day` → none.
- Layout: back row house (owl on roof), verger (≤ 3 `Tree`), rucher (≤ 3 Ruches from #9), stands honey/cakes/fish with Nadia, Rose, Paulo; lampions over the row. Front row: Claire, Odile, Léo, Gaston, arrived Habitants (+ Bébé renne if adopted), Sam with suitcase on day 120. Narrow → optional pieces drop, Sam kept. Widths 60–300 tested.
- Weather: rain/storm → tarps; lampions paper by day, lit at night.
- Not drawn: Jeanne, Marcel. Running weathr into day 119 doesn't switch by itself; the Lieux menu offers it.
- Sprite constants made pub for reuse (neighbours_party, hive, dog, duck, frog, squirrel, reindeer, farmyard, cat `EARS`/`FACE`, owl `HEAD`/`BODY`, snail `draw`). `tree::LIGHTS` pub.
- Lieux key `p` (#21), task says `m`. Glossary: Fête du miel code name `HoneyFair` to add. Wiki scene.md not updated. ASCII art provisional.
- Proof: fmt ✅, build ✅, tests ✅ 1332. Clippy: pre-existing `double_must_use` + `VILLAGE_LETTER_COUNT` (fixed on #8 round 2).

## Review

## Verification

manual validation — not run by agent (no surface, never `cargo run`)

## Feedback
