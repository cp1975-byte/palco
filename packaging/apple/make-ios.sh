#!/bin/sh
# Build the iPhone and iPad app. Run from the app folder, on a Mac with Xcode 26 and Rust.
#
#   make-ios.sh        dist/Palco-<version>-iphone-ipad.ipa, for real devices. It carries no
#                      signature: AltStore, Sideloadly or Xcode sign it with the Apple ID of
#                      whoever installs it (Apple lets no app in without one).
#   make-ios.sh sim    dist/sim/Palco.app, for the simulator
#
# Xcode 27 is not for this yet: what it builds needs "scenes", which winit 0.30 lacks.
set -e
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
export IPHONEOS_DEPLOYMENT_TARGET=15.0
if [ "$1" = sim ]; then
    kind=sim target=aarch64-apple-ios-sim platform=iphonesimulator app=dist/sim/Palco.app
else
    kind=ios target=aarch64-apple-ios platform=iphoneos app=dist/ios/Payload/Palco.app
fi
rustup target add $target
cargo build --release --bin palco --no-default-features --target $target

rm -rf "$app"
mkdir -p "$app"
cp "target/$target/release/palco" "$app/palco"
strip -x "$app/palco"
python3 packaging/apple/bundle.py $kind "$version" "$app" "$app"

# the icon
assets=target/apple-icon/Assets.xcassets
mkdir -p "$assets/AppIcon.appiconset"
cp packaging/apple/icon-1024.png "$assets/AppIcon.appiconset/"
echo '{"info":{"author":"xcode","version":1}}' > "$assets/Contents.json"
echo '{"images":[{"filename":"icon-1024.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"xcode","version":1}}' > "$assets/AppIcon.appiconset/Contents.json"
xcrun actool "$assets" --compile "$app" --platform $platform --minimum-deployment-target 15.0 --app-icon AppIcon \
    --target-device iphone --target-device ipad --output-partial-info-plist target/apple-icon/icon.plist >/dev/null
/usr/libexec/PlistBuddy -c "Merge target/apple-icon/icon.plist" "$app/Info.plist"
plutil -convert binary1 "$app/Info.plist"
cp LICENSE packaging/THIRD-PARTY.txt "$app/"

if [ $kind = sim ]; then
    codesign --force --sign - "$app"
    echo "$app"
else
    (cd dist/ios && rm -f ../Palco-"$version"-iphone-ipad.ipa && zip -qry "../Palco-$version-iphone-ipad.ipa" Payload)
    echo "dist/Palco-$version-iphone-ipad.ipa"
fi
