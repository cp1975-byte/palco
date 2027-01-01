#!/bin/bash
# A real sync between the Mac app and the iPhone app (in the simulator), both with songs of
# their own: in the end both must have all of them. Run on a Mac after make-ios.sh sim:
#   check-sync.sh <the Mac program> [folder for the pictures]
set -e
mac=$1 device=$(python3 packaging/apple/simulator.py iPhone) shots=${2:-shots}
app=dist/sim/Palco.app id=org.palco.app
pc=$(mktemp -d)
mkdir -p "$shots" "$pc/anexos"
printf '%%PDF-1.4\nsync check\n' > "$pc/anexos/folha.pdf"
printf 'not for the phone' > "$pc/anexos/ensaio.mp3"
python3 - "$pc" <<'PY'
import json, sys
d = sys.argv[1]
f = lambda n, k: {"name": n, "path": f"{d}/anexos/{n}", "kind": k}
json.dump({"next_id": 2, "last_song": 1, "songs": [
    {"id": 1, "uid": "00000000000000a1", "text": "Do computador\nBanda\nKey: G\n\nVerso:\n[G]Veio do [C]computador\n", "files": [f("folha.pdf", "Pdf"), f("ensaio.mp3", "Audio")]},
    {"id": 2, "uid": "00000000000000a2", "text": "Outra do computador\nBanda\n\n[Am]La la\n"}],
    "settings": {"sync_pin": "4321", "sync_serve": True, "language": 1, "language_chosen": True}}, open(f"{d}/library.json", "w"))
PY
PALCO_DATA=$pc "$mac" > "$shots/mac.log" 2>&1 &
macpid=$!
trap 'kill $macpid 2>/dev/null || true' EXIT
for _ in $(seq 60); do nc -z 127.0.0.1 48732 && break; sleep 1; done
nc -z 127.0.0.1 48732 || { echo "the Mac app is not answering"; cat "$shots/mac.log"; exit 1; }

xcrun simctl boot "$device" 2>/dev/null || true
xcrun simctl bootstatus "$device" -b
xcrun simctl install "$device" $app
phone="$(xcrun simctl get_app_container "$device" $id data)/Library/Application Support/Palco"
mkdir -p "$phone"
python3 - "$phone" <<'PY'
import json, sys
json.dump({"next_id": 1, "last_song": 1, "songs": [
    {"id": 1, "uid": "00000000000000b1", "text": "Do iPhone\nBanda\nKey: D\n\nVerso:\n[D]Veio do [A]telemóvel, com ção\n"}],
    "settings": {"sync_auto": True, "sync_last": "127.0.0.1:48732", "sync_last_pin": "4321", "language": 1, "language_chosen": True}},
    open(f"{sys.argv[1]}/library.json", "w"))
PY
xcrun simctl launch "$device" $id
ok=
for _ in $(seq 60); do
    sleep 1
    if python3 - "$pc" "$phone" <<'PY'
import json, os, sys
pc, phone = ([s["text"].split("\n")[0] for s in json.load(open(f"{d}/library.json"))["songs"]] for d in sys.argv[1:3])
want = ["Do computador", "Do iPhone", "Outra do computador"]
files = os.listdir(f"{sys.argv[2]}/anexos") if os.path.isdir(f"{sys.argv[2]}/anexos") else []
sys.exit(not (sorted(pc) == sorted(phone) == want and "folha.pdf" in files and "ensaio.mp3" not in files))
PY
    then ok=1; break; fi
done
sleep 3
xcrun simctl io "$device" screenshot "$shots/sync-iphone.png"
xcrun simctl terminate "$device" $id || true
cat "$phone/last-error.txt" 2>/dev/null && exit 1
[ -n "$ok" ] || { echo "NOT in step"; cat "$pc/library.json" "$phone/library.json"; ls "$phone" "$phone/anexos"; exit 1; }
echo "Mac and iPhone have the same songs; the sheet went, the recording stayed."
