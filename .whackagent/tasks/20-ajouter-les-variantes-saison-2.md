---
issue: 20
status: to-test
wiki: [[animation]], [[mail]]
note: "Découpé de #8 : variantes au jardin des 12 choix saison 2, sur les choses de la saison 1"
created: 2026-10-26
---

## Context / Decisions

> Découpé de #8 : variantes au jardin des 12 choix saison 2, sur les choses de la saison 1

- Sprint **Saison 2**. Blocked by #8: the 12 season 2 choices and their answer ids.
- **Every season 2 choice shows somewhere**, like season 1. Split by target:
  - ruche, Potager → #9
  - hens, goat → #10
  - everything already in the garden in season 1 (Habitants, Arbre, house, well, bench, props…) → this task
- **Which choice targets what** comes from #8: its `## Implementation` lists each choice id and its target. Read it first.
- **No spoilers**: task, PR and commits name choice ids, never the story.
- Same mechanism as season 1: new `Choices` flags built from answers (`Choices::from_answers`, `src/animation/lore.rs`), read by the drawing code.
- Variant shows from the moment the answer is given, not by Jour de jeu (same as season 1, kept by #13). Unanswered → default look.
- Forced modes (`--demo`, `--simulate`, …): default look.
- Out of scope: variants on ruche, Potager, hens, goat; new garden things.

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` all green.
- [ ] Every season 2 choice id targeting a season 1 thing maps to a `Choices` flag (test, like the season 1 mapping).
- [ ] Each such choice: answer `1` and answer `2` give two different looks of its target in the garden.
- [ ] Unanswered: target keeps its season 1 look.
- [ ] Season 1 variants unchanged.

## Implementation

stacked on: wa/8-ajouter-les-lettres-saison-2 @ e15cac5

- Only `src/animation/lore.rs`. Flags in `Choices::from_answers`: `bench_green` = bench 1 · `flag_skull` = flag 1, `flag_bee` = flag 2 · `garland_yellow` = garland 1 · `vane_rooster` = vane 1, `vane_bee` = vane 2.
- Looks: bench 1 DarkGreen (2 / none: season 1 wood). Flag: none = no flag; answered = 2-row pole above the treehouse roof (x+7), cloth white `X` (1) or yellow `8` (2). Garland 1: night lights Yellow/DarkYellow (2 / none: season 1 multicolor). Vane: rooster red `(o>`/`<o)` (1), bee yellow `=8>`/`<8=` (2), none grey arrow; follows the wind.
- Pure helpers `bench_paint`, `treehouse_flag`, `garland_light`, `vane_sprite` feed drawing and tests.
- Forced modes: flags come from `progress.answers`, same path as season 1.
- Not drawn: vane night behaviour from its Échos (same for both answers).
- Glyphs provisional (no options step in autopilot). Glossary: girouette, banc, guirlande, drapeau missing.
- Proof: fmt ✅, build ✅, tests ✅ 1231, clippy clean except pre-existing `double_must_use`.

## Review

## Verification

manual validation — not run by agent (no surface, never `cargo run`)

## Feedback
