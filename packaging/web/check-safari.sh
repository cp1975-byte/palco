#!/bin/bash
# Opens the web version in Safari on a simulated iPhone and takes pictures. Run on a Mac
# after make-web.sh:  check-safari.sh [folder]
set -e
shots=${1:-shots}
mkdir -p "$shots"
python3 -m http.server -d dist/web 8124 >/dev/null 2>&1 &
server=$!
trap 'kill $server' EXIT
device=$(python3 packaging/apple/simulator.py iPhone)
xcrun simctl boot "$device" 2>/dev/null || true
xcrun simctl bootstatus "$device" -b >/dev/null
sleep 20
xcrun simctl openurl "$device" "http://localhost:8124/"
sleep 45
xcrun simctl io "$device" screenshot "$shots/safari-install.png"
for s in first editor; do
    xcrun simctl openurl "$device" "http://localhost:8124/?try&open=$s"
    sleep 25
    xcrun simctl io "$device" screenshot "$shots/safari-$s.png"
done
xcrun simctl shutdown "$device"
