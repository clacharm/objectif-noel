---
nom: Objectif Noël
resume: Jeu de gestion industrielle du pôle Nord, du 26 décembre à la tournée suivante.
categorie: application de bureau
etat: en développement
niveau: 3
version: 0.1.0
prochaine_etape: décider ce que le jeu et le moteur prennent en charge pour les lutins et leurs horaires.
verifie_le: 2027-01-01
---

# Objectif Noël : fiche d'état

## À quoi il sert

Diriger l'atelier du pôle Nord et décider quoi fabriquer avant l'arrivée des lettres. Pas encore jouable.

## Où il en est

**Fait** : calcul des besoins pour une commande de toupies et de petites voitures, atelier simulé par le moteur (option `--run`), ordre de fabrication choisi par le joueur (option `--order`, et en cours de partie dans la fenêtre), pause, sauvegarde et reprise (options `--until`, `--save`, `--resume`), petite fenêtre qui montre et pilote l'atelier (`window/`), recettes dans `content/`, spécifications de la première campagne, textes en français et en anglais.

**Reste à faire** : la simulation avec le moteur et la première année jouable, décrite dans [la première année](premiere-annee.md).

## Technique

Rust 1.89 au minimum (1.95 pour la fenêtre), édition 2024, avec `clap`, et `egui` pour la fenêtre. Le jeu utilise `simwright`, de [Simwright](https://github.com/clacharm/simwright), à une révision fixée dans `Cargo.toml`.

## Lancer et tester

`cargo run --locked -p objectif-noel-window` pour la fenêtre, `cargo run --locked -- 10 --wood 12`, `cargo test --workspace --locked`, et `scripts/ci.sh` pour tous les contrôles.

## Dépôts et mise en service

Dépôt public : [clacharm/objectif-noel](https://github.com/clacharm/objectif-noel). Aucune version publiée.

## Documents

| Document | Présent |
|---|---|
| README | oui, [README.md](../README.md), en anglais |
| CHANGELOG | oui, [CHANGELOG.md](../CHANGELOG.md), en anglais |
| CONTRIBUTING | oui, [CONTRIBUTING.md](../CONTRIBUTING.md), en anglais |
| LICENSE | oui, GPL-3.0-or-later |

## Points à surveiller

- Le titre est provisoire.
- L'ordre ne réserve pas de pièces : un lot moins prioritaire peut prendre celles qu'un autre attend. Voir [les manques du moteur](moteur.md).
- La fenêtre ne prend pas encore en charge les lecteurs d'écran : l'option d'egui amène sous Linux des paquets abandonnés.
- L'atelier tourne jour et nuit : les lutins ne sont pas encore simulés.
- La branche `main` est protégée : pull request et CI verte obligatoires.

## Historique de la fiche

- 2027-01-01 : création.
