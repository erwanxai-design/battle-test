#!/usr/bin/env python3
"""
Skill Bloc 4 — text_normalizer (prototype Python).

Ce worker écoute sur un socket Unix et reçoit des requêtes ligne-à-ligne.
Il normalise un texte : trim, minuscules, suppression des espaces multiples.

C'est l'état INITIAL (prototype exploratoire) : lent mais flexible.
Après cristallisation, le Kernel le remplacera par une fonction Rust native
bit-à-bit identique mais ~1000x plus rapide.
"""

import json
import socket
import sys


def normalize(text: str) -> str:
    """Normalise un texte : trim + minuscules + espaces uniques."""
    # split() sans argument découpe sur n'importe quelle suite d'espaces
    # et supprime les espaces de début/fin. join() reconstruit proprement.
    return " ".join(text.strip().lower().split())


def handle_request(line: str) -> str:
    """Traite une requête JSON et retourne une réponse JSON."""
    try:
        req = json.loads(line)
        text = req.get("text", "")
        result = normalize(text)
        return json.dumps({"success": True, "result": result})
    except Exception as e:
        return json.dumps({"success": False, "error": str(e)})


def main():
    socket_path = sys.argv[1] if len(sys.argv) > 1 else "/tmp/text_normalizer.sock"

    # Création du socket Unix d'écoute
    server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    try:
        import os
        if os.path.exists(socket_path):
            os.unlink(socket_path)
    except Exception:
        pass
    server.bind(socket_path)
    server.listen(5)
    print(f"[text_normalizer] Écoute sur {socket_path}", flush=True)

    while True:
        conn, _ = server.accept()
        with conn:
            f = conn.makefile("rw", buffering=1, encoding="utf-8")
            for line in f:
                line = line.strip()
                if not line:
                    continue
                response = handle_request(line)
                f.write(response + "\n")
                f.flush()


if __name__ == "__main__":
    main()
