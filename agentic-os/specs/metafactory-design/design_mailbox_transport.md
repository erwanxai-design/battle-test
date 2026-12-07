# B3 — Transport du mailbox inter-usines (le choix réseau)
### *Du format à la ligne : comment une usine parle à une autre, sur 3 machines, sans casser P-0/P-1*

**Statut** : design (veto build). **Dépend de** : `engines/kernel/mailbox/README.md`
(format + adapter, fait) · `design_trace.md` (`mailbox.*`, idempotencyKey) ·
`spec_api_systeme.md` (routes 11–12) · `arborescence_hote_meta.md` §4 (P2P Iron).
**S'appuie sur** : agentum (`a2a` wire, `protocol` tokens, leases) · agentmbx (claim,
live-holder) · canon (*blocs distants*).

---

## §1 — Décision en un coup d'œil

> **Hub-and-spoke HTTP en LAN (v1) + outbox file-backed + fallback disque (v0.9),**
> **A2A signé en P2P (v2, P2P Iron).**

Trois époques, **une seule enveloppe** (celle de la spec mailbox) — le transport change,
le format non :

| Époche | Transport | Quand | Sécurité |
|---|---|---|---|
| **v0.9 « sneakernet »** | fichier dans `factories/mailbox/outbox/` + sync disque/USB/rsync | **immédiat** : marche hors réseau (clé USB = P-0) | P-0 : machine physique |
| **v1 « hub LAN »** | **HTTP POST/GET** vers l'API du hub (`POST /v1/mailbox/send`, `GET …/inbox` — déjà dans la spec) | dès que 2 machines se voient | bind LAN `product_bind` + **`X-Meta-Token`** (spec §5) |
| **v2 « P2P Iron »** | wire **A2A 1.0** (agent cards, codecs — `packages/a2a` d'agentum = référence) + signatures | passe P2P Iron §4 (i2i, cccc…) | signature d'enveloppe + négociation |

**Pourquoi HTTP hub d'abord** : l'API existe déjà en spec (routes 11–12), zéro nouveau
composant, testable au curl, et le hub a un sens méta (la **L4 = le point qui administre
la mailbox — le canon dit exactement ça**). **Pourquoi pas agentmbx maintenant** : CLI
externe non présente sur nos machines (P-1 : rien d'imposé) — reste l'implémentation de
référence de l'adapter, pas le transport.

## §2 — Topologie

```
            ┌──────────── mac-omarchy ────────────┐
            │  usines L1/L2 (outbox locale)       │
            └──────────────┬──────────────────────┘
                           │ HTTP (LAN) / sync disque
┌── legion ────────────────┼──────────────────────────────┐
│  usines (outbox locale)  │                              │
└──────────────┬───────────┘                              │
               ▼                                          ▼
        ┌──────────────────────────────────────────────────────┐
        │  TOUR — hub L4 : API mailbox + boîtes physiques      │
        │  factories/mailbox/<mbx>/inbox/  (+ registre)        │
        │  metafactory (L4) = propriétaire du hub              │
        └──────────────────────────────────────────────┬───────┘
                                                       │ v2 : A2A direct (phase out)
```
- **1 hub** (tour) · les autres machines = **agents de livraison** (poussent/tirent).
- P2P v2 remplace le hub pour les paires qui se voient, le hub reste **annuaire +
  boîte de dernier recours** (jamais un SPOF silencieux : §5).

## §3 — Sémantique de livraison (au moins une fois, jamais deux)

```
sender : envelope validée (schema.mail.json, idempotencyKey OBLIGATOIRE)
  → outbox locale : mailbox.outbox.enqueue (état durable — jamais en mémoire)
  → push POST /v1/mailbox/send  (retry exponentiel, backoff, max N)
hub    : vérifie token + schema + MBX_NAME
  → écrit inbox/<to>/<id>.json  (l'écriture = delivery)
  → répond {ok:true, delivered:true | duplicate:true}
receiver: inbox/ = file de travail ; claim/release (spec §3) ; traite puis archive
  → mailbox.processed (trace)
```
- **Au moins une fois** (retry) + **idempotencyKey en UNIQUE côté hub** (déjà conçu
  dans `design_trace` §5 table `mailbox`) → **exactly-once observable**.
- **Ordre** : pas de dépendance à l'horloge (skew inter-machines) — ordre = `seq` par
  paire (from,to) si besoin, sinon indéfini = le protocole le gère déjà (SAT : chaque
  message indépendant).
- **Pull aussi** : `GET inbox` = les machines hors-LAN (ou derrière NAT) tirent quand
  elles peuvent — le push n'est pas obligatoire.

## §4 — Ce que la spec existante ne couvre pas (à ajouter au spec, design)

| Point | Décision |
|---|---|
| Qui est le hub ? | **tour** (L2 factories hub de l'arbre) ; config `[mailbox] hub = http://…` dans meta.toml (précedence A2) |
| Boîtes distantless | chaque machine a son **chemin local** de boîtes ; le hub détient la copie canonique des boîtes « projet » ; boîtes propres à une machine = locales uniquement (pas de sync) |
| TTL / nettoyage | message traité → archivé `processed/` ; rétention = politique A8 (à définir) ; outbox = jamais purge sans delivery ou abandon HTL |
| Annuaire des boîtes | `mailbox/registry.json` (nom → machine) — dérivé, régénérable, **live-holder check** (spec §4) avant routage : boîte tenue = machine vivante, sinon warning + omission |
| Découverte LAN | v1 : config statique (3 machines connues) ; mDNS = hors périmètre (trop tôt) |
| Gros corps | **interdit** : `body` ≤ 4 Kio (spec schema) — le lourd passe par chemin (`payload.path`, P-0) |

## §5 — Modes de défaillance

| Panne | Comportement |
|---|---|
| Hub éteint | outbox persiste + backoff ; lamp « hub down » ; **aucune perte** ; la machine continue (SAT : pas d'erreur dure au sender) |
| Réseau coupé | bascule auto **v0.9** (outbox → sync disque quand le mount revient) |
| Double livraison | idempotencyKey UNIQUE → `duplicate:true`, zéro effet |
| Token volé/faux | 401 → outbox reste en place + alerte owner (pas de drop) |
| Boîte morte (pas de holder) | live-holder check → omit + warning avec `fix` (règle agentmbx : jamais de takeover) |
| Horloge fausse | pas d'ordre temporel requis (§3) ; les ts restent indicatifs |
| Hub compromis | v2 : signatures A2A vérifiables **même via le hub** (il devient store-and-forward aveugle) |

## §6 — Lien avec le reste

- **API** : routes 11–12 = surface v1 (le build API et le mailbox se font dans le même
  chantier) ; outbox = table `trace` + fichiers (design_trace `mailbox.*`).
- **C4** : un envoi coûte → ligne budget (egress ≈ 0 en LAN, mais comptée).
- **C1** : classe `net-egress` — LAN hub = allowlist par défaut, hors-LAN = HTL.
- **B6** : c'est le **premier état réellement sync entre machines** — le prototype de la
  sync trace plus tard (même mécanique : segments + idempotencyKey dedup).
- **L4** : admin du hub = `metafactory-agent` (canon §3.1 « gestion… mailbox »).

## §7 — DoD du design

- [ ] 3 époques tranchées (disque → HTTP hub → A2A), une seule enveloppe
- [ ] au-moins-une-fois + UNIQUE idempotencyKey = exactly-once observable, écrit
- [ ] 7 modes de défaillance avec comportement explicite (zéro perte, zéro drop silencieux)
- [ ] hub = tour, annuaire dérivé, live-holder check avant routage
- [ ] body ≤ 4 Kio (le lourd = chemin) ; token + bind LAN ; C1 allowlist egress
- [ ] aucun nouveau composant à installer pour v0.9/v1 (P-1 préservé)
