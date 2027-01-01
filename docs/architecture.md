# Architecture de l’usine des lutins

[Contrat moteur](moteur.md) · [Données et éditeurs](contenus.md) · [Scénario de référence](premiere-annee.md)

## Décisions du joueur et responsabilités

Le joueur engage de la capacité industrielle avant de connaître les souhaits, transforme les lettres en priorités, puis attribue, emballe et expédie les cadeaux avant le départ. On doit pouvoir expliquer chaque cadeau manquant en remontant du souhait à la pièce, au poste, au personnel ou au transport qui bloque.

| Besoin | A · Capacité commune | B · Règle de Noël | C · Contenu et D · scénario | Réemploi spatial |
|---|---|---|---|---|
| Anticiper la demande | Temps, commandes, tirages reproductibles | Convertir un sac ouvert en souhaits et réviser les cibles sans lire le futur | C modèles de lettres, D dates et volumes | Contrats révélés progressivement |
| Planifier les ateliers | Besoins nets, stocks, cycles, maintenance, énergie et chaleur | Prioriser les cadeaux encore réalisables avant la tournée | C jouets, procédés, machines, D parc initial | Fabrication de pièces de station |
| Organiser les équipes | Agents, compétences, besoins, mémoire et formation | Traditions des lutins et préparation collective de Noël | C métiers et profils, D employés et horaires initiaux | Relèves et habilitations d’équipage |
| Arbitrer les achats | Transactions, organisations, contrats et logistique | Affecter le budget de la campagne aux souhaits prioritaires | C tarifs et partenaires, D soldes et relations | Ravitaillement de colonies |
| Préparer la tournée | Conditionnement par recette, réservation, transit et livraison | Associer souhait, cadeau et destinataire, appliquer le calendrier de Noël | C emballages, traîneaux, D destinations et échéances | Fret sous contrainte de départ |

Chaque nouveau développement indique sa catégorie principale et ses dépendances. Une variante de recette relève de C. Un mécanisme de réservation partagé relève de A, même si Noël en est le premier utilisateur.

## Découpage Rust proposé

Commencer par des modules dans la bibliothèque du jeu. Extraire une bibliothèque partagée dès qu’un second client en a besoin. Les noms ci-dessous désignent des responsabilités à construire.

| Couche | Rôle et limites |
|---|---|
| A · Moteur indépendant | Dépendance Rust `sim_engine` de Simwright. Possède l’état générique, les engagements et le temps. Aucun identifiant de jouet dans le moteur. |
| B · Extension Noël | Calendrier festif, interprétation des lettres, adéquation cadeau–souhait et bilan. Lit les faits publiés et demande des changements au moteur. |
| C · Catalogue | Définitions immuables résolues, traductions et références aux médias. |
| D · Scénarios et campagnes | Assemble les paquets, applique les surcharges locales et prépare les commandes initiales. Une campagne décide du passage entre scénarios. |
| État de partie | Une session associe moteur, catalogue partagé et état propre à Noël, dont lettres ouvertes, attributions et étape de campagne. Chaque quantité a un seul propriétaire. |
| E · Rendu | Fenêtre egui dans `window/`, programme à part. Bevy envisagé quand il y aura une scène à dessiner. Projette positions et files à partir de lectures. |
| F · Interface | Le bureau de poste et les tableaux expliquent les écarts et présentent les refus de commande. |
| Entrées | Clavier, souris et CLI traduisent les intentions en demandes datées via la même session. Aucun accès direct aux stocks. |
| G · Outils | Éditeurs, validation, essais accélérés et analyse utilisent les mêmes bibliothèques que le jeu. |

La simulation Rust doit démarrer sur une machine dépourvue d’affichage. Les clients dépendent de la bibliothèque de session. Les références aux images et sons sont des données. Seul le client graphique charge les médias.

## Parcours de référence

Le 1er octobre, le courrier fait passer la prévision à 64 voitures. Avec 20 prêtes, la cible anticipée demande 44 voitures supplémentaires. Le calcul partagé déduit les composants libres des besoins cumulés. Le jeu présente les options. Seule la confirmation crée une demande datée. Un refus de réservation explique la pénurie sans entamer les stocks. À la livraison, le jeu rapproche le fait publié du souhait concerné et empêche un double service.

Dans la première année, considérer l’emballage comme inclus dans l’assemblage et la livraison comme immédiate au chargement. Introduire ensuite un poste d’emballage et une échéance de livraison par destination. Compter alors les livraisons confirmées dans le bilan.

## Jalons vérifiables en ligne de commande

Les commandes ci-dessous sont proposées. Le [prototype actuel](../README.md) calcule les besoins de deux jouets, simule leur fabrication, sauvegarde et reprend une partie.

1. `validate` charge les paquets et scénarios sans lancer une partie. Ajouter une recette et une machine avec le même exécutable. Vérifier aussi un rejet de référence inconnue.
2. `start` initialise un scénario avec sa graine. `run --until` avance via la bibliothèque commune. Vérifier les dates des sacs en pas à pas et en avance rapide. La première expérience peut observer des échéances périodiques avec le moteur actuel.
3. Brancher le premier cycle industriel après disponibilité des contrats A1 et A2. Rejouer les tests de stock partagé et de fin de cycle. Retirer le calcul provisoire codé en dur.
4. `save`, `resume`, `replay` et `report` utilisent le contrat A3. Interrompre en plein usinage et comparer bilan, identifiants, stocks et journal à une exécution continue.
5. Avec A4 à A7, tester une campagne complète sans fenêtre puis avec la vue. Comparer les journaux à décisions identiques. Créer une seconde campagne en changeant uniquement les fichiers.

Pour chaque jalon, consigner le contrat moteur vérifié, les données utilisées, la commande de reproduction et le résultat. Les paramètres numériques des documents de jeu sont des exemples à transférer dans les paquets avant leur utilisation en partie.
