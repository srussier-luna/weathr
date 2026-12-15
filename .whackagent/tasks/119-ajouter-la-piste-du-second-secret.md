---
issue: 119
status: to-close
wiki: [[mail]], [[animation]]
note: "Découpé de #113 (parapluie « Ajouter un secret »), sprint « Le secret ». Débloque la saison 2 des Arcanes (#120)."
created: 2026-12-15
---

## Context / Decisions

> Spoiler : ce fichier décrit le secret. Ticket, PR et commits restent vagues (« piste du second secret »).

- Grill avec l'utilisateur·rice le 15/12. Textes écrits ensemble, validés dans le fil du projet.
- **Ouverture** : 7 jours après la réponse à la question du Monde (dernière Arcane de la saison 1), quelle que soit la fin. Date de fin enregistrée par `ArcanePost::finish` (`Progress.arcanes_finished_on`).
- **Fil rouge** : la carte sans numéro (le Mat) frappe de l'intérieur, trois petits coups. Le royaume de la saison 2 est dedans (#120), sans le dire.
- **Indices**, jusqu'au déblocage :
  - **Gazette** : la deuxième rumeur devient une rumeur de poches, bocaux, portes minuscules (remplace celle des Arcanes ; elle revient après le déblocage).
  - **Lettres** : une Lettre du village sur 3, à partir du jour d'ouverture, porte un P.-S. glissé par l'Arcano-Facteur.
- **Étapes** (même mécanique que #115) :
  1. **Minuit** : jeu ouvert entre 0 h et 0 h 59, piste ouverte → la carte tombe au jardin (même dessin `[*]` + « R »), une fois, jusqu'au ramassage.
  2. **Ramasser** : `r` → « L'Arcane qui frappe ». Texte selon la réponse au Monde : carte gardée (glisse de la poche) ou reposée (revenue jusqu'au seuil, cohérent avec l'introduction de la saison 2 dans #120).
  3. **Énigme** : `e`, réponse « poche » (simple, devinable sans connaître l'histoire : demande de l'utilisateur·rice).
- **Déblocage** : `Progress.second_secret_unlocked_on` (`is_second_secret_unlocked`, `second_secret_unlocked_date`), lu par #120 pour la saison 2 de l'Arcano-Facteur. Pas de nouvelle scène : phrase sur la carte (un monde à l'intérieur) + heure du prochain passage.
- Pas de Badge, rien dans l'Aide.
- **Textes validés (15/12)** — voir `src/story/content/second_trail.rs`, repris mot pour mot :
  - Rumeurs : la couturière et la poche · le bocal embué de l'intérieur · la porte haute comme un doigt · la rue de trop du cartographe · les cloches minuscules · le vieil homme au manteau plein de poches.
  - P.-S. de l'Arcano-Facteur : la carte a toqué · plus lourde qu'avant · le magicien et ses poches · compter les coups · le Mat n'est pas vide · elle va tomber de ta poche.
  - Énigme : « On y glisse la main sans jamais la serrer. On y cache des clés, des miettes, parfois un trésor oublié. Je suis cousue sur toi. Qui suis-je ? » → poche, la poche, une poche, les poches.
  - Mauvaise réponse : « La carte toque encore, plus doucement. Ce n'est pas ça. »
  - Bonne réponse : « La carte frappe une dernière fois, puis elle se tait. Tu la portes à ton oreille : des cloches minuscules, un marché, du vent dans des arbres de la taille d'une allumette. Il y a un monde, là-dedans. Et il t'a entendu. » + ligne du prochain passage (#115).
- Hors périmètre : textes et livraison de la saison 2 (#120).

## Acceptance criteria

- Saison 1 non terminée → rien ne change.
- Réponse au Monde le jour J → à partir de J+7 : rumeur de poche dans la Gazette, P.-S. de l'Arcano-Facteur dans une Lettre du village sur 3.
- Piste ouverte, jeu ouvert à 0 h 30 → la carte tombe au jardin ; à 1 h 30 → rien.
- `r` → « L'Arcane qui frappe », texte selon carte gardée ou reposée, avec l'énigme.
- Mauvaise réponse → « La carte toque encore… », saisie ouverte.
- « poche » → phrase du monde à l'intérieur + heure du prochain passage ; second secret débloqué et sauvegardé ; plus de P.-S., la rumeur redevient celle des Arcanes.
- Ancienne sauvegarde → se charge, piste non commencée.
- `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings -A clippy::double_must_use`, `cargo test --bin weathr` verts.

## Implementation

- `src/story/content/second_trail.rs` : textes, `opens_on`, `start_day`, `pocket_rumor`, `postman_postscript`, `knocking_card_view`.
- `src/story/knocking_card.rs` : `KnockingCard { Hidden, InGrass, Picked }`, `appear`, `pick_up`, `is_riddle_open`, `answer`, `was_kept`.
- `ArcanePost::finish(today)` + `finished_on` ; `Progress` : `arcanes_finished_on`, `knocking_card_appeared`, `knocking_card_picked`, `second_secret_unlocked_on` (`#[serde(default)]`).
- Gazette / village : rumeur et P.-S. du second secret avant ceux du premier.
- `app.rs` : `Overlay::KnockingCard`, `r` ramasse d'abord cette carte, `e` ouvre son énigme, même dessin au jardin que la Carte de tarot.
