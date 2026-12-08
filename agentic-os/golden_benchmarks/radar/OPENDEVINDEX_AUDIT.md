# Audit OpenDevIndex — ce qui entre, ce qui est noté, ce qui sort

**Source locale :** `inbox/opendevindex_session.zip`, répertoire `opendevindex/`. Le snapshot
public de devindex.ai que le moteur cherche à reproduire est daté du 27 novembre 2026 : 809
outils de développement IA, 20 catégories, 81 sous-catégories. Le projet comprend un moteur
Python, un backend HTTP/SQLite (dont l’API de listes) et un frontend Astro/React. Il ne s’agit
ni du pipeline privé de devindex.ai ni d’un système de gestion de tâches.

## La chaîne de traitement

| Étape | Unité / décision | Repère dans le ZIP |
|---|---|---|
| Découverte | GitHub Search et Trending, Awesome, Show HN, RSS, issues du site, inbox. Les liens convergent vers des fiches d’outils candidats, dédoublonnées et historisées sous `data/watchlist/`. Les issues de correction/taxonomie suivent un flux séparé (`fixes.json`). | `engine/odi/watch/{sources,store,core}.py` |
| Attente d’enrichissement | Les candidats `new` passent d’abord par un tri **nombre de sources distinctes, puis étoiles signalées**. Budget par lot ; faute de quota GitHub, les dossiers concernés restent en attente. La priorité 0–100 n’existe pas encore. | `watch/core.py:62–81` |
| Enrichissement et revue | Métadonnées, README/site, contrôle de périmètre et doublons, description, catégories/tags, priorité. La revue ordonne les candidats `enriched` et `watch` par priorité. `watch` mesure l’évolution des étoiles ; `filtered` et `duplicate` ne sont pas des rejets manuels. | `watch/enrich.py`, `watch/core.py:84–103,220–239` |
| Admission | Par défaut humaine. `auto_accept` est optionnel : seulement les `enriched`, avec `priority >= seuil` et confiance de classement suffisante. L’acceptation écrit le catalogue (seed et curation) et la provenance. Elle ne lance ni tâche ni agent. | `watch/core.py:106–171`, `pipeline.py` |
| Publication | Le moteur combine le catalogue et les signaux, calcule les rangs et produit `public/data/tools/live/index.json`. C’est un index public d’outils, distinct de la watchlist. | `engine/odi/{build,scoring,signals}.py` |

### Quatre valeurs à ne pas confondre

- **Pertinence textuelle** : similarité cosinus maximale avec une fiche existante, à partir d’un index TF-IDF. Elle mesure la ressemblance avec le catalogue, pas l’utilité ni la nouveauté. `watch/text.py:104–143`.
- **Confiance de classement** : part de vote de la sous-catégorie (voisins TF-IDF + prototypes), pas une probabilité d’admission. Dans `auto_accept`, une sortie LLM sans `validation_issues` reçoit `1.0` par convention, pas par calibration. `watch/text.py:125–138`, `watch/core.py:163–170`.
- **Priorité de revue** : score 0–100 du candidat enrichi. Contributions maximales : ressemblance 40, popularité logarithmique 25, sources 15, âge ≤180 jours 10, traction étoiles/HN 10, proposition explicite issue/inbox 10 ; total plafonné à 100. `watch/enrich.py:143–153`.
- **Score publié** : score brut des outils intégrés, qui mêle poids de sous-catégorie, rang éditorial, popularité, activité, momentum et résidu de curation. Rang dans la sous-catégorie et score affiché 20–100 par min–max global. Un outil peut changer de score affiché sans avoir changé lui-même. `engine/odi/scoring.py:44–96`.

**Exécution vérifiée :** 102 tests `pytest` verts dans une extraction temporaire. La suite vérifie
la reproduction du snapshot, des invariants du score et du rang, des parseurs, du classement et de
l’intégration inbox → catalogue → site ; ce n’est pas un benchmark indépendant de l’admission.
Le mode `reference` réutilise signaux et rangs du snapshot ; les ajustements éditoriaux sont ajustés
sur ce même snapshot. La fidélité n’est pas une validation prédictive. Dans le dernier journal livré
(1er décembre), la watchlist compte 415 candidats : 330 `new`, 35 `enriched`, 31 `duplicate`, 19
`filtered`, aucun `accepted` ou `rejected`. Le run signale aussi 14 enrichissements en attente de
quota ; ni le déficit de labels ni la couverture d’enrichissement ne doivent être cachés par un score.

## Projets comparables : code et tests lus

| Projet et révision | Mécanisme vérifié | Test transposable |
|---|---|---|
| [Amazing Software Factories](https://github.com/paul-gross/amazing-software-factories/tree/aad864294f5a02c9af9fe9cc4f132982d0e55f74) | `asf/watch.py` : nomination, filtrage léger puis critères d’activité récents ; admission et mesure restent distinctes. | Un pic d’une semaine ne valide pas un mois calme ; un jeune dépôt n’est évalué que sur son historique disponible ; reprendre un lot interrompu ou laissé en attente. `tests/test_logic.py` : suite locale, 90 tests verts. |
| [new-term-radar](https://github.com/zhuyansen/new-term-radar/tree/0352e33ea97a09d7f985ea7ac3fea3a70a5cd12d) | `radar/breakout.py`, `radar/review.py` : vitesse moyenne ou saut récent, revue différée contre la propre ligne de base du signal et mesure de l’avance. | Un ancien pic ne compte pas comme détection ; absence de données distincte d’un échec ; préserver les nouvelles percées dans le top. 14 tests `breakout or review` exécutés et verts. |
| [ecosyste.ms Science](https://github.com/ecosyste-ms/science/tree/0c3153691adc1e7fb1a51e89f7b270b1662f96e7) | `app/services/science_score_calculator.rb`, `docs/science-score.md` : score par familles de preuves et détail enregistré ; plafond partagé entre identifiants et références redondants ; l’admission éditoriale reste une décision distincte. | Un papier et ses copies DOI/README ne comptent qu’une fois ; conserver des preuves indépendantes ; auditer les cas près du seuil, ainsi que les variations par cohorte. Tests Ruby lus, non exécutés. |
| [npms-analyzer](https://github.com/npms-io/npms-analyzer/tree/bfee077ab3dc7a2a6a5bea20895500e143234a7b) | `lib/scoring/{aggregate,score}.js` : normalisation par agrégats populationnels et courbe de Bézier, scores distincts qualité/maintenance/popularité. La file contient les paquets à analyser, pas des tâches. | Exposer les composantes ; mesurer la stabilité face aux extrêmes et aux changements de population, plutôt que reprendre la courbe pour fixer un seuil de ticketing. Tests JS lus, non exécutés. |

## Suite recommandée

1. **Annoter deux décisions différentes** : « mérite d’être indexé / investigué comme outil » et,
   s’il existe une opportunité concrète, « mérite ce ticket, pour cette cible, avec cette preuve ».
   N’utiliser ni la popularité future ni le rang de catalogue comme vérité terrain de ticketing.
2. **Rejouer les lots dès la découverte, pas seulement les candidats `enriched`.** Vérifier le
   rappel sous budget d’enrichissement (ordre actuel contre une variante réservant une part du lot
   aux candidats peu signalés), la précision et le rappel à l’admission/ticketing, les tickets par
   semaine et les délais. Séparer chronologiquement réglage et test ; ne pas laisser les alias ou
   signaux du même outil traverser la coupure. Ventiler par source, âge, popularité et données absentes.
3. **Tester d’abord les invariants.** Même preuve recopiée sur trois sources, pic sans tâche,
   vieux dépôt qui redémarre, dépôt neuf à historique court, produit sans GitHub, alias, égalité
   au seuil, bruit à fort volume. Comparer les composantes par ablation. Pour le momentum, si les
   historiques sont suffisants, opposer au delta brut un écart à une médiane glissante, sans
   confondre « pas d’historique » et « aucune progression ».
4. **N’augmenter la complexité qu’en présence d’une erreur observée.** Si TF-IDF manque les
   formulations nouvelles, comparer une recherche hybride lexicale + embeddings, au rappel des
   preuves pertinentes à `k` constant. Si la décision binaire reste insuffisante, comparer une
   régression logistique à la grille sur un test récent, à volume égal. Un ranker supervisé n’est
   justifié que si l’ordre des `k` premières places est un problème mesuré ; il ne remplace pas
   le seuil strict `score > seuil` qui ouvre un ticket.

Un prototype exploratoire Python, non inclus dans cette passation, a testé l’étape de seuil sur
12 cas fictifs. Il ne mesure ni les pertes en amont ni l’admission d’outils réels. Le
[prompt de mise en œuvre](../../radar/PROMPT_REJEU.md) décrit le prochain incrément.
