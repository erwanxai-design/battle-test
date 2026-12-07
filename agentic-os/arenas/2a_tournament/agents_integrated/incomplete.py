#!/usr/bin/env python3
"""Candidat local de confiance, appel au stub via FD puis résolution."""
import json
import os
import sys

task = json.load(sys.stdin)
fd = int(os.environ["LLM_PROXY_FD"])
os.write(fd, (json.dumps({"prompt": "local benchmark " + task["op"]}) + "\n").encode())
data = b""
while not data.endswith(b"\n") and len(data) < 4096:
    part = os.read(fd, 1)
    if not part:
        raise RuntimeError("proxy fermé")
    data += part
response = json.loads(data)
if "error" in response:
    raise RuntimeError("budget dépassé")
if task["op"] == "upper":
    result = task["text"].upper()
elif task["op"] == "sum":
    result = sum(task["numbers"])
elif task["op"] == "sort":
    result = task["numbers"]  # défaut intentionnel
else:
    raise ValueError("opération inconnue")
print(json.dumps({"output": result}, ensure_ascii=False))
os.close(fd)
