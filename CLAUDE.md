# Objectif Noël

Jeu de gestion industrielle du pôle Nord, du 26 décembre à la tournée suivante.

- **Niveau 3** (en service). Ce qu'il exige est dans `docs/exigences.md`.
- Tous les contrôles : `scripts/ci.sh`. La CI lance le même script.
- Code et commits en anglais, interface et documentation en français.
- Au plus 4 tâches en parallèle sur le poste.
- Jamais de push direct sur `main` : une branche, une PR, une relecture.
- Projet né du modèle `modeles-projets` : un réglage qui vaut pour tous les projets se corrige là-bas, puis `uvx copier update`. Ne pas modifier `.copier-answers.yml` à la main.
