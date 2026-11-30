---
issue: 198
status: to-close
wiki: [[animation]]
note: "split de #196 (calendrier de l'Avent)"
created: 2026-11-27
---

## Context / Decisions

- Le **25 décembre** (date réelle, jamais en `--day`/démo), au premier lancement du jour, le **Père Noël** passe en **traîneau** dans le ciel.
- Il dépose un **bébé renne** au jardin, puis une carte l'annonce.
- Seulement pour qui lance le jeu le 25. Pas de rattrapage le 26.
- La carte demande au joueur de nommer le renne (champ texte). Nom vide → **Rudolf**.
- Le bébé renne devient un **Habitant pour toujours**, toute l'année, comme Biscuit ou Minouche.
- Placement : Habitant qui se promène dans tout le jardin comme Biscuit (choix du joueur, tour 4) ; il passe devant les Trophées et la niche comme les autres Habitants ; pas de place → pas dessiné.
- Indépendante de #196 : peut être codée en parallèle.
- Lignes de glossaire au close : Père Noël, Traîneau, Bébé renne.

## Acceptance criteria

- 25 décembre, premier lancement : le traîneau traverse le ciel, le bébé renne apparaît au jardin, puis un message du Père Noël (merci d'avoir pris soin de Chocolutin, il espère qu'il n'a pas fait n'importe quoi, le renne est un cadeau de remerciement), puis la carte demande son nom.
- Nom saisi « Comète » → le renne s'appelle Comète partout où son nom apparaît.
- Nom laissé vide → Rudolf.
- Relancer le 25 : pas de nouveau passage.
- 26 décembre sans avoir ouvert le 25 : pas de renne.
- Le renne reste au jardin les jours et mois suivants.
- Le traîneau, grand et lisible (Père Noël + 3 rennes, pattes animées), traverse le ciel.
- Le bébé renne est un Habitant qui se promène au jardin et broute (plus dans la rangée des Trophées).

## Implementation


- Nouveaux : `src/animation/santa.rs` (`Sleigh`, traverse le ciel une fois, gauche → droite, 21×3), `src/animation/reindeer.rs` (`Reindeer`, 3×3, nez rouge), `src/progress/reindeer.rs` (`is_santa_due`, `welcome_reindeer`, `has_reindeer`, `awaits_reindeer_name`, `name_reindeer`, `reindeer_name`).
- Sauvegarde : `reindeer_arrived_on`, `reindeer_name` (`#[serde(default)]`, fin de `Progress`).
- `src/animation/trophies.rs` : `Trophies::free_spot(height, layout, river)` ; le renne se place dans la rangée des Trophées après le Nain et la Statue, avant la clôture, hors rivière ; pas de place → pas dessiné.
- `src/app.rs` : `Overlay::Reindeer`, garde date réelle (`santa_due_on_launch`), le traîneau part une fois les cartes de lancement fermées (Bienvenue, Noël, Badges). Arrivée enregistrée au départ du traîneau.
- Carte « Bébé renne » : « Le Père Noël vient de le déposer au jardin. » / « Comment veux-tu l'appeler ? », champ « > nom_ », 20 caractères max, `[Entrée] valider` ; Echap ne ferme pas. Vide → Rudolf.
- Ajout hors spec (petit, retirable) : toast « Bienvenue au jardin, <nom> » après validation — seul endroit où le nom réapparaît (aucun écran ne nomme les Habitants).
- Quitter avant de nommer : la carte revient le 25 ; dès le 26, Rudolf.
- Village dégarni : le renne est caché comme les autres Habitants.
- Build : clippy OK, build OK, fmt OK ; tests 189 + 651 + 10 + 7 + 3 + 5, 0 échec (19 nouveaux).

## Review

### Round validation — 2026-11-30

- Rebase : sur `sprint/avent` après la fusion de #196, #197, #203 ; PR #202 rebasée sur `sprint/avent` ; module d'heure `real_time` repris.
- Verifier round 1 (4 lenses ✓) : 3 mineurs — [correctness] renne qui piétine au bord si le terminal rétrécit pendant la marche · [correctness] décision « ne chevauche pas les Trophées » contredite par le renne qui se promène (choix du joueur au tour 4) · [elegance] `santa_note_after_key` renvoie `Option` toujours `Some`.
- Autofix : cible de marche bornée au jardin + test `test_reindeer_still_arrives_after_the_garden_shrinks` ; `santa_note_after_key` renvoie `Overlay` ; décision « Placement » mise à jour (se promène comme Biscuit).
- Round 2 : clean. Clippy OK avec et sans `dev-date` (`-A clippy::double_must_use`), tests sans 201 + 720, avec 205 + 725 (+ suites annexes), 0 échec.
- Wiki : animation.md (Père Noël et bébé renne), glossaire (Père Noël, Traîneau, Bébé renne) ; règle « ASCII drawings » dans conventions/generic.md (tour 4).

## Verification

round 7: manual validation — not run by agent.

round 6: manual validation — not run by agent.

round 5: manual validation — not run by agent.

round 4: manual validation — not run by agent.

round 3: manual validation — not run by agent.

round 2: manual validation — not run by agent.

round 1: build + tests only — date réelle non simulable. À tester : run: yours.

## Feedback

### Round 2 — 2026-11-27

- Asked : « le jour où on reçoit le renne, le Père Noël nous laisse un message pour nous dire merci de nous être occupés de Chocolutin et qu'il espère qu'il n'a pas fait n'importe quoi, et du coup en remerciement on a le bébé renne ».
- Triage : ajustement (critère mis à jour).
- Changes (implementer) : `src/story/content/santa_note.rs` (nouveau : texte + signature « — Le Père Noël ») ; `Overlay::SantaNote` avant la carte du nom (cadre Parchment, « [Entrée] continuer », Entrée ou Echap → carte du nom) ; carte du nom sans « Le Père Noël vient de le déposer au jardin ». Relance le 25 avant d'avoir nommé → message puis carte ; dès le 26 → Rudolf.
- Review : deferred. Verify : manual, run: yours.
- Build : clippy OK, fmt OK, tests 189 + 655 + 10 + 7 + 3 + 5, 0 échec.

### Round 3 — 2026-11-27

- Asked : « ok, continue » — mettre tout le sprint Avent dans la branche de test.
- Triage : empilement sur #203 (conflits src/app.rs aux 2 arrêts, résolus par l'implementer).
- Changes : `santa_due_on_launch(is_real_date, …)` réutilise la garde de #196 ; `clock::now()` partout ; ordre au lancement le 25 : cartes de base, tour de Chocolutin (pas le 25), traîneau, renne, message du Père Noël, carte du nom.
- Review : deferred. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 195 + 705 + 10 + 7 + 3 + 5, avec 199 + 710 + 10 + 7 + 3 + 5, 0 échec.

### Round 4 — 2026-11-30

- Asked : « le renne offert par le Père Noël est un habitant pas un trophée et le Père Noël est trop petit, affiche-le en gros, on doit distinguer le traîneau correctement, propose des dessins » · choix : option 3 avec 3 rennes, dans le style du dessin montré ; renne qui se promène au jardin · « ajoute aux règles du repo : utilise https://www.asciiart.eu/ pour trouver des idées de design ».
- Triage : 2 ajustements (critères mis à jour) + 1 règle.
- Règle : `.whackagent/conventions/generic.md` section « ASCII drawings » (idées sur asciiart.eu, inspiration seulement ; propositions dans un fichier/bloc à largeur fixe).
- Changes (implementer) : `src/animation/santa.rs` grand traîneau 4 × 50 (traînée d'étoiles, Père Noël, 3 rennes, pattes animées, couleurs), 0,25 colonne/frame ; `src/animation/reindeer.rs` Habitant qui marche et broute comme Biscuit (7 × 3, nez rouge, miroir) ; `src/animation/trophies.rs` revenu à la base ; `src/animation_manager.rs`.
- Review : deferred. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 199 + 709 + 10 + 7 + 3 + 5, avec 203 + 714 + 10 + 7 + 3 + 5, 0 échec.

### Round 5 — 2026-11-30

- Asked : « utilise exactement les mêmes rennes que sur le modèle, leur corps est plus long et on voit mieux leurs pattes » · « on dirait que le Père Noël a un bec, change son visage ».
- Triage : 2 ajustements visuels.
- Changes (implementer) : `src/animation/santa.rs` — traîneau 5 × 47 repris du modèle du joueur caractère pour caractère (Père Noël `\O/` au-dessus de `(~)`, 3 rennes `/=_____`, pattes `//\\  >\/> || \>`), traînée d'étoiles devant ; 2e position de pattes en vol ; test « rennes = modèle ».
- Review : deferred. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK ; tests sans 200 + 710 + 10 + 7 + 3 + 5, avec 204 + 715 + 10 + 7 + 3 + 5, 0 échec.

### Round 6 — 2026-11-30

- Asked : « la tête du Père Noël est un peu trop décalée de son corps ».
- Triage : ajustement visuel, inline.
- Changes (inline) : `src/animation/santa.rs` — `\O/` décalé d'une colonne à droite (tête au-dessus du `~`), `SANTA` (1, 18, 4), test de couleur suivi.
- Review : deferred. Verify : manual, run: yours.
- Build : clippy OK (dev-date), fmt OK ; tests sans 200 + 710, avec 204 + 715 (+ suites annexes), 0 échec.

### Round 7 — 2026-11-30

- Asked : « le dos du dernier renne est blanc ; le dos d'un renne fait 4 tirets, le cinquième entre renne 1 et 2 et renne 2 et 3 doit être blanc, et les 3 derniers après renne 3 doivent être blancs, les autres marron ».
- Triage : ajustement de couleur, inline.
- Changes (inline) : `src/animation/santa.rs` — ligne des corps : 4 tirets de dos en brun (renne), guides en blanc aux colonnes 23–25, 32, 39 ; test de couleur complété.
- Review : deferred. Verify : manual, run: yours.
- Build : clippy OK (avec et sans dev-date), fmt OK, tests 0 échec.

