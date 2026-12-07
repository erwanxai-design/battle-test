#!/usr/bin/env python3
"""agent.py — Premier agent test (Bloc 3 / Bloc 4) de l'Agentic OS.

Il est *enfermé* par l'Axiome : aucun accès réseau, aucune clé API en mémoire.
Son seul lien avec le monde extérieur (le LLM) est un socket Unix dont le
numéro de descripteur de fichier (FD) lui est transmis via la variable
d'environnement `LLM_PROXY_FD`. L'Axiome, de l'autre côté du socket, compte
les tokens et coupe le cordon dès le budget épuisé.

Le protocole est une simple ligne JSON par requête/réponse :
  agent  -> {"prompt": "..."}
  axiome -> {"content": "...", "tokens": N}
"""

import json
import os
import socket
import sys


class AxiomLLMClient:
    """Client LLM branché directement sur le FD hérité (cordon ombilical)."""

    def __init__(self) -> None:
        fd = int(os.environ["LLM_PROXY_FD"])
        # On transforme le numéro de FD hérité en objet socket Python standard.
        self.sock = socket.socket(fileno=fd)
        self.file = self.sock.makefile("rw", buffering=1, encoding="utf-8")

    def complete(self, prompt: str) -> dict:
        self.file.write(json.dumps({"prompt": prompt}) + "\n")
        self.file.flush()
        line = self.file.readline()
        if not line:
            raise RuntimeError(
                "Connexion coupée par l'Axiome (budget épuisé ou kill)."
            )
        return json.loads(line)


def _standalone_stub(prompt: str) -> dict:
    """Fallback pour exécuter l'agent hors de la cage (dev local sans Axiome)."""
    print(f"[agent:stub] (pas de proxy FD) prompt={prompt!r}", file=sys.stderr)
    return {"content": "stub", "tokens": len(prompt.split())}


def main() -> None:
    # Lecture de la tâche injectée par l'Axiome sur stdin.
    task_line = ""
    try:
        task_line = sys.stdin.readline().strip()
    except Exception:
        pass

    try:
        config = json.loads(task_line) if task_line else {}
    except Exception:
        config = {}

    iterations = int(config.get("iterations", 3))
    agent_label = config.get("agent", "python-bloc3")

    # Connexion au proxy FD (ou fallback dev).
    if "LLM_PROXY_FD" in os.environ:
        client = AxiomLLMClient()
        complete = client.complete
    else:
        print(
            "[agent] AVERTISSEMENT: LLM_PROXY_FD absent -> mode stub (hors cage).",
            file=sys.stderr,
        )
        complete = _standalone_stub

    total_tokens = 0
    for i in range(iterations):
        resp = complete(f"Benchmark step {i + 1}: run self-diagnostics task.")
        total_tokens += int(resp.get("tokens", 0))
        print(
            f"[agent] step {i + 1} -> tokens={resp.get('tokens')}",
            file=sys.stderr,
        )

    # Résultat compact (sans espace après les deux-points) pour que l'Axiome
    # puisse le détecter via output.contains("\"status\":\"OK\"").
    result = {
        "status": "OK",
        "agent": agent_label,
        "iterations": iterations,
        "total_tokens": total_tokens,
    }
    sys.stdout.write(json.dumps(result, separators=(",", ":")))
    sys.stdout.write("\n")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
