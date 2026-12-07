# Étape 6 — Hygiène : D1 SBOM/licences · D2 versions de schémas · D3 bootstrap · D4 incidents · D5 (clos)
### *Les 5 dernières lacunes — règles écrites une fois, appliquées par le doctor*

**Statut** : design (veto build). Clôture le tour `lacunes_design.md` (6/6).

---

## D1 — Licences & SBOM **continus** (pas un instantané)

**Problème** : `NOTICE.md` est un état des lieux ; awsF prouve la dérive possible
(*« No license file is present »* sur 2 000 fichiers). Le risque : vendoriser sans
s'en apercevoir.

**Règles** :
1. **Toute intégration externe = 3 gestes dans le même commit** : copie → ligne
   `NOTICE.md` (source, licence, élément, chemin) → `licenses/LICENSE-*` si pas déjà
   présent. **Un commit de vendorisation sans NOTICE = violation** (check doctor).
2. **Registre machine** : `licenses/manifest.json` — `{path, source_repo, license,
   version/commit, added}` ; `meta doctor --sbom` le confronte à l'arbre réel :
   tout fichier sous un chemin vendorisé absent du manifest = warning `E_PRJ_007`.
3. **Politique par licence** (déjà appliquée, écrite) :
   | Licence | Règle |
   |---|---|
   | MIT / Apache-2.0 | copie possible + NOTICE + LICENSE conservés |
   | GPL / AGPL | **jamais copié** dans `meta/` — citation + lien uniquement |
   | aucun (copyright) | **patterns cités, zéro code** (awsF, longboard, big-thinkers…) |
4. **Une source = une ligne**, même si N fichiers en viennent (cleo : 1 ligne → N
   chemins listés).
- **DoD** : manifest complet sur l'existant (swf, andon, cleo patterns…) · doctor
  détecte un fichier vendorisé non déclaré · règle GPL écrite et testée (grep CI).

## D2 — Versionnement des schémas (qui bouge, comment on migre)

**Partout** des `rng`/`v1` apparus spontanément (`jury/v1`, `mcp-manifest/v1`,
`mbx.status/v1`, envelope API) — il faut **la règle**, pas plus de versions.

**Règles** :
1. **Tout artefact porteur de forme a un `schema`/`rng`** : enveloppes, receipts,
   asks, registry, manifest, erreurs (`errors.yaml` a `schema_version`).
2. **Compatibilité : N et N−1 lus** ; écrire = toujours **N** (un lecteur ancien
   continue de marcher pendant une version).
3. **Migration = script déterministe** `migrate_<artefact>_vN→vN+1` dans le même
   commit que la bump ; `doctor` signale les artefacts **vN−2** (hors fenêtre) avec
   le fix = la commande de migration.
4. **Rupture = version majeure + note dans le changelog du schéma** ; jamais de
   changement silencieux de sens d'un champ (rename = nouveau champ + ancien déprécié
   une version).
5. **Pas de schéma sans test golden** (A5) : un fixture vN−1 doit toujours se lire.
- **DoD** : liste des artefacts versionnés (8 connus) dans `docs/schemas.md` ·
  règle N/N−1 écrite · 1 migration exemple rédigée (jury v1→v2 hypothétique) ·
  fixture de lecture ancienne version dans les tests.

## D3 — Bootstrap à froid (le runbook « clé USB branchée »)

**Promesse P-0/P-1** : *copier le dossier = cloner le système* — à transformer en
séquence exécutable et vérifiable.

```
BOOTSTRAP (une machine neuve) — temps cible : < 10 min
 1. vérifier hôte     : python3, git, node (doctor les exige — tout le reste optionnel)
 2. poser le kit      : clone ou copie USB → ~/meta  (P-0 : aucun chemin absolu dedans)
 3. doctor            : ./bin/meta doctor            → vert = étape suivante
 4. dotfiles          : chezmoi init --source <repo> + apply   (~/.jev, ~/.pi, ~/.agents)
 5. secrets           : poser ~/.jev/secrets/ (600) + token_ref   [A7]
 6. projection        : ./bin/meta attach            → empreintes [A4]
 7. config effective  : ./bin/meta config effective   → vérifier hub/ports [A2]
 8. premier état      : sys.boot + trace segment machine créés [A1]
 9. usine optionnelle : /tsf init → configure → specialize [B1]
10. vert final        : doctor + smoke (factory-boot-smoke) + 1 tâche golden minimale
```
- **Le runbook vit dans `docs/BOOTSTRAP.md`** (cette séquence) + **testable** : chaque
  étape = une commande ; `doctor` couvre 1–3 et détecte 4–8 manquants avec le fix
  (`E_HAR_*`/`E_PRJ_*` déjà mappés).
- **Deuxième mode** : **reprise** (kit déjà présent) = doctor → `attach --drift` →
  config effective — pas de ré-étape 4/5 si les empreintes sont vertes.
- **DoD** : séquence en 10 lignes écrite · doctor liste les étapes manquantes avec fix ·
  cible < 10 min documentée (mesure réelle au premier bootstrap = note dans le doc).

## D4 — Runbook d'incident (détecté → réparé, sans improvisation)

**Principe** : *les drills (C8 §3) testent, ce runbook répare.* Chaque incident a :
**symptôme · détection (quel check) · commande · preuve de résolution**.

| # | Incident | Symptôme | Action | Preuve |
|---|---|---|---|---|
| 1 | **Usine en boucle** (tokens qui partent) | budget80 % lamp puis 100 % | déjà auto : PAUSED + Ask (C4/C5) · si non : `meta factory pause <id>` manuel | `factory.paused(motif)` + budget receipt |
| 2 | **Trace corrompue** | `doctor` : db KO / chaîne cassée | `meta doctor --rebuild` (db) ; segment tronqué = warning + archive du segment fautive | doctor vert + `sys.rebuilt` |
| 3 | **Mailbox plein / hub down** | outbox qui grossit, lamp hub | vérifier hub (`curl /v1/doctor`) · relancer sync v0.9 · vider processed (rétention A8) | outbox à 0 + `mailbox.delivered` |
| 4 | **Projection en dérive** | `E_PRJ_004` | lire le diff → replonger dans `.agent/` OU `attach --force` | drift = 0 |
| 5 | **Porte ouverte à tort** | incident `level.*` post-P1 | la révocation C8 est **auto** — vérifier : `level.door_close` + Ask de re-gate | porte fermée + bilan |
| 6 | **Double exécution pulse** | 2× même sortie | vérifier leases (B2) : TTL/heartbeat · test concurrent | 1 seul `lease.acquired` |
| 7 | **Disk plein** | trappe B5 | archiver (A8) + `VACUUM` + trappe en dur = pause usine | doctor `--retention` vert |
| 8 | **Secret fuité dans trace/log** | grep `env-steal` / review | **révoquer/rotate** (A7) + purger la ligne ? **NON** : marquer incident + rotation suffit (le journal ne s'efface pas — C5) | `sys.secret.rotated` + nouvelle clé |

- **Ce qui n'existe pas** : « redémarrer et croiser les doigts » — chaque ligne a une
  commande ; une commande manquante = `E_BUG_*` à créer (le runbook génère des codes).
- **Format** : `docs/RUNBOOK.md` — même table, ajout de ligne obligatoire à chaque
  drill raté (C8 : un drill raté = ligne ici + réouverture de porte).
- **DoD** : 8 incidents couverts (les drills C8 y correspondent 1:1) · chaque ligne =
  symptôme/détaction/commande/preuve · drill raté → ligne ajoutée (règle de process).

## D5 — SQLite vs fichiers : **CLOS**

Décidé et écrit dans **`design_trace.md` §1** : **journal JSONL = vérité, SQLite =
index dérivé** (les deux, jamais l'un sans l'autre) — receipts restent où ils naissent,
la trace indexe les chemins. **Aucune autre décision à prendre** : registry (B1),
budget ledger (C4), leçons (C7), décisions (C3) suivent tous la même règle.

---

## Clôture du tour lacunes (6/6)

| Étape | Livrables |
|---|---|
| 1 trépied | `design_autonomie.md` · `design_budgets.md` · `design_trace.md` |
| 2 sortie humaine | `design_team_ask.md` · `design_dod_projet.md` |
| 3 scale L4 | `design_mailbox_transport.md` · `design_cycle_usines.md` |
| 4 ergonomie | `design_config.md` · `design_erreurs.md` · `design_projection.md` |
| 5 le reste | `design_reste.md` (11 dossiers) |
| **6 hygiène** | **ce document (D1–D5)** |

**25 lacunes → 11 documents de design + 1 clôture = 0 angle mort identifié restant.**
Prochaine étape logique (quand le veto build se lèvera) : la file d'exécution ordonnée
déjà écrite dans `spec_api_systeme.md` §6 + `audit_best_of_n.md` §2, en partant de
`design_trace.md` (socle de tout le reste).
