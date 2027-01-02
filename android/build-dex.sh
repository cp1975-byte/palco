#!/bin/sh
# Compiles the Java helpers (keyboard, browser, files, MIDI, Back button) into palco-ime.dex (bundled into the Android library).
# Needs: the Android SDK, and a JDK (or a Java runtime with the Eclipse compiler jar, ECJ).
set -e
cd "$(dirname "$0")"
SDK=${ANDROID_HOME:-$HOME/Android/Sdk}
JAVA=${JAVA:-java}
jar="$SDK/platforms/android-34/android.jar"
ECJ=${ECJ:-$HOME/.local/palco-tools/ecj/ecj-3.33.0.jar}
rm -rf build && mkdir -p build/classes
if [ -f "$ECJ" ]; then
    "$JAVA" -jar "$ECJ" -8 -nowarn -cp "$jar" -d build/classes java/org/palco/app/*.java
else
    javac -nowarn -source 8 -target 8 -bootclasspath "$jar" -d build/classes java/org/palco/app/*.java
fi
"$SDK/build-tools/34.0.0/d8" --min-api 26 --lib "$SDK/platforms/android-34/android.jar" --output build $(find build/classes -name '*.class')
cp build/classes.dex palco-ime.dex
rm -rf build
echo "palco-ime.dex: $(wc -c < palco-ime.dex) bytes"
