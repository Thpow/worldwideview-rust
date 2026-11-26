#!/usr/bin/env python3
"""Fail when web/app.js imports a wasm export that wasm-bindgen did not emit."""
import re
import sys
from pathlib import Path

app = Path("web/app.js").read_text()
wasm = Path("web/wasm/wwv-web.js").read_text()
match = re.search(r"import\s+init\s*,\s*\{(?P<names>.*?)\}\s*from\s+[\"']/wasm/wwv-web\.js[\"']", app, re.S)
if not match:
    sys.exit("could not locate wasm import block in web/app.js")
imported = []
for raw in match.group("names").split(","):
    name = raw.strip()
    if not name:
        continue
    if " as " in name:
        name = name.split(" as ", 1)[0].strip()
    imported.append(name)
exported = set(re.findall(r"export function ([A-Za-z0-9_]+)\s*\(", wasm))
missing = [name for name in imported if name not in exported]
if missing:
    sys.exit("missing wasm exports imported by web/app.js: " + ", ".join(missing))
print(f"wasm bridge exports validated ({len(imported)} imports)")
