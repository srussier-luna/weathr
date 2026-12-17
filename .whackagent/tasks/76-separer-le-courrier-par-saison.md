---
issue: 76
status: review
wiki: [[mail]]
note: "un onglet par saison dans le Courrier. Au début d'une nouvelle saison, c : on cache le courrier des saisons précédentes ; l : un onglet pour passer d'une saison à une autre."
created: 2026-12-15
---

## Context / Decisions

- 2026-12-15, scope reviewed with Salomé: the Arcanes tab (#114) and `c` limited to today's Lettres (#105) already cover part of the note.
- Salomé: « que pour les lettres, dans Lettres on ajoute une deuxième ligne d'onglets saison 1 saison 2 ».
  - Only the Lettres tab splits. Cartes postales, Archives, Recettes, Gazettes, Avent, Arcanes unchanged.
  - Season = Jour de jeu of the entry: 1–60 season 1, 61+ season 2.
  - Second row « Saison 1  Saison 2 » only once a season 2 Lettre is read; before, the Courrier looks as today.
  - Lettres opens on the latest season. `[1]` / `[2]` switch season (footer says so only when the row shows). `←` / `→` keep moving along the first row.

## Acceptance criteria

- [x] `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` green.
- [x] Only season 1 Lettres read: Courrier unchanged, no second row (test).
- [x] Season 2 Lettre read: Lettres opens on « [Saison 2] », second row shown, `[1]` shows season 1 Lettres only (test).
- [x] `←` / `→` from either season reach the next tab; `[1]` / `[2]` do nothing outside Lettres (test).
- [x] Rereading from a season (`←` / `→` in the Lettre) stays in that season (tab carries the season).

## Implementation

- `tabs.rs`: `Season { One, Two }` (`Season::of(day)`, `SEASON_LENGTH` = 60), `Tab::Letters(Season)`, `holds((day, entry))`, `letter_seasons`, `season_tab`, `same_slot` (one Lettres slot in the first row, opening on the latest season).
- `views::index_view`: `season_bar` under the tab bar, `SEASONS_INDEX_FOOTER`.
- `App::press_number`: in the Courrier, `1` / `2` → `season_tab`.
