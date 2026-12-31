#!/bin/sh
# Builds the plugin, and packs it for a release into `plugin/target/release-files`:
#
#   plugin/pack.sh
#
# These are the archive, its checksum, and the entry for the hub of Accent. It publishes nothing. The
# files of a release have to come from GitHub (release.yml), because another computer builds other bytes.
# It needs `accent`, `cargo-component`, `python3` and `tar`.
set -eu
cd "$(dirname "$0")"

fail() {
    echo "error: $1" >&2
    exit 1
}

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' plugin.toml | head -n 1)
crate=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] && [ "$version" = "$crate" ] ||
    fail "plugin.toml has the version '$version', and Cargo.toml has '$crate'"
tag="plugin-v$version"
# Only release.yml sets this. Other tags belong to other parts of the project.
if [ -n "${RELEASE_TAG:-}" ] && [ "$RELEASE_TAG" != "$tag" ]; then
    fail "the tag is $RELEASE_TAG, but it should be $tag"
fi

cargo component build --release
stage=target/stage/accent-paintr
files=target/release-files
rm -rf target/stage "$files"
mkdir -p "$stage/assets" "$files"
cp plugin.toml "$stage"
cp target/wasm32-wasip1/release/accent_paintr_plugin.wasm "$stage/plugin.wasm"
python3 licenses.py > "$stage/assets/licenses.txt"

# The time of the commit, so that the same commit gives the same files.
time=$(TZ=UTC git log -1 --date=format-local:%Y-%m-%dT%H:%M:%SZ --format=%cd)
pack() {
    accent package "$stage" --author zoosky --accent-version '>=0.30.0-rc.9' --published-at "$time" \
        --artifact-url "https://github.com/zoosky/accent-paintr/releases/download/$tag/accent-paintr-$version.tar.gz" \
        --out "$1"
}
pack "$files"
pack target/stage/again > /dev/null
archive="accent-paintr-$version.tar.gz"
cmp "$files/$archive" "target/stage/again/$archive" || fail "two archives differ"
mv "$files/plugins/accent-paintr/$version.json" "$files/hub-entry-$version.json"
rm -r "$files/plugins"
cd "$files"
if command -v sha256sum > /dev/null; then
    sha256sum "$archive" > "$archive.sha256"
else
    shasum -a 256 "$archive" > "$archive.sha256"
fi
grep -q "$(cut -d ' ' -f 1 "$archive.sha256")" "hub-entry-$version.json" || fail "the entry has another checksum"
ls -l
