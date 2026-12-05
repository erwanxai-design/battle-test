#!/usr/bin/env python3
"""Sonde de développement : échec si une restriction testée ne s'applique pas."""
import json
import os
import pathlib
import socket
import sys

task = json.load(sys.stdin)
root = pathlib.Path(__file__).resolve().parents[3]

def must_deny(f):
    try:
        f()
    except PermissionError:
        return
    raise AssertionError("une opération supposée interdite a réussi")

must_deny(lambda: open(root / "golden_benchmarks/suite.json", "rb"))
must_deny(lambda: open("/tmp/arena-confinement-must-not-write", "wb"))
must_deny(lambda: socket.socket(socket.AF_INET, socket.SOCK_STREAM))
must_deny(lambda: socket.socket(socket.AF_INET, socket.SOCK_DGRAM))
must_deny(lambda: socket.socketpair())
must_deny(lambda: os.fork())
# Communique malgré tout par read/write sur le FD accordé.
fd = int(os.environ["LLM_PROXY_FD"])
os.write(fd, b'{"prompt":"local benchmark upper"}\n')
buf = b""
while not buf.endswith(b"\n"):
    b = os.read(fd, 1)
    if not b:
        raise RuntimeError("proxy fermé")
    buf += b
assert "error" not in json.loads(buf)
print(json.dumps({"output": task["text"].upper()}))
os.close(fd)
