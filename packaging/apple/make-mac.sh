#!/bin/sh
# Build the Mac package: dist/Palco-<version>-mac.dmg, one app for Macs with an Apple chip
# and with an Intel processor. Run from the app folder, on a
# Mac with Xcode, Rust and cmake.
#
# PALCO_SIGN="Developer ID Application: …" signs it with a paid Apple account; without one
# it is signed "ad hoc", and macOS asks for a confirmation the first time it is opened.
set -e
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rustup target add aarch64-apple-darwin x86_64-apple-darwin
export GGML_NATIVE=OFF
MACOSX_DEPLOYMENT_TARGET=14.0 cargo build --release --bin palco --no-default-features --features metal --target aarch64-apple-darwin
MACOSX_DEPLOYMENT_TARGET=13.4 cargo build --release --bin palco --no-default-features --target x86_64-apple-darwin

app=dist/mac/Palco.app
rm -rf dist/mac
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/palco" target/aarch64-apple-darwin/release/palco target/x86_64-apple-darwin/release/palco
strip -x "$app/Contents/MacOS/palco"
# the voice separation library for the Intel half: Microsoft's own, checked
onnx=onnxruntime-osx-x86_64-1.23.2
if [ ! -f "target/$onnx/lib/libonnxruntime.dylib" ]; then
    curl -sSfL -o "target/$onnx.tgz" "https://github.com/microsoft/onnxruntime/releases/download/v1.23.2/$onnx.tgz"
    echo "d10359e16347b57d9959f7e80a225a5b4a66ed7d7e007274a15cae86836485a6  target/$onnx.tgz" | shasum -a 256 -c -
    tar -xzf "target/$onnx.tgz" -C target
fi
mkdir -p "$app/Contents/Frameworks"
cp -L "target/$onnx/lib/libonnxruntime.dylib" "$app/Contents/Frameworks/"
python3 packaging/apple/bundle.py mac "$version" "$app/Contents" "$app/Contents/Resources"

set=dist/mac/palco.iconset
mkdir -p "$set"
for n in 16 32 128 256 512; do
    "$app/Contents/MacOS/palco" --icon "$set/icon_${n}x${n}.png" $n
    "$app/Contents/MacOS/palco" --icon "$set/icon_${n}x${n}@2x.png" $((n * 2))
done
iconutil -c icns -o "$app/Contents/Resources/palco.icns" "$set"
rm -rf "$set"
cp LICENSE packaging/THIRD-PARTY.txt "$app/Contents/Resources/"

if [ -n "$PALCO_SIGN" ]; then
    codesign --force --options runtime --sign "$PALCO_SIGN" "$app/Contents/Frameworks/libonnxruntime.dylib"
    codesign --force --options runtime --entitlements packaging/apple/mac.entitlements --sign "$PALCO_SIGN" "$app"
else
    codesign --force --sign - "$app/Contents/Frameworks/libonnxruntime.dylib"
    codesign --force --sign - "$app"
fi
codesign --verify --strict "$app"

ln -s /Applications dist/mac/Applications
cp packaging/apple/first-time.txt "dist/mac/First time - Primeira vez.txt"
hdiutil create -quiet -ov -format UDZO -volname "Palco $version" -srcfolder dist/mac "dist/Palco-$version-mac.dmg"
echo "dist/Palco-$version-mac.dmg"
