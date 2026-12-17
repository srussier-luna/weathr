# Scene

`src/scene/` draw **static landscape**: mountains, ground, river, house, trees, fence, mailbox. No animation state; all recomputed from terminal size each frame. Moving things in [[animation]].

## Shape

- `WorldScene` (`src/scene/mod.rs:13`) — owns `House`, renders in order: mountains → ground → river → house → decorations. Called once per frame from `App::run`, between sky and garden layers (see [[architecture]]).
- `WorldScene::GROUND_HEIGHT = 7` (`src/scene/mod.rs:22`) — horizon is `height - 7`. Every layer (sun, rain spawn, garden) derives positions from it.
- `update_size` rebuilds house on resize; no other mutable state.

## Pieces

- **House** (`src/scene/house.rs:111`) — `Small` or `Large` ASCII by terminal size (≥170×32 for large). `x_on` centres it, then shifts left to leave room for tree. Exposes anchor points used by other modules: `chimney_offset`, `roof_perch`, `big_window`, `peak`, `porch_*`, `door_x`. Animals and lore position off these. `windows` (centre of every `[`…`]` on wall rows of the shown sprite: 8 small, 19 large) + `eave_row` (`~~~` row) → Fête de la musique notes ([[animation]]). Window lights switch off one by one at night, seeded by row/column (`window_color`, `src/scene/house.rs:320`).
- **Mountains** (`src/scene/mountains.rs:23`) — deterministic ridge from width + horizon (no RNG). Snow caps when snowing or winter. River reuses `ridge_tops`.
- **River** (`src/scene/river.rs:43`) — flows from summit near pond down to horizon, as list of `Stretch`es. Freezes (`=`) in winter. `is_water` and `stretch(i)` let duck, frog, drifting Bouteilles follow it.
- **Tree** (`src/scene/tree.rs:35`) — `Tree::fit` picks tallest tree fitting left of house, or none. Seasonal foliage; fir in December/winter, lights + presents at Christmas.
  - Grows with the Jour de jeu (`Growth::on_day`): `Baby` day 1 (height 5, `_||_`), `Third` day 4, `TwoThirds` day 8, `Full` day ≥ 12. `Tree::grown` keeps the young tree centred on the full tree's trunk; `House::x_on` still uses the full size, so the house never moves. App pushes the stage by setter (`set_tree_growth` on scene + animations) at launch and at each rollover; forced modes (`--demo`, `--simulate`, Fêtes, `--night`) always `Full`.
- **Bunting** (`src/scene/bunting.rs`) — Fête des voisins only: `▼` pennants every 2 columns on the eave row (`House::eave()`), from the roof's left edge to the right screen edge, colours cycling; the eave's own `~` show between pennants over the house, a grey `-` string beyond. Drawn right after the house, before Decorations.
- **Decorations** (`src/scene/decorations.rs:52`) — fence right of house, mailbox left of tree, extra pine on wide terminals. Once the secret is unlocked: **Boîte violette** (`.--.` / `|__|`) sitting centred on the yellow mailbox (`violet_mailbox_at`, `:31`, `VIOLET_MAILBOX_WIDTH`), where the Arcano-Facteur drops Arcanes ([[animation]]).
- **GardenPlan** (`src/scene/decorations.rs:20`) — tree + mailbox placement. Embedded in `GardenLayout` (`src/animation/garden.rs:9`) so Facteur stops at mailbox drawn here.

## Places — `src/scene/place.rs` (#21)

`Place` = where the player looks. Only `Garden` ships; `Meadow` (sky) and `Cellar` (no sky) exist under `#[cfg(test)]` to test the mechanism. A place declares `name`, `shows_sky`, `is_available(&PlaceContext { day, unlocks })`. `App.place` + `App::go_to` (sets `AppState.place_label`, shown as its own muted line in the Barre du haut outside the garden).

- Frame (`App::run`): away from the garden, the garden layers still run then `renderer.clear()` (Facteur, Bouteilles keep their schedule unseen); sky (`render_background`) only if `shows_sky`; then the place's scene (garden = scene + smoke + `render_garden`); weather foreground, Barres, overlays everywhere. A place no longer available → back to the garden (`settle_place`).
- Lieux menu: `p` → `Overlay::Places { selected }` (opens on the current place, marked « (ici) »), `↑`/`↓`, `Entrée` goes. Only the garden available → `p` ignored and no `[p]` in the Aide. `Esc` closes a window first, else back to the garden (`after_escape`). `r` only in the garden. Shooting-star Badges only where the sky is drawn (`sees_sky`).
- New place (#9 Potager, #11 Fête du miel) = one variant + name + availability + sky flag + its arm in the `match self.place` of `App::run`.

## Invariants

- Layout = pure function of `(width, height)`. Scene and garden must compute same `House`/`GardenPlan`; both call `House::for_terminal` + `x_on` independently, so placement changes must stay consistent in both.
- Solid house rows (walls, base) paint spaces between first and last glyph (`src/scene/house.rs:250`). This hides mountains behind house. Draw order alone not enough, since spaces normally transparent.
- `Holiday` (see [[animation]]) only changes looks here: snow caps, frozen river, fir.

## Gotchas

- Most `draw` helpers skip `' '`, so blank cells see-through. Use `draw_solid` or explicit spaces when something must occlude what's behind.
- Small terminals: `Tree::fit` and `mailbox_x` can be `None`. Readers (Facteur, lore) must handle missing case.