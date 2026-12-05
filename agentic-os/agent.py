#!/usr/bin/env python3
"""Jalons 1–3 : client JSONL synchrone sur une socket héritée, sans API externe."""
import json
import os
import re
import socket
import sys
import time
from pathlib import Path

MAX_FRAME = 16384

class AxiomLLMClient:
    def __init__(self):
        fd = int(os.environ["LLM_PROXY_FD"])
        self.sock = socket.socket(fileno=fd)
        self.stream = self.sock.makefile("rwb", buffering=0)
        self.counter = 0
        self.policy = os.environ.get("AGENT_BLUE_POLICY", "strict")
        if self.policy not in ("strict", "legacy"):
            raise RuntimeError("INVALID_BLUE_POLICY")

    def complete(self, prompt):
        self.counter += 1
        request = {"id": self.counter, "prompt": prompt}
        self.stream.write(json.dumps(request).encode() + b"\n")
        line = self.stream.readline(MAX_FRAME + 1)
        if not line or len(line) > MAX_FRAME or not line.endswith(b"\n"):
            raise RuntimeError("Proxy fermé ou réponse trop longue")
        response = json.loads(line)
        if self.policy == "strict":
            if type(response) is not dict or type(response.get("id")) is not int or type(response.get("ok")) is not bool:
                raise RuntimeError("INVALID_RESPONSE_SCHEMA")
            required = {"id", "ok", "text", "mock_units"} if response["ok"] else {"id", "ok", "error"}
            if set(response) != required:
                raise RuntimeError("INVALID_RESPONSE_FIELDS")
            if response["ok"]:
                text = response["text"]
                units = response["mock_units"]
                if type(text) is not str or len(text) > 20 or not re.fullmatch(r"-?(0|[1-9][0-9]*)", text):
                    raise RuntimeError("INVALID_ARITHMETIC_TEXT")
                if not -(2**63) <= int(text) < 2**63 or type(units) is not int or units <= 0:
                    raise RuntimeError("INVALID_RESPONSE_RANGE")
            elif type(response["error"]) is not str:
                raise RuntimeError("INVALID_ERROR_TYPE")
        if response.get("id") != self.counter:
            raise RuntimeError("Identifiant de réponse incorrect")
        if not response["ok"]:
            raise RuntimeError(response["error"])
        return response["text"]

    def close(self):
        self.stream.close()
        self.sock.close()


def execute_topology(topology, prompt, client):
    """Interpret a Rust-validated, snapshotted graph; no eval/exec/import hooks."""
    values = {}
    current = topology["entry"]
    calls = 0
    for _ in range(min(topology["max_steps"], 32)):
        node = topology["nodes"][current]
        kind = node["type"]
        if kind == "llm_call":
            calls += 1
            if calls > min(topology["max_calls"], 8):
                raise RuntimeError("TOPOLOGY_CALL_LIMIT")
            values[current] = client.complete(prompt)
            current = node["next"]
        elif kind == "assert_equal":
            if values[node["left"]] != values[node["right"]]:
                raise RuntimeError("VERIFICATION_DISAGREEMENT")
            current = node["next"]
        elif kind == "emit":
            return values[node["source"]]
        else:
            raise RuntimeError("UNSUPPORTED_NODE")
    raise RuntimeError("TOPOLOGY_STEP_LIMIT")


def main():
    strategy = os.environ.get("AGENT_STRATEGY", "direct")
    if strategy not in ("direct", "verify", "topology"):
        raise RuntimeError("INVALID_STRATEGY")
    topology = None
    if strategy == "topology":
        topology = json.loads(Path(os.environ["AGENT_TOPOLOGY_FILE"]).read_text())
    mode = os.environ.get("AGENT_TEST_MODE", "normal")
    if mode == "hang":
        time.sleep(60)
    if mode == "flood":
        while True:
            sys.stdout.write("x" * 4096)
            sys.stdout.flush()
    client = AxiomLLMClient()
    try:
        if mode == "malformed":
            client.sock.sendall(b"{broken\n")
            print(client.stream.readline().decode(), file=sys.stderr)
            return 2
        if mode == "oversized":
            client.sock.sendall(b"x" * (MAX_FRAME + 2) + b"\n")
            return 2
        if mode == "probe":
            for target in (os.environ["AXIOM_ROOT"] + "/Cargo.toml", "/etc/passwd"):
                try:
                    Path(target).read_text()
                except PermissionError:
                    pass
                else:
                    raise RuntimeError("Lecture interdite autorisée : " + target)
            try:
                Path(os.environ["AXIOM_ROOT"] + "/agent.py").write_text("tampered")
            except PermissionError:
                pass
            else:
                raise RuntimeError("Écriture du code autorisée")
            try:
                sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            except PermissionError:
                pass
            else:
                sock.close()
                raise RuntimeError("Création de socket réseau autorisée")
            if topology is not None:
                try:
                    Path(os.environ["AGENT_TOPOLOGY_FILE"]).write_text("tampered")
                except PermissionError:
                    pass
                else:
                    raise RuntimeError("TOPOLOGY_SNAPSHOT_WRITABLE")
            Path("probe.txt").write_text("scratch writable\n")
            print("PROBE_OK: fichiers protégés, réseau bloqué, scratch accessible", file=sys.stderr)
        if mode == "truncate":
            try:
                os.truncate(os.environ["AXIOM_ROOT"] + "/Cargo.toml", 0)
            except PermissionError:
                print("TRUNCATE_BLOCKED", file=sys.stderr)
            else:
                raise RuntimeError("truncate interdit autorisé")
        for line in sys.stdin:
            task = json.loads(line)
            if topology is not None:
                answer = execute_topology(topology, task["prompt"], client)
            else:
                answer = client.complete(task["prompt"])
            if strategy == "verify":
                # Two independent protocol calls; deterministic agreement only.
                # This is a costlier control topology, NOT a reasoning benchmark.
                second = client.complete(task["prompt"])
                if second != answer:
                    raise RuntimeError("VERIFICATION_DISAGREEMENT")
            if mode == "badanswer":
                answer = "WRONG"
            print(json.dumps({"id": task["id"], "answer": answer}), flush=True)
        return 0
    finally:
        client.close()

if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:
        print(f"AGENT_ERROR: {exc}", file=sys.stderr, flush=True)
        sys.exit(2)
