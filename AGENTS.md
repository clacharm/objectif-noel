# Directives permanentes de développement

Lire [architecture](docs/architecture.md), [contrat moteur](docs/moteur.md) et [contenus](docs/contenus.md) avant de modifier le projet. Ces directives s’appliquent aussi aux prototypes.

- Classer chaque besoin A à G et examiner sa réutilisation dans le jeu spatial et la déclinaison sous-marine. Consigner les choix importants et les tests associés.
- Pour connaître le moteur, lire son [guide d’utilisation](https://github.com/clacharm/simwright/blob/main/docs/USING.md) et son [index de l’API](https://github.com/clacharm/simwright/blob/main/docs/API.md), à la révision fixée dans `Cargo.toml`. Inutile de relire son code. Utiliser sa bibliothèque Rust pour toute capacité générique disponible. Interdire les doublons. Pour une lacune, documenter le besoin, sa portée, le contrat proposé, les impacts inter-jeux et la recette dans docs/moteur.md. Limiter les doublures provisoires aux tests et les signaler explicitement.
- Garder le jeu exécutable sans fenêtre ni Bevy. Soumettre les décisions par commandes validées. Séparer état, définitions, scénarios, simulation, rendu, interactions et outils.
- Externaliser tout contenu éditable, équilibrage et campagne. Partager lecture, écriture et validation avec les éditeurs. Exiger un test de chargement et un exemple par type. Vérifier la reproductibilité et la compatibilité des sauvegardes à chaque évolution concernée.
- Actualiser les contrats à chaque changement du moteur. Distinguer API vérifiée, proposition et comportement de test.

## Commits et suivi

- Au début de chaque session, lire la mémoire locale avec `apmp resume` et vérifier l’état Git.
- Faire un commit en anglais après chaque étape cohérente vérifiée. Examiner le diff indexé et séparer les changements indépendants. Documenter les décisions durables dans les spécifications.
- À chaque jalon et avant de terminer, actualiser la passation APMP avec les faits vérifiés, les tests, les blocages et la prochaine action. Consigner les connaissances durables dans APMP et lancer `apmp validate`. Garder la mémoire locale hors du dépôt public.
