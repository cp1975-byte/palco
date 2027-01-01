#!/bin/bash
# Opens the app in the iPhone and iPad simulators on a few screens and takes a picture of
# each. Run on a Mac after make-ios.sh sim:  check-screens.sh [folder]
set -e
shots=${1:-shots} app=dist/sim/Palco.app id=org.palco.app
mkdir -p "$shots"
for kind in iPhone iPad; do
    device=$(python3 packaging/apple/simulator.py $kind)
    xcrun simctl boot "$device" 2>/dev/null || true
    xcrun simctl bootstatus "$device" -b >/dev/null
    xcrun simctl uninstall "$device" $id || true
    xcrun simctl install "$device" $app
    data="$(xcrun simctl get_app_container "$device" $id data)/Library/Application Support/Palco"
    # the very first start, then a few screens in Portuguese
    for s in first welcome songs sync style editor; do
        lang=pt
        if [ $s = first ]; then lang=; fi
        SIMCTL_CHILD_PALCO_LANG=$lang SIMCTL_CHILD_PALCO_OPEN=$s xcrun simctl launch --terminate-running-process "$device" $id >/dev/null
        sleep 6
        xcrun simctl io "$device" screenshot "$shots/$kind-$s.png" 2>/dev/null
        xcrun simctl spawn "$device" launchctl list | grep -q $id || { echo "$kind: closed by itself on $s"; cat "$data/last-error.txt"; exit 1; }
    done
    xcrun simctl shutdown "$device"
done
