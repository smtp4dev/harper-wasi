#!/usr/bin/env bash
set -euo pipefail

wasm="${1:?usage: smoke-test.sh path/to/harper-wasi-scan.wasm}"
out="$(mktemp)"

printf 'This are a test message. Their going to the store. I could of finished it.\n' \
  | wasmtime run "$wasm" --dialect american > "$out"

python3 - "$out" <<'PY'
import json
import sys

with open(sys.argv[1], encoding="utf-8") as handle:
    data = json.load(handle)

assert data["count"] >= 1, data
messages = [lint["message"] for lint in data["lints"]]
assert any("have" in message for message in messages), messages
print("Harper WASI smoke test passed:", data["count"], "lints")
PY

rm -f "$out"
