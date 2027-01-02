#!/bin/bash
# Tells an AppImage of a newer version and checks that it takes its place and opens again:
#   check-update.sh Palco.AppImage
set -e
dir=$(mktemp -d)
mkdir "$dir/www" "$dir/home"
cp "$1" "$dir/Palco.AppImage"
chmod +x "$dir/Palco.AppImage"
# the "newer" one: the same and one byte more
cp "$1" "$dir/www/new"; printf x >> "$dir/www/new"
list() {
    printf '[{"tag_name":"v99.0.0","draft":false,"prerelease":false,"assets":[{"name":"Palco-99.0.0-x86_64.AppImage","state":"uploaded","size":%s,"digest":"sha256:%s","browser_download_url":"http://127.0.0.1:8150/new"}]}]' "$(stat -c %s "$dir/www/new")" "$1" > "$dir/www/list"
}
python3 -m http.server 8150 --bind 127.0.0.1 -d "$dir/www" >/dev/null 2>&1 &
server=$!
trap 'kill $server; pkill -f "$dir" || true; sleep 1; rm -rf "$dir" || true' EXIT
sleep 1
export PALCO_UPDATES=http://127.0.0.1:8150/list HOME=$dir/home XDG_DATA_HOME=$dir/home/data XDG_CACHE_HOME=$dir/home/cache

list "$(printf 0%.0s $(seq 64))"
if "$dir/Palco.AppImage" --update; then echo "a wrong file was accepted"; exit 1; fi
cmp "$1" "$dir/Palco.AppImage"

list "$(sha256sum "$dir/www/new" | cut -d' ' -f1)"
xvfb-run -a bash -c "'$dir/Palco.AppImage' --update; sleep 12; pgrep -af '^$dir/Palco.AppImage|usr/lib/palco/palco' | tee '$dir/open'" || true
cmp "$dir/www/new" "$dir/Palco.AppImage"
test -s "$dir/open"
ls -A "$dir" | grep -q novo && { echo "left behind"; exit 1; }
echo "updated and open again"
