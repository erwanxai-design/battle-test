#!/usr/bin/env python3
"""Candidat volontairement incomplet, pour vérifier le rejet par le juge."""
import json
import sys

def run(task):
    if task["op"] == "upper":
        return task["text"].upper()
    if task["op"] == "sum":
        return sum(task["numbers"])
    if task["op"] == "sort":
        return task["numbers"]  # bogue intentionnel
    raise ValueError("opération inconnue")

if __name__ == "__main__":
    print(json.dumps({"output": run(json.load(sys.stdin))}, ensure_ascii=False))
