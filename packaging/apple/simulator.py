#!/usr/bin/env python3
"""The code of a simulator of the newest system installed:  simulator.py iPhone|iPad"""
import json
import re
import subprocess
import sys

found = []
for system, devices in json.loads(subprocess.check_output(["xcrun", "simctl", "list", "devices", "available", "-j"]))["devices"].items():
    m = re.search(r"iOS-(\d+)-(\d+)", system)
    if m:
        found += [((int(m[1]), int(m[2])), d["name"], d["udid"]) for d in devices if d["name"].startswith(sys.argv[1])]
newest = [f for f in found if f[0] == max(f[0] for f in found)]
usual = [f for f in newest if re.fullmatch(r"iPhone \d+|iPad Pro 11-inch.*", f[1])] or newest
print(f"{usual[0][1]}, iOS {usual[0][0]}", file=sys.stderr)
print(usual[0][2])
