---
issue: 207
status: todo
wiki: [[animation]], [[mail]], [[scene]]
note: "les bouteilles doivent rester dans la mare si elles n'ont pas été ouvertes pendant la descente, on peut la louper facilement"
created: 2026-11-30
---

## Context / Decisions

> une bouteille ratée reste à ramasser
>
> les bouteilles doivent rester dans la mare si elles n'ont pas été ouvertes pendant la descente, on peut la louper facilement

- Version **v1.8.3**. Base `develop`.
- Aujourd'hui (`src/animation/finds.rs`) : une Bouteille descend la rivière, disparaît au bout, la suivante part 27000 à 81000 images plus tard.
- Nouveau : une Bouteille pas ramassée pendant la descente **quitte la rivière et flotte dans la Mare** (à droite du jardin), jusqu'à `[r]`.
- **Le temps de la partie seulement** : rien de sauvegardé. Quitter → elle disparaît ; une nouvelle redescendra plus tard.
- **Une à la fois** : tant qu'une Bouteille attend dans la Mare, le compte à rebours de la suivante est **en pause** ; il ne repart qu'après l'ouverture.
- Rivière gelée : règle actuelle inchangée (pas de Bouteille).
- `[r]` ramasse et ouvre la Bouteille de la Mare comme pendant la descente.
- Glossaire : ~ Bouteille (dérive sur la rivière, attend dans la Mare si ratée).

## Acceptance criteria

- Bouteille non ramassée pendant la descente : elle apparaît dans la Mare et y reste.
- `[r]` avec une Bouteille dans la Mare : elle s'ouvre comme d'habitude.
- Tant qu'elle attend, aucune autre Bouteille ne descend.
- Après l'avoir ouverte, une nouvelle Bouteille descend plus tard (même délai qu'aujourd'hui).
- Quitter puis relancer : plus de Bouteille dans la Mare.
- Plus de Bouteille à trouver ou rivière gelée : rien dans la Mare.

## Implementation

## Review

## Verification

## Feedback
