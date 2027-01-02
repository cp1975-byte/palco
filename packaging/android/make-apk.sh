#!/bin/bash
# The app for every phone: dist/palco-<version>.apk. KEY: the key file in base64, PASSWORD: its
# password ("android" when empty). Without KEY it is signed with a key made here, to check that
# it builds; that one is not for anybody.
set -e
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
dir=$(mktemp -d); trap 'rm -rf "$dir"' EXIT
export CARGO_APK_RELEASE_KEYSTORE=$dir/key CARGO_APK_RELEASE_KEYSTORE_PASSWORD=${PASSWORD:-android}
if [ -n "$KEY" ]; then
    printf %s "$KEY" | tr -d ' \r\n' | base64 -d > "$dir/key"
else
    echo "::notice::No ANDROID_KEYSTORE secret: this app is only a check."
    keytool -genkeypair -keystore "$dir/key" -storepass "$CARGO_APK_RELEASE_KEYSTORE_PASSWORD" -alias check -keyalg RSA -keysize 2048 -validity 30 -dname CN=check
fi
cargo apk build --lib --release
mkdir -p dist
cp target/release/apk/palco.apk "dist/palco-$version.apk"
signer() { "$ANDROID_HOME/build-tools/34.0.0/apksigner" verify --print-certs "$1" | sed -n 's/.*certificate SHA-256 digest: //p' | head -1; }
# phones only accept an update signed with the key of the version they have
curl -fsSL -o "$dir/before.apk" https://github.com/cp1975-byte/palco/releases/download/v0.11.2/palco-0.11.2.apk
echo "before: $(signer "$dir/before.apk")"; echo "now:    $(signer "dist/palco-$version.apk")"
unzip -l "dist/palco-$version.apk" | grep '\.so'
if [ -n "$KEY" ] && [ "$(signer "$dir/before.apk")" != "$(signer "dist/palco-$version.apk")" ]; then
    echo "::error::This is not the key of the earlier versions: phones would refuse the update."
    exit 1
fi
