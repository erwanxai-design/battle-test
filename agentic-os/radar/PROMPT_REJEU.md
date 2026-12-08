# Prompt de mise en œuvre — rejeu hors ligne du tri RADAR

À transmettre à la prochaine session de code. Ce brief concerne le benchmark, pas l’intégration au Kernel.

## Contexte

Lis d’abord [l’audit OpenDevIndex](../golden_benchmarks/radar/OPENDEVINDEX_AUDIT.md). La règle RADAR est `score > seuil` pour les candidats déjà notés. La mission ci-dessous porte sur l’étape antérieure : les candidats qui restent en attente avant même d’être enrichis. Le prototype Python exploratoire n’est pas inclus dans cette passation.

## Mission

Implémente un rejeu hors ligne qui part des candidats `new` et compare deux stratégies sur les **mêmes instantanés et au même budget d’enrichissement par lot** :

1. **Témoin OpenDevIndex** : trier par nombre de sources distinctes décroissant, puis par maximum d’étoiles signalées dans les sources décroissant, comme dans `enrich_pending()`. Documenter le départage des égalités.
2. **Variante avec réserve** : garder une part configurable du budget pour les candidats peu signalés. Définir explicitement ce groupe et le départage ; ne pas sélectionner deux fois le même candidat. Si la réserve ne peut pas être remplie, rendre les places au tri principal.

L’instantané de watchlist livré dans `inbox/opendevindex_session.zip` peut servir de premier lot réel. Ne le présente pas comme un historique complet. N’invente ni métadonnées historiques ni annotations manquantes. Un candidat non annoté reste **inconnu**, pas négatif. Si aucune annotation réelle n’est disponible, livrer un export annotable, sans prétendre mesurer la qualité du tri.

Conserve deux verdicts distincts dans le format d’annotation : **« outil à étudier »** et **« ticket justifié »**. Le second décrit une action concrète, sa cible et sa preuve. Le premier suffit pour évaluer le tri d’enrichissement ; le second reste réservé à l’évaluation de la mise en file.

## Livrables et critères de revue

- Une commande locale reproductible, documentée, sans appels réseau ni effet de bord sur le Kernel.
- Un rapport par lot : ordre et places consommées, candidats sélectionnés ou laissés en attente, couverture des annotations et nombre de candidats utiles retrouvés **sur le sous-ensemble annoté**. Signaler les métriques qui ne sont pas calculables. Comparer les candidats gagnés et perdus par la variante, pas seulement les totaux.
- Des tests déterministes : ordre du témoin, égalités, budget égal, réserve vide et réaffectation, absence de doublons, traitement des annotations manquantes et reproductibilité du rejeu.

**Hors périmètre :** nouveau modèle de scoring, modification de la règle `score > seuil`, branchement au Kernel, accès live aux sources et création de tickets réels.
