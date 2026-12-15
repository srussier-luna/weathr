---
issue: 46
status: review
wiki: [[mail]], [[render]], [[architecture]]
note: "On va aussi ajouter un système d'inventaire pour gérer nos objets"
created: 2026-10-26
---

## Context / Decisions

> On va aussi ajouter un système d'inventaire pour gérer nos objets

- Sprint Saison 2. Blocks #44 (outils des Voisins) and #45 (graines de l'oiseau): they add their items and actions on top.
- **Scope**: only items that are *used* (graines, outils, broche…). The 25 garden Objets, Bouteilles and chest souvenirs stay in the Album, unchanged.
- No item can be obtained in game yet: #46 ships the storage, the catalog, the screen and the key. Obtaining items is #44 / #45.
- **Catalog**: new module `src/inventory.rs` — static list of item definitions (id, name, one-line description, optional action), in display order. Ships with one item: `graines-radis` « Graines de radis », description in the village voice (per `{conventions}/wording.md`), no action yet. Seeds are per vegetable (#44 grill): #44 adds the other seeds, vegetables and tools.
- **Storage**: `Progress.inventory: BTreeMap<String, u32>` (`#[serde(default)]`, old saves keep loading). Quantity 0 → entry removed. Ids not in the catalog → not shown, kept in the save.
- **Screen Inventaire** (`Overlay::Inventory`, view next to `album_pages` in `src/views.rs`):
  - Key `i` / `I` opens and closes it; `Esc` closes.
  - One line per held item, catalog order: name + quantity (`Graines de radis ×3`), description under the selected one or beside it — match the Album box style.
  - `↑` / `↓` move the selection.
  - `Entrée` → the item's action; no action yet → one line in the box: « Ça servira bien un jour. »
  - Footer like the Album: `[↑] [↓] choisir  [Entrée] utiliser  [i] ou [Echap] fermer`.
- **Empty**: key `i` does nothing and is absent from the Aide until the first item is held. Then Aide shows `[i] inventaire`.
- Manual test (weathr-test): add `"inventory": {"graines-radis": 3}` to `progress.json`.

## Acceptance criteria

- [ ] `cargo fmt --check`, `cargo test` green.
- [ ] Old `progress.json` without `inventory` loads; inventory empty; `i` does nothing; Aide has no `[i]`.
- [ ] `progress.json` with `"inventory": {"graines-radis": 3}` → Aide shows `[i] inventaire`; `i` opens the box with `Graines de radis ×3` and its description; `i` or `Esc` closes it.
- [ ] With two held items (unit test, catalog extended in the test), `↑` / `↓` move the selection.
- [ ] `Entrée` on Graines de radis → « Ça servira bien un jour. » in the box.
- [ ] Unknown id in `inventory` → not shown, still in `progress.json` after a save.
- [ ] Unit tests: add / remove quantities (0 removes the entry), catalog order, inventory view lines.

## Implementation

- Branch restarted from `v2` (the old `wa/46-…` branch was far behind); spec copied as is.
- `src/inventory.rs`: `ITEMS`, `held` (catalog order, hides unknown ids and 0), `add` / `remove` (0 removes the entry, unused until #44 / #45), `selection_after`, `view`.
- `Progress.inventory`, `Overlay::Inventory { selected, is_used }`, key `i`/`I` (`toggle_inventory`), `↑`/`↓` in `scroll`, `Entrée` in `press_enter`, `[i] inventaire` in the Aide when something is held.
- Tests: catalog order, unknown ids, add/remove, selection, view lines, « Ça servira bien un jour. », old save without `inventory`, unknown id kept after a save, Aide line.
- Description of Graines de radis: « Une pincée de petites graines rondes. Ça pousse vite, paraît-il. » (to review).

## Review

## Verification

## Feedback
