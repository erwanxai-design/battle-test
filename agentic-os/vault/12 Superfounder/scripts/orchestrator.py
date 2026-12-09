#!/usr/bin/env python3
"""Orchestrateur Superfounder Global OS : registre des 13 agents.

Usage :
    python3 scripts/orchestrator.py list
    python3 scripts/orchestrator.py show <slug>
    python3 scripts/orchestrator.py switch <slug>
    python3 scripts/orchestrator.py validate
    python3 scripts/orchestrator.py compare <critère>

Critères de comparaison : secteur, ville, audience, offre, socle, nom, entreprise.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGISTRY = ROOT / "registry.json"
PERSONAS_DIR = ROOT / "personas"


def load_registry():
    with open(REGISTRY, encoding="utf-8") as f:
        return json.load(f)


def get_persona(slug):
    for p in load_registry()["personas"]:
        if p["slug"] == slug:
            return p
    return None


def cmd_list():
    reg = load_registry()
    print(f"{reg['system']} v{reg['version']} (noyau {reg['kernel_version']}) — {len(reg['personas'])} agents\n")
    print(f"{'Slug':<22} {'Dirigeant':<20} {'Entreprise':<32} {'Socle'}")
    print("-" * 95)
    for p in reg["personas"]:
        print(f"{p['slug']:<22} {p['name']:<20} {p['company']:<32} {p['socle']}")


def cmd_show(slug):
    p = get_persona(slug)
    if not p:
        print(f"Agent inconnu : {slug}. Voir : python3 scripts/orchestrator.py list")
        sys.exit(1)
    print(f"# {p['name']} — {p['company']}")
    print(f"Slug      : {p['slug']}")
    print(f"Secteur   : {p['sector']}")
    print(f"Lieu      : {p['location']}")
    print(f"Audience  : {p['audience']}")
    print(f"Offre     : {p['offer']}")
    print(f"Dépôt src : {p['source_repo']}")
    print(f"Socle     : {p['socle']}")
    d = PERSONAS_DIR / slug
    print(f"Dossier   : personas/{slug}/")
    for sub in ["01_About-Me", "02_Contexte", "05_Departements"]:
        exists = (d / sub).exists()
        print(f"  {sub:<18} : {'OK' if exists else 'MANQUANT'}")


def cmd_switch(slug):
    p = get_persona(slug)
    if not p:
        print(f"Agent inconnu : {slug}. Voir : python3 scripts/orchestrator.py list")
        sys.exit(1)
    print(f"Agent actif : {p['name']} ({p['company']})")
    print("Contexte à charger (dans cet ordre) :")
    print(f"  1. personas/{slug}/persona.json")
    print(f"  2. personas/{slug}/01_About-Me/about-me.md")
    print(f"  3. personas/{slug}/01_About-Me/my-company.md")
    print(f"  4. personas/{slug}/01_About-Me/anti-ai-voice.md")
    print(f"  5. personas/{slug}/02_Contexte/ (7 fichiers, selon la tâche)")
    print(f"  6. personas/{slug}/05_Departements/Go-to-Market/contexte.md (prospection)")
    print("Ne charger aucun autre agent. Déléguer ensuite au skill du noyau.")


def cmd_validate():
    reg = load_registry()
    errors = []
    for p in reg["personas"]:
        d = PERSONAS_DIR / p["slug"]
        for rel in [
            "persona.json",
            "01_About-Me/about-me.md",
            "01_About-Me/my-company.md",
            "01_About-Me/anti-ai-voice.md",
            "02_Contexte/Offer-Positioning.md",
            "05_Departements/Go-to-Market/contexte.md",
        ]:
            if not (d / rel).exists():
                errors.append(f"{p['slug']} : manquant {rel}")
        # cohérence : le nom doit figurer dans about-me.md
        about = d / "01_About-Me/about-me.md"
        if about.exists():
            text = about.read_text(encoding="utf-8", errors="ignore")
            first = p["name"].split()[0]
            if first not in text:
                errors.append(f"{p['slug']} : about-me.md ne mentionne pas {p['name']}")
    if errors:
        print(f"ÉCHEC ({len(errors)} problèmes) :")
        for e in errors:
            print(f"  - {e}")
        sys.exit(1)
    print(f"OK : {len(reg['personas'])} agents valides (structure + cohérence nom).")


def cmd_compare(criterion):
    reg = load_registry()
    key_map = {
        "secteur": "sector", "ville": "location", "lieu": "location",
        "audience": "audience", "offre": "offer", "socle": "socle",
        "nom": "name", "entreprise": "company",
    }
    key = key_map.get(criterion.lower())
    if not key:
        print(f"Critère inconnu : {criterion}. Choix : {', '.join(key_map)}")
        sys.exit(1)
    print(f"# Comparaison par : {criterion}\n")
    print(f"{'Agent':<22} {criterion.capitalize():<55} Socle")
    print("-" * 90)
    for p in reg["personas"]:
        print(f"{p['slug']:<22} {str(p[key])[:55]:<55} {p['socle']}")


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)
    cmd = sys.argv[1]
    arg = sys.argv[2] if len(sys.argv) > 2 else None
    if cmd == "list":
        cmd_list()
    elif cmd == "show" and arg:
        cmd_show(arg)
    elif cmd == "switch" and arg:
        cmd_switch(arg)
    elif cmd == "validate":
        cmd_validate()
    elif cmd == "compare" and arg:
        cmd_compare(arg)
    else:
        print(__doc__)
        sys.exit(1)


if __name__ == "__main__":
    main()
