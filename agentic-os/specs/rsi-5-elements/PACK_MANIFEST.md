# PACK — the system that builds the systems (v2, English mirror)
Generated: 2026-12-03 · workspace 21 MB · **build veto active**
English mirror of `pack_construction_metafactory.zip`: all content translated FR→EN; structure (paths, tables, trees) identical to the French pack. The French pack remains the canonical reference.

## INCLUDED

| # | Element | Files | Size | Role |
|---|---|---|---|---|
| 1 | `meta` | 1529 | 16979 K | the kit (skeleton + integrations + jury.py + mailbox/mcp specs + prompts) |
| 2 | `dotfiles` | 9 | 7 K | chezmoi L0 repo (3 machines, hook tested) |
| 3 | `audit_arbres` | 30 | 4886 K | unique proof of citations (30 trees, authoritative) |
| 4 | `metafactory` | 6 | 19 K | L1: verbatim NIVEAUX_TSF canon + 4 templates TSF1-4 + conversation prompt |
| 5 | `agents_niveaux.md` | 1 | 6 K | ~57 agents x levels L1-L4/HTL |
| 6 | `arborescence_hote_meta.md` | 1 | 12 K | session .md deliverable |
| 7 | `arborescence_meta.md` | 1 | 74 K | session .md deliverable |
| 8 | `au_dela_swf_tinyfactory.md` | 1 | 13 K | session .md deliverable |
| 9 | `audit_P1_P6.md` | 1 | 16 K | session .md deliverable |
| 10 | `audit_best_of_n.md` | 1 | 10 K | session .md deliverable |
| 11 | `audit_cleo.md` | 1 | 7 K | session .md deliverable |
| 12 | `audit_sources_usines.md` | 1 | 8 K | deep-dive 5 repos (agentum, awsF, longboard, big-thinkers, indy) |
| 13 | `coherence_design.md` | 1 | 5 K | cross-pass: 6 contradictions fixed, V1-V6 |
| 14 | `criblage_repos.md` | 1 | 24 K | session .md deliverable |
| 15 | `design_autonomie.md` | 1 | 5 K | C1: levels A0-A4, 9x5 matrix, promotion/degradation |
| 16 | `design_budgets.md` | 1 | 4 K | C4: 5 accounts, ledger, fail-closed 80/100% |
| 17 | `design_config.md` | 1 | 4 K | A2: 6 layers, per-key provenance |
| 18 | `design_cycle_usines.md` | 1 | 8 K | B1: 5 CRUD states, registry, auto-pause |
| 19 | `design_dod_projet.md` | 1 | 5 K | C8: 5 doors P0-P4, 6 drills, golden tasks |
| 20 | `design_erreurs.md` | 1 | 4 K | A3: 10-zone taxonomy, 3-face mapping |
| 21 | `design_hygiene.md` | 1 | 7 K | D1-D5: SBOM, schemas, bootstrap, runbook, D5 closed |
| 22 | `design_mailbox_transport.md` | 1 | 7 K | B3: disk -> HTTP hub -> A2A, exactly-once |
| 23 | `design_projection.md` | 1 | 5 K | A4: manifest+generate, drift, CAAMP blocks |
| 24 | `design_reste.md` | 1 | 11 K | B2/B4/B5/B6/C5/C6/C7/A5-A8 (11 folders) |
| 25 | `design_team_ask.md` | 1 | 6 K | C3: single Ask, 10 triggers, decision ledger |
| 26 | `design_trace.md` | 1 | 6 K | A1/D5: truth journal + derived SQLite, envelope, 11 prefixes |
| 27 | `document_combine_swf_tinyfactory.md` | 1 | 13 K | session .md deliverable |
| 28 | `kit_complet_sources_csv.md` | 1 | 12 K | session .md deliverable |
| 29 | `lacunes_design.md` | 1 | 12 K | 25 gaps -> 6/6 closed (progress) |
| 30 | `mission_execution_24_7.md` | 1 | 12 K | session .md deliverable |
| 31 | `mission_rsi_5_elements.md` | 1 | 16 K | session .md deliverable |
| 32 | `pouppees_russes_methodes_machines.md` | 1 | 15 K | session .md deliverable |
| 33 | `repos_derives_indydevdan.md` | 1 | 17 K | session .md deliverable |
| 34 | `spec_api_systeme.md` | 1 | 9 K | API 15 routes + v1.1 routes + MCP 4 servers/14 tools |
| 35 | `spec_meta_systeme_plan.md` | 1 | 19 K | session .md deliverable |
| 36 | `transcripts_indydevdan_6mois.md` | 1 | 7 K | 25 identified ID transcripts + 5 missing |
| 37 | `pouppees_russes.svg` | 1 | 8 K | session deliverable (SVG) |
| | **TOTAL** | **1607** | **21 MB** | |

## EXCLUDED — and why

| Element | Reason |
|---|---|
| `uploads/` (7.3 MB CSV) | purged: triage closed, not relevant, re-exportable |
| `audit_p1p6/`, `audit_bestofn/`, `swf_src/`, `cleo_src/`, `src_deepdive/`, `ytx_src/` | purged scaffolds/clones — conclusions in the .md files + proof trees |
| `pack_construction_metafactory.zip` v1 | replaced by this version |
| runtime state (`factory/runtime/`, future `trace/`) | regenerated at execution |
| `.git/`, caches | never created / outside snapshots |

## Notes
1. `meta/bin/meta doctor` checks the host (P-1). 2. `chezmoi init --source dotfiles` per machine.
3. **Build veto**: build files prepared, not executed. 4. Proof = `audit_arbres/` (do not re-clone).
5. Future build order: design_trace → budgets/autonomy → API (spec §6) → best-of-N → mailbox → projections.
