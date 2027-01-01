# Première année jouable · Proposition 0.1

**Question à tester** — Après avoir lu le courrier d’octobre, le joueur comprend-il pourquoi les voitures manquent et peut-il modifier sa production à temps ?

Le calcul des [besoins des deux jouets](production.md), leur fabrication, le choix de l’ordre de fabrication, la sauvegarde et la reprise sont disponibles en ligne de commande. Les étapes ci-dessous décrivent le jeu à construire.

## Situation de départ

Un atelier avec un tour, une scie, un établi et un entrepôt commun. [Trois lutins](lutins.md) disposent de 180 unités de bois, de 100 étoiles de budget et du programme de [courrier](lettres.md). Tous les autres stocks sont vides. Un achat de bois coûte une étoile par unité et arrive le surlendemain au début du service. Budget débité à la confirmation. Le bois nécessaire pour satisfaire les cent lettres sans pertes est de 720 unités. Le scénario exige donc un ajustement des ressources.

Pour rendre la campagne réalisable, le père Noël verse 50 étoiles chaque premier du mois de janvier à décembre. Ressources maximales avec achats de bois seuls, 880 unités. Un axe acheté coûte deux étoiles et arrive le lendemain. Un axe sous-traité immobilise une unité de bois et coûte une étoile pour un retour deux jours plus tard. Le recyclage suit la recette de l’atelier. Ces paramètres sont des hypothèses d’équilibrage.

## Parcours à essayer

1. **26 décembre.** Lancer une toupie guidée. Observer le passage du bois au tour, puis des deux pièces à l’établi. Ouvrir la fiche du produit terminé.
2. **Printemps.** Former Mousse et préparer des pièces communes. Passer les journées sans décision en vitesse rapide.
3. **Été.** Choisir une cible de présérie pour chaque jouet. Comparer engagement en bois et souplesse restante.
4. **Automne.** À chaque sac, suspendre l’avance et proposer une révision. Conserver les ordres confirmés jusqu’à décision explicite.
5. **Décembre.** Trier les manques par date réalisable. Lancer la distribution automatique et consulter le bilan.

Pour la première version, employer une année fixe de 365 jours, une horloge à la minute et des postes fixes. Les transferts sont instantanés, les machines disponibles et les pièces conformes. La recherche, les pannes, le transport physique, la construction libre et la gestion sociale avancée viendront après validation de cette boucle.

## Critères d’acceptation

| Cas | Action | Résultat attendu |
|---|---|---|
| Besoins nets, déjà testé | Commander 10 toupies avec 2 finies, 3 corps, 1 axe et 12 bois | 5 corps, 7 axes et 5 bois manquants |
| Premier lot | Prune tourne un corps puis un axe dès 8 h, Mousse assemble dès disponibilité | À 8 h 40, 177 bois, une toupie, aucune pièce libre |
| Concurrence | Réserver les deux seuls axes pour une voiture puis tenter une toupie | Le second ordre attend, son corps reste libre |
| Formation | Affecter Mousse seul au tour après deux puis trois séances | Refus motivé puis acceptation |
| Fournisseur | Commander 15 bois le 20 décembre avec 15 étoiles | Solde nul immédiatement, réception unique le 22 |
| Prévision | Ouvrir le sac d’octobre | 36 toupies et 64 voitures prévues, ordres existants conservés |
| Sauvegarde | Recharger à mi-usinage puis rejouer les mêmes décisions | Mêmes stocks, temps restant, courriers et bilan |
| Distribution | Charger 60 toupies et 20 voitures disponibles pour les souhaits finaux du scénario | 50 souhaits servis, 30 toupies en réserve, aucun second chargement possible |

## Essai d’équilibrage

Faire jouer deux fois la même campagne. Comparer une production immédiate de 70 toupies et 30 voitures à une stratégie qui conserve du bois et des axes jusqu’en octobre. Relever les souhaits servis, les heures supplémentaires, les invendus et le temps passé sans décision. Si les deux stratégies rattrapent toujours le retard sans effort, tester une campagne plus grande ou des créneaux de machine plus rares.
