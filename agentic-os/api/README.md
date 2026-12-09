# `api` — la dorsale HTTP v1 de `meta`

> **Une seule enveloppe, des routes pures, zéro dépendance serveur.**
> Réf. : `specs/metafactory-design/spec_api_systeme.md` §3–§4.

Ce crate expose les **20 routes HTTP** du système `meta` — 14 en v1, 6 en v1.1. Il ne possède
aucune logique métier : chaque route est une **projection** des autres crates
(`trace`, `control`, `radar`, `rsi`). Le journal est la seule source de vérité —
jeter le serveur et le relancer sur le même journal redonne exactement les mêmes
réponses.

## Ce que le crate garantit

| Garantie | Où c'est prouvé |
|---|---|
| Toute réponse a la même enveloppe (succès **et** échec) | `tests/routes.rs::enveloppe_respecte_le_contrat_du_corpus` |
| Chaque route déclarée par `openapi.json` est réellement routée | `openapi_declare_exactement_les_routes_routees` |
| `405 ≠ 404` : une méthode fausse n'est pas une route absente | `src/routes.rs` (tests de routage) |
| Tout payload `factory.minted` émis respecte le contrat `control` | `le_payload_mint_envoye_des_cles_literales` |
| Un journal relu garde sa chaîne intacte (y compris `radar.swept`) | `trace::replay::un_journal_avec_radar_swept_reste_intact_a_la_relecture` |
| Le serveur ne lit jamais plus de 1 Mio ni ne bloque plus de 5 s | `src/server.rs` |

## L'enveloppe

```jsonc
// succès
{ "ok": true, "value": { … }, "meta": { "rng": "api/v1", "ts": "…Z", "ms": 0 } }
// échec  — le `fix` est exécutable : il dit quoi taper, pas « erreur interne »
{ "ok": false, "value": null,
  "warning": { "code": "E_NOT_FOUND", "message": "usine inconnue : f1",
               "fix": "GET /v1/factories pour la liste des usines" } }
```

10 codes `E_*`, chacun avec son statut HTTP : `E_BAD_REQUEST` 400,
`E_UNAUTHORIZED` 401, `E_FORBIDDEN` 403, `E_NOT_FOUND` 404,
`E_METHOD_NOT_ALLOWED` 405, `E_CONFLICT` 409, `E_INVALID_INPUT` 422,
`E_LOCKED` 423, `E_INTERNAL` 500, `E_UNAVAILABLE` 503.

## Les routes

| # | Route | Lit |
|---|---|---|
| 1 | `GET /v1/doctor` | journal + budget + radar — **503 si un check échoue** |
| 2 | `GET /v1/factories` | `control::FactoryRegistry` |
| 3 | `POST /v1/factories` | mint → écrit `factory.minted` au journal |
| 4 | `GET /v1/factories/{id}/ports` | registre de ports |
| 5 | `POST /v1/factories/{id}/ports/release` | libère les ports |
| 6 | `GET /v1/prompts/{phase}` | prompts de phase |
| 7 | `GET /v1/prompts/roles/{role}` | prompts de rôle |
| 8 | `POST /v1/jury/run` | `rsi::Evaluator` — `green` ≥ 0.75, `amber` ≥ 0.5, sinon `contested` |
| 9 | `GET /v1/receipts/{id}` | receipts (404 si inconnu) |
| 10 | `POST /v1/verify` | vérification d'une preuve |
| 11 | `POST /v1/mailbox/send` | `idempotencyKey` **requis** → 400/409 |
| 12 | `GET /v1/mailbox/{to}/inbox` | boîte de réception |
| 13 | `GET /v1/status` | agrégat : journal, budgets, autonomie, usines, radar, RSI, décisions |
| 14 | `GET /v1/openapi.json` | la surface elle-même |

### v1.1 — les six routes qui ferment le cycle

| # | Route | Lit / écrit |
|---|---|---|
| 15 | `GET /v1/decisions` | le **decision ledger**, vue dérivée de `control::decisions_view` |
| 16 | `GET /v1/config/effective` | la valeur **et la couche gagnante** de chaque plafond |
| 17 | `GET /v1/factories/{id}/state` | l'état, la raison, les ports tenus |
| 18 | `POST /v1/factories/{id}/pause` | → `factory.paused`, motif facultatif mais tracé |
| 19 | `POST /v1/factories/{id}/resume` | → `factory.resumed` |
| 20 | `POST /v1/factories/{id}/retire` | → `factory.retired` + libération des ports |

`WS /ws` est **hors périmètre** (cf. spec §6, étape 4), ainsi que les 4 serveurs
MCP (spec §5).

## Trois codes d'erreur qui ne sont pas interchangeables

`retire` illustre la distinction que l'appelant doit comprendre :

| Code | Sens | Ce que l'appelant doit faire |
|---|---|---|
| **423 `E_LOCKED`** | la matrice dit `Htl` : un humain peut autoriser | **attendre** une décision ; l'Ask est déjà dans le ledger |
| **403 `E_FORBIDDEN`** | la matrice dit `Deny` (niveaux A0/A1) | **élever le niveau** d'abord ; aucun Ask n'est créé |
| **409 `E_CONFLICT`** | l'entrée est valide, l'**état** refuse (usine déjà RETIRED) | lire `/state`, puis repartir d'un état valide |

Confondre 423 et 403 ferait croire qu'il suffit d'attendre une approbation là
où l'action est simplement interdite. `POST /v1/factories/{id}/retire` est
**toujours** refusé en autonomie : `design_cycle_usines.md` impose « retire et
upgrade = toujours HTL ».

## Docteur : un vert qui ne vérifie rien ne vaut rien

`GET /v1/doctor` exécute 5 vérifications réelles et répond **HTTP 503** dès
qu'une seule échoue : `journal.configured`, `journal.chain`,
`journal.tolerant_load`, `budget.open`, `radar.sweeps`. Chaque ligne porte un
`fix` qui nomme la commande à lancer.

## Lancer

```bash
cargo run -p api --bin meta-api -- --journal /tmp/journal.jsonl --addr 127.0.0.1:8787
curl -s localhost:8787/v1/doctor | jq
```

- `--journal` : le journal à projeter (lecture tolérante, chaîne vérifiée).
- `--addr` : **avertit** au-delà de `127.0.0.1` — l'API v1 n'a pas de TLS.
- `--token` : si fourni, `X-Meta-Token` est exigé **avant tout routage** (donc
  une route inexistante répond 401, pas 404 : pas de fuite d'existence).

## Zéro dépendance serveur

`TcpListener` de la stdlib, **un thread par connexion**, corps limité à 1 Mio,
timeout de 5 s en lecture et en écriture. Pas de framework, pas de runtime
async : le serveur doit rester auditable en une lecture. Les tests ouvrent un
port éphémère (`127.0.0.1:0`) et parlent HTTP à la main.

## Pièges verrouillés par des tests

Ces trois bugs ont réellement été commis dans ce crate ; les tests existent pour
qu'ils ne reviennent pas.

1. **`json!({ CONST: v })` sérialise `"CONST"`**, pas la valeur de la constante.
   Le mint écrivait `{FACTORY_KEY: …}` et `FactoryRegistry` l'ignorait **en
   silence** → clés littérales obligatoires + test sur le payload journalisé.
2. **`radar.swept` est un événement de préfixe `sys`**, pas `radar`. La relecture
   lisait le préfixe par `split('.')` et écartait la ligne : chaîne « rompue »,
   `doctor` 503. Le préfixe se lit désormais via `trace::events::prefix_of`.
3. **Deux tests qui écrivent le même fichier temporaire se lisent entre eux.**
   `process::id()` ne distingue pas les threads d'un même binaire `cargo test` :
   utiliser un compteur atomique.

## Tests

```bash
cargo test -p api      # 43 unitaires + 27 d'intégration
cargo test -p trace    # 29, dont la non-régression radar.swept
```
