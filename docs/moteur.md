# Contrat entre Objectif Noël et Simwright

Le projet indépendant [Simwright](https://github.com/clacharm/simwright/blob/main/README.md) fournit la simulation générique en bibliothèque Rust. Le nom simulation-engine désigne ce projet dans les directives. [Architecture du jeu](architecture.md) · [Feuille de route moteur](https://github.com/clacharm/simwright/blob/main/docs/specifications.md)

## Surface vérifiée en phase 1

Le jeu déclare la seule dépendance `simwright`, à une révision fixée dans `Cargo.toml`. Pour connaître le moteur, lire son [guide d’utilisation](https://github.com/clacharm/simwright/blob/main/docs/USING.md) et son [index de l’API](https://github.com/clacharm/simwright/blob/main/docs/API.md), à la révision fixée dans `Cargo.toml`. Inutile de relire son code. Il n’utilise encore que `localization`.

| Source | Capacité actuelle | Usage possible |
|---|---|---|
| [sim_core](https://github.com/clacharm/simwright/blob/main/crates/sim_core/src/lib.rs) | SimTime, SimDuration, Sequence, Scheduler et phases | Dates en nanosecondes et durées positives. L’agenda appartient au moteur. |
| [sim_engine](https://github.com/clacharm/simwright/blob/main/crates/sim_engine/src/lib.rs) | Engine::new, register, now, enabled, submit, run_until, pause, resume, step, drive, set_speed | Piloter la même simulation depuis la CLI et la vue. La borne de run_until est incluse. |
| Command et Event dans sim_engine | SetEnabled uniquement. Tick, EnabledChanged et ScheduleExhausted en sortie | Tester une échéance périodique, traiter les erreurs et arrêter l’essai sur épuisement des séquences. |

Après clôture, submit exige une date future. Le rappel d’avance collecte les faits sans réentrer dans le moteur. Pour une observation à la minute, enregistrer une période de 60 secondes. Les fins de cycle seront des rendez-vous ponctuels du moteur industriel. Utiliser une seule horloge, même pour la tournée.

## Demandes d’évolution à soumettre au moteur

Les contrats suivants décrivent les entrées, sorties et garanties souhaitées. Les noms de modules suivent le plan commun quand celui-ci les prévoit. Chaque demande nécessite une nouvelle vérification du code avant implémentation.

| Réf. et besoin générique | Interface proposée | Impact spatial et sous-marin | Essai d’acceptation |
|---|---|---|---|
| A1 · sim_units et sim_resources, partager des pièces | Fournir unité, capacité, quantité et inventaire. Réserver ou libérer un lot atomiquement. Lire total, réservé, promis et libre. | Minerais et oxygène exigent des unités et capacités compatibles. | Deux demandes pour le dernier axe, une seule acceptée. Une erreur laisse tous les soldes intacts. |
| A2 · sim_industry, planifier puis fabriquer | Calculer les besoins nets à partir de cibles et du catalogue. Renvoyer les manques par article ou un cycle de dépendances. Demander un ordre avec machine, recette et quantité. Lire fin prévue, usure et motif de blocage. Émettre fin, panne et réparation. | Les chaînes de raffinage et les ateliers pressurisés réutilisent recettes et maintenance. | Six axes libres sur vingt requis donnent quatorze à fabriquer. Refuser une durée nulle. |
| A3 · sim_persistence, reprendre et rejouer | Exporter à une borne clôturée un instantané versionné et le journal ordonné des commandes acceptées ou rejetées. Restaurer avec vérification du catalogue et de l’état des extensions. | Reprendre un vol ou une plongée en cours avec les mêmes engagements. | Une reprise à mi-cycle conserve la date de fin et ne produit qu’un lot. |
| A4 · sim_agents, former et affecter | Demander une affectation ou un tutorat daté. Lire disponibilité, besoins, acquis, souvenirs et habilitations. Émettre progression et refus motivés. | Équipages, robots autonomes et relèves de quart utilisent les mêmes contrats. | Deux postes au même instant sont incompatibles. Le troisième cours achevé débloque le tour du scénario. |
| A5 · sim_logistics et sim_economy, acheter et acheminer | Commander auprès d’une organisation, engager fonds et capacité ensemble, suivre lot en transit, réception et écritures. | Fret orbital et ravitaillement sous-marin changent les délais et moyens de transport. | Solde insuffisant, aucun départ. En transit, la quantité totale se conserve et le lot reste indisponible. |
| A6 · sim_energy et sim_thermal, limiter la cadence | Fournir puissance, pertes, température et seuils avec unités. Lire flux, énergie consommée et cause d’arrêt. | Batteries, refroidissement de station et échanges avec l’eau requièrent des modèles de milieu extensibles. | Une alimentation partagée ne dépasse jamais sa puissance. Vérifier le bilan avant et après pause. |
| A7 · Façade commune, déclencher des règles | Recevoir des faits ordonnés et des prédicats typés, proposer des commandes datées validées, conserver compteurs et tirages. | Missions de secours, seuils d’oxygène et incidents de coque utilisent les mêmes opérateurs. | Une boucle de règles est arrêtée avec une trace reproductible. |

## Règles d’intégration

À date égale, suivre la feuille de route industrielle commune. Terminer les cycles échus, puis appliquer les commandes en séquence et les systèmes périodiques, démarrer les cycles admissibles et publier les faits. Le jeu peut classer ses souhaits avant soumission. Le moteur arbitre les conflits. Cette séquence complète dépend de la livraison des modules industriels.

Le [calcul de toupies](../src/lib.rs) contient une recette fixe héritée du prototype. Le conserver comme référence de test lors du passage à A2. Externaliser la recette et remplacer le calcul spécialisé par la lecture des besoins du moteur. Toute doublure temporaire doit être isolée dans les tests et supprimée dès disponibilité du contrat.

**Essai de référence.** Prune commence à 8 h et termine le corps à 8 h 20 puis l’axe à 8 h 30. Mousse assemble la toupie en dix minutes. Avec un transfert instantané, elle est prête à 8 h 40. Si les deux pièces partent ensemble à 8 h 30 et mettent quatre minutes à rejoindre l’établi, elle est prête à 8 h 44. Vérifier les deux résultats en avance rapide et en pas à pas.
