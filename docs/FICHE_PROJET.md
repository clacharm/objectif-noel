---
nom: Objectif Noël
resume: Jeu de gestion industrielle du pôle Nord, du 26 décembre à la tournée suivante.
categorie: application de bureau
etat: en développement
niveau: 3
version: 0.1.0
prochaine_etape: confier le stock de bois des toupies au moteur, dès que sa phase 2 est livrée.
verifie_le: 2027-01-01
---

# Objectif Noël : fiche d'état

## À quoi il sert

Diriger l'atelier du pôle Nord et décider quoi fabriquer avant l'arrivée des lettres. Pas encore jouable.

## Où il en est

**Fait** : calcul des besoins pour une commande de toupies, spécifications de la première campagne, textes en français et en anglais.

**Reste à faire** : la simulation avec le moteur et la première année jouable, décrite dans [la première année](premiere-annee.md).

## Technique

Rust 1.89 au minimum, édition 2024, avec `clap`. Les textes sont lus par `sim_localization`, de [Moteur commun](https://github.com/clacharm/moteur-commun), à une révision fixée dans `Cargo.toml`.

## Lancer et tester

`cargo run --locked -- 10 --wood 12`, `cargo test --locked`, et `scripts/ci.sh` pour tous les contrôles.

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
- La branche `main` n'est pas encore protégée sur GitHub.

## Historique de la fiche

- 2027-01-01 : création.
