# Niveau 2 — prototype des trois arènes

Ce prototype **local et déterministe** illustre les décisions du niveau 2. Il ne constitue pas encore les arènes autonomes ou sécurisées décrites par la spécification.

## Exécuter

```sh
cd agentic-os
cargo test --workspace
cargo run -p arenas
```

Les chemins des données sont résolus depuis le manifeste de la crate. Le lancement écrit `2c_red_blue/regressions.json`, séparé du golden benchmark immuable ; les relancements réutilisent cette archive. Pour remettre la démonstration à zéro, supprimer ce fichier.

## Contenu et limites

- **2A Tournoi** : trois profils synthétiques, mêmes tâches et compteurs remis à zéro à chaque époque, élitisme et mutation déterministe avec taille de population conservée. Les noms ReAct, Swarm et Actor ne désignent **pas** de véritables agents exécutés. Le score utilise la formule de la spécification avec poids de qualité = 1 et pénalité fixe de 2 en cas de crash. Succès, latence et tokens sont simulés ; le score scalaire n'est pas un calcul de frontière de Pareto.
- **2B Spéciation** : comparaison mère/enfant sur les mêmes tâches, avec trois décisions indicatives (promotion, niche, extinction). La niche est illustrée par un taux de succès global, pas un benchmark spécialisé. Il n'y a ni branches Git réelles, ni pression de sélection, ni quarantaine ou déploiement.
- **2C Red/Blue** : un parseur JSON jouet trop permissif est confronté à des requêtes artificielles. Les requêtes non rejetées sont archivées ; le filtre strict est évalué contre toute l'archive et les requêtes légitimes, puis déclaré admissible ou non **dans cette démo uniquement**. L'Elo n'est pas persisté entre les exécutions. Il n'y a ni agents adversariaux réels, ni proxy de chaos, ni cristallisation effective. Le filtre ne résout pas les injections de prompt.

Les tâches de `golden_benchmarks/suite.json` ne sont **pas** exécutées ni utilisées pour juger ces candidats. Les arènes simulées ne sont pas reliées au scheduler du Kernel, au proxy FD, aux verdicts signés de l'Axiome ou aux cages. Un mode de tournoi distinct est raccordé expérimentalement au juge et au scheduler : voir ci-dessous. Le branchement à ces mécanismes et l'exécution de vrais benchmarks sont nécessaires avant toute promotion réelle ; l'intégrité de l'archive de régression mutable n'est pas protégée. Ne pas utiliser ce prototype pour exécuter des candidats non fiables ou pour tirer des conclusions de sécurité.

Le support Wasm du Kernel reste optionnel et n'a pas été vérifié sur l'environnement courant ; voir `kernel/README.md`.

## Tournoi de programmes locaux (premier pas non simulé)

```sh
cargo run -p arenas -- --real
```

Cette commande exécute **deux scripts Python de confiance** sur cinq tâches communes. La suite supplémentaire `2a_tournament/benchmarks/local_suite.json` est vérifiée avec un SHA-256 compilé dans l'exécutable avant de démarrer les candidats. Le juge Rust envoie uniquement l'entrée de la tâche par stdin et compare le JSON de sortie à la valeur attendue ; les erreurs de processus, les réponses mal formées, la sortie supérieure à 16 Kio et les dépassements du délai de 2 secondes entraînent un échec. Le rapport local `2a_tournament/local_report.json` contient les résultats, délais et hashes des scripts. Il est remplacé à chaque exécution et n'est pas signé. Le classement affiché est par nombre de réussites, sans départage à la latence et sans promotion.

Le script `incomplete.py` contient un défaut intentionnel pour vérifier le rejet : le résultat attendu de la démo est 5/5 pour `reference` et 4/5 pour `incomplete`. Les durées réelles varient. Les tests automatisés couvrent notamment les erreurs de réponse, le timeout, le code de sortie et le plafond de sortie.

**Limites importantes :** cette suite locale ne remplace pas `golden_benchmarks/suite.json`, qui reste inchangé ; ce dernier n'est toujours pas exécuté par le tournoi. Les candidats tournent directement sur l'hôte, avec accès au système de fichiers et à l'environnement : ils peuvent donc lire les réponses. Le délai ne contrôle que le processus direct et ne constitue pas un confinement des descendants. Le hash du script est informatif, sans protection contre une modification entre lecture et exécution. Ne lancer que les scripts de confiance fournis. Les tokens FD, l'Axiome, les verdicts signés, le scheduler et la fitness complète ne sont pas encore reliés au tournoi réel ; le test n'est ni adversarial ni sûr pour des candidats non fiables.

## Tournoi intégré Axiome + Kernel (expérimental)

```sh
cargo run -p arenas -- --integrated
```

Ce mode exécute les deux scripts `agents_integrated/` et raccorde trois éléments :

1. **Juge Axiome** (`axiom/src/arena_judge.rs`) : vérifie les hashes du golden benchmark Axiome et de la suite locale ; charge et exécute **uniquement les cinq tâches de la suite locale**. Il compare chaque sortie JSON à la réponse attendue et signe chaque verdict Ed25519 avec une clé éphémère. Une tâche, son résultat, le hash de la suite, le hash informatif du script, le délai et les unités facturées figurent dans le verdict signé. Le consommateur vérifie la signature avec la clé obtenue directement auprès du juge en mémoire.
2. **Proxy FD de démonstration** : reçoit une requête JSON, répond par un stub et compte les mots du prompt comme unités. Il refuse une requête avant qu'elle ne dépasse le quota. Ce ne sont **pas** des tokens LLM réels et aucun modèle n'est appelé.
3. **Scheduler Kernel** : attribue 400 unités au tournoi sur 1000 au total. L'orchestrateur séquentiel réserve 10 unités avant chaque tâche, puis rembourse le solde d'après le verdict vérifié. En cas d'erreur, la réservation reste débitée jusqu'à l'arrêt du processus. Le remboursement ne porte pas d'identifiant de réservation : cette API ne convient pas à un usage concurrent ou non fiable.

À l'exécution vérifiée : référence 5/5, candidat défectueux 4/5, 30 unités utilisées sur 400. Le rapport `2a_tournament/integrated_report.json` contient verdicts, signatures et clé publique, mais **le rapport n'est pas signé dans son ensemble**. La clé est générée à chaque lancement ; une clé incluse dans le même fichier que les signatures n'authentifie pas leur origine auprès d'un lecteur externe. Il faut un canal de confiance ou une identité durable pour cela. Le hash de script est lu avant l'exécution et ne garantit pas l'absence de modification entre les deux opérations.

**Sécurité et portée :** les candidats tournent sans Landlock ni isolation réseau dans ce mode et peuvent lire les réponses sur disque. N'utiliser que les scripts fournis, de confiance. Le timeout n'isole pas les processus descendants. Dans ce mode de tournoi, les arènes 2B et 2C ne sont pas exécutées ; il n’y a ni promotion ni rejouement Red/Blue. Une expérience 2B séparée est décrite plus bas. L'intégrité du golden benchmark Axiome est vérifiée, mais ses tâches de diagnostic **ne sont pas exécutées** par ce mode.

## Confinement expérimental du tournoi intégré

```sh
cargo run -p arenas -- --confined
```

Sur Linux x86-64 compatible, ce mode démarre les mêmes scripts de confiance avec des restrictions supplémentaires, qui doivent toutes s'appliquer ou le lancement échoue :

- Landlock **ABI 2** pleinement appliqué : accès lecture/exécution aux répertoires système nécessaires à Python, lecture du script candidat seulement, pas d'accès au répertoire du benchmark ; les accès en écriture couverts par Landlock sont refusés.
- Seccomp : refus notamment de la création et connexion de sockets, des appels de communication réseau listés dans `axiom/src/arena_confinement.rs`, d'`io_uring`, de `fork`/`clone`, de `ptrace` et de `truncate`/`ftruncate` (non couverts par Landlock ABI 2). Le FD proxy hérité reste utilisable par `read`/`write`.
- Descripteurs supplémentaires marqués close-on-exec ; limites CPU, mémoire virtuelle et core dump ; environnement de l'enfant vidé à l'exception du FD proxy.

Une sonde automatisée vérifie que la lecture du golden benchmark, la création de sockets TCP/UDP et Unix, l'écriture dans `/tmp` et le fork sont refusés, tout en vérifiant que le proxy FD fonctionne. Un autre test vérifie qu'une erreur de configuration empêche le lancement. Sur cet environnement, le tournoi obtient 5/5 et 4/5, avec 30 unités de stub facturées. Le résultat signé comporte le mode de confinement ; le rapport est `2a_tournament/confined_report.json`.

**Ce n'est pas une cage de production.** Le filtre seccomp est une liste de blocage non exhaustive ; les racines système restent lisibles/exécutables. Il n'y a pas de namespace réseau ou utilisateur, de cgroups, de limite globale sur l'ensemble des ressources, d'audit externe ni de garantie contre toutes les voies de contournement. La préparation dans `pre_exec` utilise des opérations non garanties async-signal-safe dans un processus potentiellement multithreadé. Le hash du script reste sujet à une course entre lecture et exécution. Les tests couvrent seulement les cas explicitement essayés. N'exécuter que les scripts de confiance fournis, même en mode confiné. Sur un système incompatible, la commande doit échouer plutôt que basculer en mode non confiné ; `--integrated` reste explicitement non confiné.

## Spéciation locale avec branches Git et juge (2B)

```sh
cargo run -p arenas -- --speciation
```

L'expérience crée un **mini-dépôt privé temporaire**, sans modifier ni initialiser le dépôt du projet. Elle épingle d'abord par SHA-256 le script de confiance `agents_integrated/incomplete.py` ; si ce fichier change, elle refuse de continuer. Elle committe la mère sur `main`, crée deux vrais worktrees et branches Git, applique dans chacun une seule mutation prédéfinie puis committe :

- `spec/fix-tri` : réparer le tri ;
- `spec/regression-somme` : ajouter volontairement une erreur dans la somme.

La mère et les deux enfants passent la **même suite locale de cinq tâches** sous le juge et le confinement expérimental décrits plus haut. Les signatures Ed25519 et les hashes de source sont vérifiés en mémoire ; l'arène 2B réserve 10 unités de stub par tâche et rembourse le solde. Résultat observé : mère 4/5, correction 5/5, régression 2/5, soit 45 unités utilisées sur 350. Le scheduler est créé pour cette seule exécution : son budget n’est ni persistant ni partagé avec les autres commandes.

La règle locale d'éligibilité est : **5/5 et amélioration strictement supérieure à 10 % du taux de réussite de la mère**. Elle classe la correction `ELIGIBLE_DEMO_UNIQUEMENT` et rejette l'autre mutation. Ce score n'est pas la fitness complète de la spécification. L'éligibilité est un résultat de laboratoire, **pas une promotion, un merge, ou un déploiement**.

Deux fichiers sont produits dans `2b_speciation/` :

- `speciation_report.json` : branches, commits, hypothèses, décisions et verdicts signés ;
- `speciation.bundle` : historique Git exporté, avec les trois branches, récupérable par `git clone arenas/2b_speciation/speciation.bundle mon-lab` puis `git -C mon-lab branch -a`.

Le rapport contient le SHA-256 du bundle pour vérifier leur cohérence accidentelle. Ni ce rapport ni le bundle ne sont authentifiés globalement ; la clé de signature est éphémère et livrée dans le même rapport. Les deux fichiers sont remplacés séparément : après interruption, vérifier leur hash commun. Les worktrees temporaires sont supprimés à la fin normale ; un arrêt brutal peut laisser des fichiers dans le répertoire temporaire.

**Périmètre :** mutations codées à l'avance et appliquées à un seul script de confiance, sans détection de pression sélective ni agent mutateur. Les cinq tests locaux servent aussi à l'évaluation de la mutation ; il n'existe pas encore de jeu indépendant ni de calcul complet de fitness. Les tâches du golden benchmark d'origine ne sont pas exécutées. Pas de fusion dans le projet ni de routage en production ; 2C reste indépendant. Le confinement n'est pas une sandbox pour code hostile. Git, Python 3 et Linux x86-64 compatibles Landlock/seccomp sont requis ; en cas d'échec du confinement, l'expérience s'arrête.
