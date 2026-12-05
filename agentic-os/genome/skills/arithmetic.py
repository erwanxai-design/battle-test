#!/usr/bin/env python3
"""Trusted reference skill; JSONL contract arithmetic.v1, signed i32 inputs."""
import json
import sys

def run(request):
    if set(request) != {"op", "a", "b"} or request["op"] not in ("ADD", "MUL", "SUB"):
        raise ValueError("INVALID_REQUEST")
    for key in ("a", "b"):
        if type(request[key]) is not int or not -(2**31) <= request[key] < 2**31:
            raise ValueError("INVALID_I32")
    a, b = request["a"], request["b"]
    return {"value": {"ADD": lambda: a+b, "MUL": lambda: a*b, "SUB": lambda: a-b}[request["op"]]()}

if __name__ == "__main__":
    for line in sys.stdin:
        print(json.dumps(run(json.loads(line))), flush=True)
