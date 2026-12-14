---
issue: 117
status: to-close
wiki: [[animation]], [[render]]
note: "Découpé de #113 (parapluie « Ajouter un secret »), sprint « Le secret ». Scène jouée après la piste du secret (#115), avec le mage de #114."
created: 2026-11-16
---

## Context / Decisions

> Spoiler : ce fichier décrit le secret. Ticket, PR et commits restent vagues (« scène du secret »).

- Blocked by #114 (dessin, vol et invocation du mage, Boîte violette) et #115 (bonne réponse à l'énigme de la Carte de tarot = déclencheur).
- Titre du ticket : « Ajouter la scène du secret » (et non « apparition » : le glossaire réserve **Apparition** aux objets et Habitants qui arrivent au jardin).
- **Invocation** = la scène, jouée **une seule fois**, **juste après la bonne réponse** à l'énigme, quelle que soit l'heure.
- Déroulé (~10 s, au jardin, sur le modèle de l'Accueil `src/welcome.rs`) :
  1. le ciel s'assombrit, étincelles violettes ;
  2. le mage surgit sur son balai (dessin de #114) ;
  3. il fait naître la Boîte violette au-dessus de la boîte jaune (invocation) ;
  4. une bulle : une phrase du mage ;
  5. il s'envole et sort de l'écran ; le jardin reprend.
- Phrase du mage : Claude la rédige, l'utilisateur·rice la relit (`tu`, typographie du projet).
- `Échap` passe la scène ; elle est marquée vue dans `Progress` (`#[serde(default)]`) et ne se rejoue jamais.
- Test : `--arcane` (option cachée de #114) joue la scène une fois au lancement, sans rien enregistrer.
- Pas de Badge, rien dans l'Aide.
- Ligne de glossaire ajoutée avec cette tâche : Invocation (Screens).
- Hors périmètre : passages du soir suivants (#114), piste (#115), Arcanes (#116).

## Acceptance criteria

- Bonne réponse à l'énigme de la Carte de tarot → la scène se joue aussitôt : ciel sombre, étincelles violettes, mage sur son balai, Boîte violette qui apparaît au-dessus de la boîte jaune, bulle, envol.
- La bulle reste affichée jusqu'à `Entrée` (pied « [Entrée] suite  [Echap] passer »), puis le mage s'envole.
- `Échap` pendant la scène → elle s'arrête, le jardin reprend, la Boîte violette est là.
- Relancer le jeu ensuite → la scène ne se rejoue pas.
- `weathr --arcane` → la scène se joue une fois au lancement ; la sauvegarde n'est pas modifiée.
- Ancienne sauvegarde → se charge, scène non vue.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings -A clippy::double_must_use`, `cargo test --bin weathr` verts.

## Implementation

stacked on: wa/115-ajouter-la-piste-du-secret @ f93931f

- `src/invocation.rs` (nouveau) : étapes de l'Invocation (Darkening → Arriving → Casting → Speaking → Leaving, ~10 s), Échap → fin, texte de la bulle.
- `src/animation/invocation.rs` (nouveau) : étincelles, mage, Boîte violette, position de la bulle.
- `src/animation/arcane.rs` : dessin du mage et des étincelles partagé (`draw_mage`, `render_sparkles`).
- `src/scene/decorations.rs` : `draw_violet_mailbox` partagé.
- `src/animation_manager.rs` : état `invocation`, mage dessiné en dernier ; soleil et arc-en-ciel conditionnés à `is_day`.
- `src/app.rs` : `Overlay::Invocation`, bonne réponse → scène à la place de la carte chaude, `--arcane` → scène au lancement sans sauvegarde, ciel de nuit pendant la scène, Boîte violette masquée jusqu'au sort.
- `src/progress.rs` : `invocation_seen` (`#[serde(default)]`).
- Bulle (à relire) : « Mes hommages. Voilà des siècles qu'on ne m'avait appelé. Je passerai chez toi le soir, désormais. »
- Points ouverts :
  - `--arcane` : l'Invocation n'écrit rien, mais le lancement existant (#114) enregistre déjà `postcard_weather`, `gazette_weather`, `pause_checked_on`.
  - La ligne de la carte chaude (« Ce soir, vers X h… ») n'est plus montrée après la bonne réponse.
  - Quitter le jeu pendant la scène → elle ne revient pas (laissée non vue).
- Build : clippy `-D warnings`, build, tests, `cargo fmt --check` verts.

BEHAVIOR: bonne réponse à l'énigme de la Carte de tarot → scène ~10 s (ciel de nuit, étincelles violettes, mage sur son balai, Boîte violette, bulle, envol) ; Échap la passe ; ne se rejoue pas.

## Review

### Round validation — 2026-12-14
- Scope : diff cumulé depuis `sprint/le-secret` (code + feedback round 1).
- Findings (autofix, 2 tours) :
  - 🟡 [elegance] `update_invocation` / `press_invocation_key` répétaient le même `match` → `advance_invocation`.
  - 🟡 [structure] Boîte violette dessinée par le jardin et la scène → le jardin la cache pendant la scène, `Invocation::render` seul.
  - 🟡 [style] glossaire, colonne Code vide pour Invocation → `invocation`.
  - 🟡 [style] tests à deux vérifications → `test_other_keys_do_nothing_outside_the_bubble`, `test_bubble_shows_only_while_speaking`.
- Verdict : clean. LENSES : style ✓ · elegance ✓ · structure ✓ · correctness ✓
- Preuve : `cargo clippy --all-targets -- -D warnings -A clippy::double_must_use`, `cargo build`, `cargo test` (404), `cargo fmt --check` verts.

## Verification

Pilotée par l'agent (pseudo-terminal 100x30, dossier personnel jetable) :
- ✅ `--arcane` sur ancienne sauvegarde : se charge, scène complète, `invocation_seen` reste `false`.
- ✅ Échap pendant la scène : jardin de retour, Boîte violette présente.
- ✅ Bonne réponse « le mat » : scène aussitôt, Boîte violette absente avant le sort, `invocation_seen: true` sauvegardé.
- ✅ Relance : pas de rejeu, Boîte violette présente.

## Feedback

### Round 1 — 2026-12-14
- Demandé : « ca passe top vite on a pas le temps de lire »
- Tri : adjustment — la bulle restait 3 s ; choix de l'utilisateur·rice : attendre une touche.
- Changements (inline) : `Speaking` sans durée, `Entrée` → envol, pied « [Entrée] suite  [Echap] passer » (`src/invocation.rs`) ; `press_invocation_key` applique l'étape renvoyée (`src/app.rs`). Animation hors bulle ~7 s. Critère ajouté.
- Review : deferred (→ /wa-validate). Verify : round 1 : manual validation — not run by agent.
- Build : `cargo clippy`, `cargo test`, `cargo fmt --check` verts.
