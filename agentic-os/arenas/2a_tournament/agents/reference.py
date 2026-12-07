#!/usr/bin/env python3
"""Candidat local de démonstration : une requête JSON, une réponse JSON."""
import json
import sys

def run(task):
    if task["op"] == "upper":
        return task["text"].upper()
    if task["op"] == "sum":
        return sum(task["numbers"])
    if task["op"] == "sort":
        return sorted(task["numbers"])
    raise ValueError("opération inconnue")

if __name__ == "__main__":
    print(json.dumps({"output": run(json.load(sys.stdin))}, ensure_ascii=False))
