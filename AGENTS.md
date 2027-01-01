@~/.codex/RTK.md

# Directives permanentes de développement

Lire [architecture](docs/architecture.md), [contrat moteur](docs/moteur.md) et [contenus](docs/contenus.md) avant de modifier le projet. Ces directives s’appliquent aussi aux prototypes.

- Classer chaque besoin A à G et examiner sa réutilisation dans le jeu spatial et la déclinaison sous-marine. Consigner les choix importants et les tests associés.
- Avant de coder, vérifier les sources et la documentation de ../Moteur_commun. Utiliser sa bibliothèque Rust pour toute capacité générique disponible. Interdire les doublons. Pour une lacune, documenter le besoin, sa portée, le contrat proposé, les impacts inter-jeux et la recette dans docs/moteur.md. Limiter les doublures provisoires aux tests et les signaler explicitement.
- Garder le jeu exécutable sans fenêtre ni Bevy. Soumettre les décisions par commandes validées. Séparer état, définitions, scénarios, simulation, rendu, interactions et outils.
- Externaliser tout contenu éditable, équilibrage et campagne. Partager lecture, écriture et validation avec les éditeurs. Exiger un test de chargement et un exemple par type. Vérifier la reproductibilité et la compatibilité des sauvegardes à chaque évolution concernée.
- Actualiser les contrats à chaque changement du moteur. Distinguer API vérifiée, proposition et comportement de test.
