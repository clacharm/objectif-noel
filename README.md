# Objectif Noël

Le 26 décembre, vous prenez la direction d’un atelier du pôle Nord. Que fabriquer dès juillet quand les premières lettres arriveront en septembre ?

**Titre provisoire · Spécifications 0.2 · Prototype de calcul en ligne de commande**

## Lire les spécifications

1. [Vision du jeu et calendrier](docs/vision.md)
2. [Atelier, nomenclatures et approvisionnement](docs/production.md)
3. [Lutins, équipes et transmission](docs/lutins.md)
4. [Lettres, prévisions et bilan](docs/lettres.md)
5. [Première année jouable et essais d’acceptation](docs/premiere-annee.md)
6. [Architecture de la famille de jeux et responsabilités de Noël](docs/architecture.md)
7. [Contrat vérifié et extensions proposées pour Moteur_commun](docs/moteur.md)
8. [Contenus, campagnes, règles et futurs éditeurs](docs/contenus.md)

## Essayer le calcul des besoins

Avec Rust stable, depuis la racine du projet, simuler une commande de dix toupies en indiquant le stock disponible.

```sh
cargo run --locked -- 10 --toupies 2 --corps 3 --axes 1 --bois 12
```

Il reste huit toupies à assembler. Les cinq corps et sept axes à fabriquer exigent 17 unités de bois. Il en manque cinq. Le calcul est consultatif et ne modifie aucun stock.

## Structure

- [src/lib.rs](src/lib.rs) contient les règles de calcul indépendantes de l’affichage.
- [src/main.rs](src/main.rs) lit la commande et affiche les besoins. La vue 3D reste à développer.
- [tests/command.rs](tests/command.rs) vérifie le scénario, les surplus et les grandes quantités.
- [docs/exigences.md](docs/exigences.md) recense les contrôles du modèle Copier Rust v1.1.0, niveau 3.

Lancer `cargo test --locked` pour les tests et `scripts/ci.sh` pour l’ensemble des contrôles du modèle. Après initialisation de Git, `uvx pre-commit install` installe les contrôles locaux.

## Licence

Copyright (C) 2027 Cédric Lacharmoise. Code publié sous licence [GPL-3.0](LICENSE) (`GPL-3.0-or-later`).
