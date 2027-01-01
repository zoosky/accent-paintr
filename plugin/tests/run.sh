#!/bin/sh
# Builds the plugin, and tests it with the real Accent. It needs `accent`, `cargo-component`,
# `wasm-tools` and `curl`:
#
#   plugin/tests/run.sh
set -eu
cd "$(dirname "$0")/.."

fail() {
    echo "error: $1" >&2
    exit 1
}
# Compares a number of lines that contain a text.
count() {
    found=$(grep -oF -- "$2" "$1" | wc -l)
    [ "$found" -eq "$3" ] || fail "$1 has $found times $2, but it should be $3"
}

cargo component build --release
# Accent gives a plugin what it imports. This one reads its settings. The standard interfaces for files are always there, but the
# plugin gets no folder.
wit=$(wasm-tools component wit target/wasm32-wasip1/release/accent_paintr_plugin.wasm)
if echo "$wit" | grep -E 'import (accent:|wasi:(sockets|http))' | grep -v 'accent:plugin/config@'; then
    fail "the plugin uses services of the host or the network"
fi

plugin=tests/site/plugins/accent-paintr
mkdir -p "$plugin"
cp target/wasm32-wasip1/release/accent_paintr_plugin.wasm "$plugin/plugin.wasm"
cp plugin.toml "$plugin"
photos=../examples/photos
mkdir -p tests/site/media
cp "$photos/glacier.jpg" tests/site/content/01.trips/02.glacier/
cp "$photos/glacier.jpg" "tests/site/content/01.trips/A walk & more/"
cp "$photos/glacier.jpg" tests/site/content/01.trips/
cp "$photos/glacier.jpg" tests/site/content/moved/
cp "$photos/lake.jpg" "tests/site/content/01.trips/02.glacier/Zürich & lake #1.jpg"
cp "$photos/fog.jpg" tests/site/media/shared.jpg
cd tests/site

build() {
    rm -rf .accent .diagram-cache
    accent build --clean --output "$1" > "$1.log" 2>&1 || fail "accent build: $(cat "$1.log")"
}
build output
build output-2
pictures=output/pictures/index.html
cmp "$pictures" output-2/pictures/index.html || fail "two builds differ"
cmp output/scripts/index.html output-2/scripts/index.html || fail "two builds with scripts differ"

count "$pictures" 'viewBox="0 0 1200 630"' 11
count "$pictures" 'width="600" height="315"' 1
count "$pictures" 'width="200" height="105"' 1
# Photos have the size of the picture, and Accent finds all of them.
photos=output/trips/glacier/index.html
count "$photos" '="/content-media/trips/glacier/glacier-1200w-630h-cover.jpg"' 1
count "$photos" '="/content-media/trips/glacier/glacier-600w-900h-cover.jpg"' 1
count "$photos" '="/media/shared-1200w-630h-cover.jpg"' 1
count output/de/trips/glacier/index.html '="/content-media/trips/glacier/glacier-1200w-630h-cover.jpg"' 1
[ "$(find output -name '*-1200w-630h-cover.jpg' | wc -l)" -eq 6 ] || fail "photos are missing"
# The folder of a page can have another address than the page.
count output/trips/walk/index.html '="/content-media/trips/glacier-1200w-630h-cover.jpg"' 1
count output/else/where/index.html '="/content-media/moved/glacier-1200w-630h-cover.jpg"' 1
count "output/trips/A walk & more/index.html" '="/content-media/trips/A%20walk%20%26%20more/glacier-1200w-630h-cover.jpg"' 1
# For a site in a subfolder.
accent build --clean --base-path /sub --output output-2 > output-2.log 2>&1 || fail "accent build: $(cat output-2.log)"
count output-2/trips/glacier/index.html '="/sub/content-media/trips/glacier/glacier-1200w-630h-cover.jpg"' 1
# Texts of the author are not markup.
count output/markup/index.html '“Signs such as &lt;b&gt; &amp; ' 1
count output/markup/index.html '<script>alert(1)' 0
twice=$(grep -oE ' id="[^"]+"' "$pictures" | sort | uniq -d)
[ -z "$twice" ] || fail "ids that are not unique: $twice"

# The warning boxes in the page. The description of the page has the text of the blocks too.
mistakes=output/mistakes/index.html
count "$mistakes" 'data-kind="warning-box"' 8
for message in \
    'paintr, line 1)<.*style cannot be &quot;ringz&quot;: it has to be one of rings, field, ' \
    'paintr, line 3)<.*colors cannot be &quot;pink&quot;: it has to be one of auto, ' \
    'https://example.com/storm.jpg&quot;: it has to be a file beside the page' \
    'trips/storm.jpg&quot;: it has to be a file beside the page' \
    'this style cannot show a photo in Accent, but rings, blocks and layers can' \
    'too large, try `preset: bold`: .* the limit is 2000000<' \
    'at most 10 times the shorter one' \
    'the limit is 16000000'; do
    grep -q "$message" "$mistakes" || fail "the page does not say: $message"
done

# Scripts. A mistake in one does not change the next picture.
scripts=output/scripts/index.html
count "$scripts" 'viewBox="0 0 1200 630"' 2
count "$scripts" 'data-kind="warning-box"' 5
for message in \
    'paintr, line [0-9]*[,)].*the script needs too much memory' \
    'paintr, line 4[,)].*the script has more than 30 million steps' \
    'paintr, line 5[,)].*the script took too long' \
    'paintr, line 4[,)].*needs a color, such as .*&lt;b&gt;red' \
    'paintr, line 4[,)].*write `if a { b } else { c }`'; do
    grep -q "$message" "$scripts" || fail "the page does not say: $message"
done
# Without the pictures of the last build, or else the plugin has nothing to paint.
rm -rf .accent .diagram-cache served.html
# Another server at this address would answer in place of the one with this plugin.
port=4498
if curl -sk "https://127.0.0.1:$port/" > /dev/null; then
    fail "something else uses port $port, stop it first"
fi
accent serve --port "$port" > serve.log 2>&1 &
server=$!
trap 'kill $server 2> /dev/null && wait $server || true' EXIT
for _ in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
    curl -fsSk "https://127.0.0.1:$port/pictures/" -o served.html 2> /dev/null && break
    kill -0 $server 2> /dev/null || fail "accent serve: $(cat serve.log)"
    sleep 0.5
done
[ -f served.html ] || fail "accent serve does not answer: $(cat serve.log)"
count served.html 'viewBox="0 0 1200 630"' 11
curl -fsSk "https://127.0.0.1:$port/scripts/" -o served.html
count served.html 'viewBox="0 0 1200 630"' 2
for page in trips/glacier de/trips/glacier trips/A%20walk%20%26%20more trips/walk else/where; do
    curl -fsSk "https://127.0.0.1:$port/$page/" -o served.html
    addresses=$(grep -oE '<image [^>]*href="[^"]*' served.html | sed 's/.*href="//; s/&amp;/\&/g')
    [ -n "$addresses" ] || fail "no photos in $page"
    for address in $addresses; do
        curl -fsSk "https://127.0.0.1:$port$address" -o served.jpg || fail "$page: no photo $address"
    done
done
echo "The plugin works in accent build and accent serve."
