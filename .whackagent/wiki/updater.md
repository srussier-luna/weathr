# Updater and CLI

weathr self-update from own git checkout: no release channel, no download.
Assumes binary built from local clone of this fork.

## Install — `install.sh` (#188)

One command for new players (Mac + Linux): `curl -fsSL https://raw.githubusercontent.com/srussier-luna/weathr/main/install.sh | bash`. Whole script in `main` so bash reads it all before running. Order: git missing → stop with the command (Mac `xcode-select --install`, Linux paquet `git`) · `~/.weathr` exists → refuse « déjà installé » (nothing touched) · no `cargo` → rustup `-y`, then `${CARGO_HOME:-$HOME/.cargo}/env` · HTTPS clone `-b main` into `~/.weathr` (this clone is the `SOURCE_DIR` updates use) · `cargo build --release` · copy to `~/.local/bin`. A `trap` deletes the clone on failure or Ctrl-C until the copy, so a rerun is never refused without a binary; build failure says to install a C compiler. PATH: adds `export PATH="$HOME/.local/bin:$PATH"` once (`grep -qxF`) to `~/.zshrc` (zsh), `~/.bashrc` (Linux bash), or on Mac bash the first of `~/.bash_profile`/`~/.bash_login`/`~/.profile` (else `~/.bash_profile`). README Installation mirrors it.

## How it works — `src/updater/`

`mod.rs` (flow) · `forced.rs` (Mise à jour forcée) · `progress.rs` (loader) · `banner.rs` (banner).

- `SOURCE_DIR = env!("CARGO_MANIFEST_DIR")` (`mod.rs:16`) — repo path **baked in at compile time**. Move or delete clone → updates silently disabled.
- `offer_update` (`mod.rs:21`), called from `main` before config load and before raw mode
  (see [[architecture]]):
  1. Checked at every launch (no daily limit since 11d6d67).
  2. Skip unless checkout exists and clean (untracked files ignored).
  3. `git fetch --quiet` with 5 s timeout, no prompts (`non_interactive_git_env`:
     `GIT_TERMINAL_PROMPT=0`, SSH `BatchMode=yes` unless user set `GIT_SSH_COMMAND`,
     `GIT_SSH` or `core.sshCommand`) so never blocks startup.
  4. Pending commits (`git rev-list --count HEAD..@{u}` > 0), else stop.
     - **Mise à jour forcée** (#184, `forced.rs`): `git show @{u}:Cargo.toml` → `[package.metadata.weathr] min_version = "x.y.z"`; local `CARGO_PKG_VERSION` older → banner, no question, install, even when stdin is not a TTY. Absent, unparsable or not exactly x.y.z → not forced. Raise `min_version` by hand in the release that must be forced.
     - Not forced → stdin TTY only: banner + `[O/n]` (empty = yes). No TTY → nothing.
     - No change list: Nouveautés box tells after restart.
  5. `update` (`mod.rs:149`): `git pull --ff-only` (same git env) → `cargo build --release --message-format=json` → `install`. All output captured, never printed.
  6. `restart` re-`exec`s current executable with same args. No « terminée » line.
- **Banner** (`banner::show`): « WEATHR » ANSI Shadow logo, sunset gradient per column, outline `╗╔╝╚═║` ×0.45, postman below. `Some(NEW_VERSION_MESSAGE)` adds « Une nouvelle version est arrivée ! » (proposed or forced update). Skipped when stdout not TTY.
- **Loader** (`InstallProgress`, `progress.rs:55`): one line `[weathr] Installation en cours / [====>   ] 45 %`, redrawn with `\r` every 100 ms. Pull → 10 %, each cargo `compiler-artifact` → up to 95 % (total = `[[package]]` count in `Cargo.lock`), install → 100 %. Stops in `Drop`. stdout not TTY → one plain `Installation en cours…` line.
- **Failure**: captured output → `<config>/weathr/update.log` (overwritten), `[weathr] Mise à jour impossible. Détails dans <path>`, wait for Enter (only with a TTY), then the old version starts; retried at next launch.
- `install` (`mod.rs:291`) copies built binary next to running one as `.new`, then
  renames over it (atomic on same filesystem). No-op if already running from
  `target/release`.
- `update_now` (`mod.rs:51`) = `--update` flag: banner without message, same pipeline, no prompt, no restart. Returns `false` on error (`[weathr] …` printed), `main` exits 1. Never checks a version exists first.

## CLI — `src/main.rs`

`Cli` (`src/main.rs:62`), parsed with clap:

| Flag | Effect |
|---|---|
| `-s, --simulate <cond>` | fixed weather, no network (missing value prints list) |
| `-n, --night` | night for simulated scenes |
| `-l, --leaves` | falling leaves outside autumn |
| `--christmas`, `--fireworks`, `--music` | inject Fête (`--fireworks` also forces night; `--music` = Fête de la musique, see [[animation]]) |
| `--demo` | cycle every scene, see [[animation]] |
| `--auto-location`, `--hide-location`, `--hide-hud` | override config |
| `--imperial` / `--metric` | units (mutually exclusive) |
| `--silent` | no info output, **and no update prompt** |
| `--day <N>` | preview the story on Jour de jeu N (1–65535) in a fresh in-memory game, real save untouched, see [[mail]] |
| `--completions <shell>` | print completions, exit |
| `--export <FICHIER>` | write a Sauvegarde (version, progress.json, config.toml text) to the file, exit (#39, `src/backup.rs`) |
| `--import <FICHIER>` | restore a Sauvegarde, `[o/N]` when a progress already exists, warning if another version; unreadable → « Sauvegarde illisible », exit 1 (#39) |
| `--update` | update now, exit |
| `--feedback` | `src/feedback.rs` (#57): type Avis/Idée/Souci, message until an empty line, preview, `Envoyer ? [O/n]` → `gh issue create` on `srussier-luna/weathr` with labels `retour-utilisateur` + `wa-ignore` (body = message + `weathr <version> · <os> · <date>`, nothing else); `gh` missing or failing → prefilled `issues/new?…` URL printed; no TUI. Triage = issues labelled `retour-utilisateur`: keep → `/wa-task <n>`, drop → close « not planned » |
| `--diagnostic` | check the install (git, cargo, source clone, Open-Meteo + git fetch, config dir, progress.json, binary dir), print one `✓`/`✗` line each with a fix hint, exit 0 if all ✓ else 1; no TUI |

Any simulation flag marks session simulated: weather/Fête Badges and rain
alerts off (see [[mail]], [[weather]]).

## Release notes — `src/release_notes.rs`

- `NOUVEAUTES.md` at repo root, French, `tu`, one `## YYYY-MM-DD` section per release, newest first. Embedded with `include_str!` (binary always built from checkout). Written by hand at each release; U+202F before `: ; ! ?` (wrap keeps it glued).
- `notes_seen_on` in `progress.json` = last section shown. First launch after update → `Nouveautés` box (`Overlay::Notes`) with every newer section; `Esc`/`Enter` closes and marks seen. Shown once, no key to reopen.
- `Launch` (`src/app.rs`): `Fresh` (no `progress.json` before load) → newest marked seen, nothing shown, whatever mode · `Suppressed` (`--silent`, `--demo`, forced modes) → nothing shown or marked · `Normal`. Old save without the field → newest section only. Accueil pending (see [[mail]]) → Nouveautés box waits until it ends.
- Lines wrapped at box width (`overlay::text_width`) before scroll limit; `↑`/`↓` scroll when taller than the box.

## Gotchas

- Unix-only: uses `std::os::unix::process::CommandExt::exec`.
- Needs `git` and `cargo` on `PATH`; errors shown in French (details in `update.log`), wait for Enter.
- `--ff-only`: local commits on branch → pull fails, no merge.
- Prompt writes to plain stdout; all output here happens before TUI
  takes alternate screen.

## Diagnostic — `src/diagnostic/`

- `mod.rs` runs the probes (network ones with 5 s timeouts, in parallel), `checks.rs` turns probe results into `Check { status, label, detail/hint }` (pure, tested), `report.rs` renders lines + summary « Tout est en ordre. » / « <n> problème(s) à corriger. ».
- Reuses updater helpers (`SOURCE_DIR`, `is_git_checkout`, `is_clean`, fetch, `pending_count`, `config_dir`, `tool_version`); clone behind upstream = ✓ with « lance weathr --update ».
- Write checks use a unique probe file `.weathr-diagnostic-<pid>`, created then removed; directory not owned by the user → `sudo chown -R` hint.
