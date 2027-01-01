#!/bin/bash
# Touches and types in the iPhone simulator like a person: a page turned with a key (what a
# pedal sends), a search typed and a text pasted. Run on a Mac with cliclick, after
# make-ios.sh sim:  check-typing.sh [folder for the pictures]
set -e
shots=${1:-shots} app=dist/sim/Palco.app id=org.palco.app
mkdir -p "$shots"
device=$(python3 packaging/apple/simulator.py iPhone)
xcrun simctl boot "$device" 2>/dev/null || true
xcrun simctl bootstatus "$device" -b >/dev/null
xcrun simctl install "$device" $app
open -a Simulator --args -CurrentDeviceUDID "$device"
sleep 15
start() {
    SIMCTL_CHILD_PALCO_LANG=pt SIMCTL_CHILD_PALCO_OPEN=$1 xcrun simctl launch --terminate-running-process "$device" $id >/dev/null
    sleep 6
    osascript -e 'tell application "Simulator" to activate'
    sleep 1
}
picture() { xcrun simctl io "$device" screenshot "$shots/typing-$1.png" 2>/dev/null; }
# a touch at a part (0 to 1) of the phone's screen
touch_at() {
    local w
    w=$(osascript -e 'tell application "System Events" to tell process "Simulator" to get {position, size} of window 1')
    cliclick "c:$(python3 -c "
x, y, w, h = [int(v) for v in '$w'.split(',')]
bar = 28
print(f'{int(x + w * $1)},{int(y + bar + (h - bar) * $2)}')")"
    sleep 2
}
start welcome
picture page1
cliclick kp:arrow-right
sleep 2
picture page2
start songs
touch_at 0.5 0.24
picture keyboard
cliclick "t:nascer"
sleep 2
picture typed
start songs
printf 'grace' | xcrun simctl pbcopy "$device"
touch_at 0.5 0.24
picture paste
screencapture -x "$shots/typing-desktop.png"
