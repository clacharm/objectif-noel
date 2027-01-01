# Contenus, scénarios et éditeurs

## Formats proposés

TOML est le format canonique des paquets éditables. Utiliser Serde pour les structures typées et JSON pour les échanges avec les outils. Évaluer RON uniquement si un cas complexe justifie un format supplémentaire. Les sauvegardes suivent le contrat du moteur Simwright. Une édition relit le document source en conservant commentaires et mise en forme autant que possible.

Chaque type publié exige une version, un schéma documenté et exportable, les champs obligatoires, unités, bornes, valeurs par défaut justifiées, références admises, un exemple valide et des essais de chargement valides et invalides. Une fonction absente déclenche un diagnostic de compatibilité. Interdire toute valeur implicite qui modifierait silencieusement le bilan industriel.

## Organisation cible

- **Paquet** — manifeste avec identifiant, version, auteur, description, moteur minimal, dépendances versionnées, définitions fournies et surcharges autorisées.
- **Catalogue** — ressources, matériaux, propriétés physiques, objets et composants, produits, machines, bâtiments, recettes, chaînes, transports, capacités, énergie et thermique. Ajouter métiers, compétences, profils, besoins, organisations, technologies, recherche, économie, équilibrage, difficultés, événements, missions, objectifs, critères de fin, traductions et références graphiques et sonores.
- **Scénario** — identifiant, nom et description traduisibles, auteur, version, difficulté, paquets requis, graine, monde et date de départ. Décrire usine, bâtiments, machines, stocks, personnel, organisations et relations, technologies, commandes, contraintes, calendrier, objectifs principaux et secondaires, victoire et défaite. Une surcharge locale cible un identifiant et un champ autorisé, puis valide la copie résolue.
- **Campagne** — graphe de scénarios, point de départ, conditions de passage, état transmis et conditions finales. Pour un second Noël, transmettre par exemple les habilitations et les invendus puis réinitialiser le courrier. Définir les transitions et leurs priorités en fichiers.
- **Sauvegarde** — état dynamique à date clôturée, versions du moteur et des formats, liste exacte des paquets et versions, définitions résolues, scénario, surcharges, progression, graines et états des générateurs, agenda, commandes, journal et correspondances d’instances. Signaler les incompatibilités avant toute reprise.

## Exemple de contrat v1 proposé

Les exemples suivants illustrent les champs de deux documents TOML. Le chargeur Rust reste à construire. Les quantités sont des entiers en pièces et les durées des secondes strictement positives. Le catalogue complet devra également fournir le bois, les deux composants et le texte français.

```toml
format_version = 1

[[items]]
id = "factory:top"
name_key = "factory:top_name"
unit = "piece"

[[machines]]
id = "factory:bench"
recipes = ["factory:assemble_top"]

[[recipes]]
id = "factory:assemble_top"
duration_s = 600
inputs = { "factory:body" = 1, "factory:shaft" = 1 }
outputs = { "factory:top" = 1 }
```

```toml
format_version = 1
id = "noel:first_winter"
version = "1.0.0"
seed = 24
start_date = "2026-12-26"

[[machines]]
instance_id = "workshop:bench_01"
definition = "factory:bench"
position_m = [2, 4, 0]
wear_percent = 0
```

Deux établis partagent la définition du poste. Chaque instance conserve sa position, son propriétaire, son usure, sa température, ses inventaires et son cycle. Un identifiant de définition suit la forme `namespace:nom`, unique dans le catalogue résolu. Les références persistées restent textuelles et indépendantes du chemin, des traductions et des indices internes typés. Changer la durée à 720 secondes doit décaler la fin de deux minutes dans une nouvelle partie sans recompilation.

## Chargement et validation partagés

1. Lire les manifestes, contrôler versions, dépendances absentes et cycles. Trier topologiquement avec départage par identifiant stable. Rejeter les collisions sans autorisation explicite et les surcharges concurrentes ambiguës.
2. Lire tous les documents et collecter les identifiants avant résolution. Vérifier syntaxe, types, champs inconnus, unités, limites numériques et versions. Résoudre ensuite les références typées, appliquer les surcharges permises et vérifier les dépendances et la cohérence métier.
3. Vérifier notamment compatibilité poste–recette, capacités initiales, dates, références des missions et accessibilité des étapes de campagne. Refuser une dépendance circulaire de fabrication automatique. Une opération explicite de démontage est exclue du calcul des besoins.
4. Retourner les diagnostics triés avec fichier, propriété, ligne et colonne si disponibles, valeur fautive, cause et correction possible. Exemple pour `atelier.toml`, champ `recipes[0].duration_s` égal à 0, durée strictement positive requise, saisir au moins 1 seconde.
5. Le validateur CLI et les éditeurs appellent la même bibliothèque de lecture, modification, validation et écriture. Tester le chargement dans un ordre inversé, le renommage du fichier et le cycle lecture–écriture–lecture.

## Règles déclaratives

Une règle possède un identifiant, un déclencheur, une condition composée par AND, OR ou NOT et une liste ordonnée d’actions. Par défaut, priorité zéro, probabilité certaine, aucun retard et une seule exécution. Une règle répétée exige une fréquence positive et une limite explicite. Exprimer les probabilités en millionièmes entiers. Réserver les tirages au moteur avec une graine suivie dans la sauvegarde.

Exemple pour octobre, à l’ouverture du sac, si au moins une voiture manque pour les souhaits connus et si la mission est inactive, proposer la mission « Des roues avant la neige » et prévenir le joueur. Une règle distincte observe la livraison et valide l’objectif.

Les prédicats peuvent lire date, stock, panne, production, technologie, compétence, température ou solde. Les actions autorisées couvrent les variations de stock, créations, paramètres modifiables, missions, notifications, technologies, relations, programmation d’événements et verdicts. Chaque action soumet une commande validée. Un refus est journalisé.

À déclenchement simultané, trier par priorité décroissante, identifiant puis séquence. Imposer une date future aux réactions après clôture, dédupliquer par règle et fait source, plafonner la profondeur causale et le nombre d’actions par avance. Suspendre avec diagnostic de la chaîne fautive en cas de dépassement. Commencer par ces opérateurs déclaratifs. Évaluer un langage embarqué après identification de cas impossibles à exprimer.

## Contrat des éditeurs

Exposer les types, libellés, champs éditables, unités, bornes, valeurs par défaut et sélecteurs de références compatibles sous forme de métadonnées. Générer les formulaires à partir des schémas. Le validateur partagé fournit les erreurs du formulaire et de la CLI.

Les éditeurs de ressources, matériaux, machines, recettes, bâtiments, personnages, technologies, cartes, missions, événements et campagnes utilisent ce socle. Dans l’éditeur de scénarios, placer un établi, lui affecter un employé, renseigner ses stocks, créer une commande et une échéance, puis lancer un essai accéléré. La modification d’une surcharge doit laisser intact le paquet parent. Vérifier qu’un scénario exporté reproduit en CLI les mêmes erreurs et le même bilan que dans l’éditeur.
