# Exigences, niveau 3

Le modèle a posé les fichiers. Cette liste dit ce qui reste à faire, et à prouver. Cocher avec une date.

## Déjà en place

- gitleaks avant chaque commit, et en CI sur tout l'historique
- mise en forme, relecture, tests, couverture d'au moins 70 %
- failles des dépendances, à chaque push et chaque semaine
- actions et images de la CI figées

## Avant la première version

- [ ] Dépôt distant créé ; fusion impossible si la CI est rouge (réglage du dépôt)
- [ ] Revue de code avant chaque fusion, par une personne pour les points sensibles
- [ ] Numéro de version, et `CHANGELOG.md` à jour

## Avant la mise en service

- [ ] Secrets de production seulement sur le serveur
- [ ] Déploiement par script, retour arrière essayé le :
- [ ] Sauvegarde automatique ; restauration essayée (une fois par an), dernière le :
- [ ] Fiche RGPD : données, durée, qui y accède
- [ ] Tests des droits : un autre utilisateur est refusé, sur chaque ressource
