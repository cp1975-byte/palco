#!/bin/bash
# Opens the app in the iPhone and iPad simulators on a few screens and takes a picture of
# each. Run on a Mac after make-ios.sh sim:  check-screens.sh [folder]
set -e
shots=${1:-shots} app=dist/sim/Palco.app id=org.palco.app
mkdir -p "$shots"
names=$(xcrun simctl list devices available | sed -n 's/^ *\(iP[^(]*[^( ]\) (.*/\1/p')
for device in "$(echo "$names" | grep '^iPhone' | head -1)" "$(xcrun simctl list devices available | sed -n 's/^ *\(iPad.*\) ([0-9A-F-]\{36\}).*/\1/p' | head -1)"; do
    kind=$(echo "$device" | cut -d' ' -f1)
    xcrun simctl boot "$device" 2>/dev/null || true
    xcrun simctl bootstatus "$device" -b >/dev/null
    xcrun simctl uninstall "$device" $id || true
    xcrun simctl install "$device" $app
    data="$(xcrun simctl get_app_container "$device" $id data)/Library/Application Support/Palco"
    for s in language welcome songs sync style editor; do
        SIMCTL_CHILD_PALCO_LANG=$([ $s = language ] || echo pt) SIMCTL_CHILD_PALCO_OPEN=$s xcrun simctl launch --terminate-running-process "$device" $id >/dev/null
        sleep 6
        xcrun simctl io "$device" screenshot "$shots/$kind-$s.png" 2>/dev/null
        xcrun simctl spawn "$device" launchctl list | grep -q $id || { echo "$device: closed by itself on $s"; cat "$data/last-error.txt"; exit 1; }
    done
    xcrun simctl shutdown "$device"
done
