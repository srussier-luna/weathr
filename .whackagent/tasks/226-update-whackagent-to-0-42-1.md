---
issue: 226
status: to-close
wiki:
note: "/wa-update"
created: 2026-12-09
---

## Context / Decisions

- Projet sans `whackagent_version` : mise à niveau vers le plugin installé 0.42.1.
- `/wa-validate` dans des fichiers de tâche (journaux de rounds, hors commentaires) : laissé tel quel, comme le prévoit la migration.
- `generic.md` : seule différence = section « ASCII drawings » ajoutée par le projet ; gardée, rien copié.
- `wording.md` : seules différences = Voice / Project voice / Validated examples du projet ; rien copié.
- `surfaces: []` : aucune app iOS (`verify.platform: ios` était faux pour ce jeu terminal) ; à régler par `/wa-setup verify` si on veut une surface `terminal`.

## Acceptance criteria

- 0.43 close-validate : plus de `/wa-validate` dans les commentaires de `.whackagent/config.md`.
- 0.43 surfaces : `verify.platform`, `verify.target`, `pr_screenshots.width` retirés ; `surfaces: []` après `verify:`.
- Sync : clé `review.when` retirée (absente du modèle 0.42.1).
- config holds whackagent_version: 0.42.1

## Implementation

- ✅ 0.43 close-validate : `/wa-validate` → `/wa-close` dans 3 commentaires de `config.md`.
- ✅ 0.43 surfaces : `verify.platform` → `surfaces: []` (aucune app iOS trouvée).
- ✅ sync config : `review.when` retiré.
- skipped sync modules : `generic.md`, `wording.md`, `wording/`, glossaire `## Rules` sans écart à copier.
- skipped lint : pas de modèle clippy dans le plugin.
- skipped board : `config --refresh` fait ; états du tableau tous utilisés, rien à ajouter.
- ✅ stamp : `whackagent_version: 0.42.1`.

## Review

## Verification

## Feedback
