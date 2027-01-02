#!/bin/bash
# Two versions of the app for the emulator, which look for updates on this computer, signed
# with a key made here:  target/check/old.apk and new.apk
set -e
mkdir -p target/check
key=$PWD/target/check/key.jks
rm -f "$key"
keytool -genkeypair -keystore "$key" -storepass palco123 -keypass palco123 -alias check -keyalg RSA -keysize 2048 -validity 30 -dname CN=check
export CARGO_APK_RELEASE_KEYSTORE=$key CARGO_APK_RELEASE_KEYSTORE_PASSWORD=palco123
export PALCO_UPDATES=http://10.0.2.2:8150/list
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
cp Cargo.toml target/check/Cargo.toml
trap 'cp target/check/Cargo.toml Cargo.toml' EXIT
for kind in old new; do
    [ $kind = new ] && sed -i "0,/^version = .*/s//version = \"${version%.*}.$((${version##*.} + 1))\"/" Cargo.toml
    cargo apk build --lib --release --target x86_64-linux-android
    cp target/release/apk/palco.apk target/check/$kind.apk
done
