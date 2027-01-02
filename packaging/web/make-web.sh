#!/bin/sh
# Build the web version into dist/web: a folder to put on any https site. Run from the app
# folder. Needs Rust with the wasm32-unknown-unknown target, clang (for SQLite), python3
# with Pillow, and wasm-bindgen-cli of the version in Cargo.lock; wasm-opt is used when it is there.
#
# Try it: python3 -m http.server -d dist/web 8000, then http://localhost:8000
set -e
want=$(sed -n '/^name = "wasm-bindgen"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)
case "$(wasm-bindgen --version)" in
    *" $want"*) ;;
    *) echo "needs: cargo install wasm-bindgen-cli --version $want --locked"; exit 1 ;;
esac
out=dist/web
export CC_wasm32_unknown_unknown="${CC_wasm32_unknown_unknown:-clang}"
${CARGO:-cargo} build --release --lib --target wasm32-unknown-unknown
rm -rf $out
mkdir -p $out
wasm-bindgen --target web --no-typescript --out-name palco --out-dir $out/pkg "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/palco.wasm"
if command -v wasm-opt >/dev/null; then
    # only what iOS 16 already knows
    wasm-opt -O2 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue $out/pkg/palco_bg.wasm -o $out/pkg/palco_bg.wasm
fi
cp web/index.html web/palco.js web/manifest.webmanifest web/sw.js $out/
cp LICENSE packaging/THIRD-PARTY.txt packaging/social/preview.png $out/
python3 - $out <<'PY'
import sys
from PIL import Image
icon = Image.open("packaging/apple/icon-1024.png")
for n in (180, 192, 512):
    icon.resize((n, n), Image.LANCZOS).save(f"{sys.argv[1]}/icon-{n}.png", optimize=True)
PY
version=$(cat $out/index.html $out/palco.js $out/pkg/* | sha256sum | cut -c1-16)
sed -i.bak "s/@VERSION@/palco-$version/" $out/sw.js
rm $out/sw.js.bak
ls -la $out $out/pkg
