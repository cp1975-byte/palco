#!/bin/bash
# In a running emulator: the old version is installed, told of the new one, and asked to
# install it; the songs must still be there.  check-update.sh [folder for pictures]
set -e
shots=${1:-shots} id=org.palco.app lib=/data/data/org.palco.app/files/library.json
mkdir -p "$shots" target/check/www
shot() { adb exec-out screencap -p > "$shots/$1.png"; }
version() { adb shell dumpsys package $id | sed -n 's/.*versionName=//p' | head -1; }
start() { adb shell am start -n $id/android.app.NativeActivity >/dev/null; }
cp target/check/new.apk target/check/www/new.apk
python3 - <<'PY'
import hashlib, json, os
f = "target/check/www/new.apk"
json.dump([{"tag_name": "v%s" % os.popen("grep -m1 ^version Cargo.toml | cut -d'\"' -f2").read().strip().rsplit(".", 1)[0] + ".99", "draft": False, "prerelease": False, "assets": [
    {"name": "palco.apk", "state": "uploaded", "size": os.path.getsize(f), "digest": "sha256:" + hashlib.sha256(open(f, "rb").read()).hexdigest(), "browser_download_url": "http://10.0.2.2:8150/new.apk"}]}], open("target/check/www/list", "w"))
PY
python3 -m http.server 8150 -d target/check/www > target/check/server.log 2>&1 &
trap 'kill %1' EXIT
# (the emulator goes away for a moment when it changes to root)
adb root; sleep 5
for _ in $(seq 60); do [ "$(adb shell 'id -u; getprop sys.boot_completed' 2>/dev/null | tr -d '\r\n ')" = 01 ] && break; sleep 2; done
sleep 10
# one pixel for each point, so that the places to tap are known
adb shell wm size 402x780; adb shell wm density 160
adb install target/check/old.apk
start
for _ in $(seq 30); do sleep 4; adb shell test -s $lib && break; done
sleep 5; shot first
adb shell am force-stop $id
adb shell ls -la /data/data/$id/files
adb pull $lib target/check/library.json
python3 - <<'PY'
import json
p = "target/check/library.json"; d = json.load(open(p))
d["settings"].update(language=1, language_chosen=True, ask_manual=False, update_last=0)
d["songs"][0]["text"] = "Ficou aqui\nBanda\n\n[C]La\n"
json.dump(d, open(p, "w"))
PY
adb push target/check/library.json /data/local/tmp/library.json
adb shell "cat /data/local/tmp/library.json > $lib"
adb shell appops set $id REQUEST_INSTALL_PACKAGES allow
before=$(version)
start; sleep 30; shot notice
adb shell input tap 85 70; sleep 25; shot ready
adb shell input tap 60 87; sleep 15; shot question
adb logcat -d -s Palco | tail -20; cat target/check/server.log
# the system's own question
adb shell uiautomator dump /sdcard/ui.xml >/dev/null; adb pull /sdcard/ui.xml target/check/ui.xml >/dev/null
at=$(python3 - <<'PY'
import re
s = open("target/check/ui.xml").read()
m = re.search(r'text="(?:Update|Install)"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', s, re.I)
print((int(m[1]) + int(m[3])) // 2, (int(m[2]) + int(m[4])) // 2) if m else print("")
PY
)
test -n "$at" || { echo "the system did not ask"; cat target/check/ui.xml; exit 1; }
adb shell input tap $at; sleep 20; shot after
echo "$before -> $(version)"
test "$before" != "$(version)"
adb shell grep -c "Ficou" $lib
start; sleep 12; shot updated
adb shell pidof $id
