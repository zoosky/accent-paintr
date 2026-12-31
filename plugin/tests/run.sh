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
# Accent gives a plugin what it imports. The standard interfaces for files are always there, but the
# plugin gets no folder.
wit=$(wasm-tools component wit target/wasm32-wasip1/release/accent_paintr_plugin.wasm)
if echo "$wit" | grep -E 'import (accent:|wasi:(sockets|http))'; then
    fail "the plugin uses services of the host or the network"
fi

plugin=tests/site/plugins/accent-paintr
mkdir -p "$plugin"
cp target/wasm32-wasip1/release/accent_paintr_plugin.wasm "$plugin/plugin.wasm"
cp plugin.toml "$plugin"
cd tests/site

build() {
    rm -rf .accent .diagram-cache
    accent build --clean --output "$1" > "$1.log" 2>&1 || fail "accent build: $(cat "$1.log")"
}
build output
build output-2
pictures=output/pictures/index.html
cmp "$pictures" output-2/pictures/index.html || fail "two builds differ"

count "$pictures" 'viewBox="0 0 1200 630"' 10
count "$pictures" 'width="600" height="315"' 1
count "$pictures" 'width="200" height="105"' 1
# Texts of the author are not markup.
count output/markup/index.html '“Signs such as &lt;b&gt; &amp; ' 1
count output/markup/index.html '<script>alert(1)' 0
twice=$(grep -oE ' id="[^"]+"' "$pictures" | sort | uniq -d)
[ -z "$twice" ] || fail "ids that are not unique: $twice"

# The warning boxes in the page. The description of the page has the text of the blocks too.
mistakes=output/mistakes/index.html
count "$mistakes" 'data-kind="warning-box"' 6
for message in \
    'paintr, line 1)<.*style cannot be &quot;ringz&quot;: it has to be one of rings, field, ' \
    'paintr, line 3)<.*colors cannot be &quot;pink&quot;: it has to be one of auto, ' \
    'photos are not possible here (line 3)' \
    'too large, try `preset: bold`: .* the limit is 2000000<' \
    'at most 10 times the shorter one' \
    'the limit is 16000000'; do
    grep -q "$message" "$mistakes" || fail "the page does not say: $message"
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
count served.html 'viewBox="0 0 1200 630"' 10
echo "The plugin works in accent build and accent serve."
