#!/bin/sh
# Installs the files of a release in a new site as an author does, and a plugin from the template beside
# it. Run plugin/pack.sh first. It needs `accent` and `cargo-component`:
#
#   plugin/tests/release.sh
set -eu
cd "$(dirname "$0")/.."

fail() {
    echo "error: $1" >&2
    exit 1
}

# The template is a folder to copy, so it has its own files.
diff -r wit template/wit || fail "the template has another interface"
cmp ../examples/docs_text/InstrumentSans.ttf template/font/InstrumentSans.ttf || fail "the template has another font"

# The copy uses the core from here, and not the published one.
copy=target/template
mkdir -p "$copy"
rm -rf "$copy/src" "$copy/wit" "$copy/font"
cp -R template/. "$copy/"
cat >> "$copy/Cargo.toml" <<END

[patch."https://github.com/zoosky/accent-paintr"]
accent-paintr-core = { path = "$PWD/../accent-paintr-core" }
END
(cd "$copy" && cargo component build --release)

site=target/release-site
rm -rf "$site"
mkdir -p "$site/content" "$site/plugins/my-paintings"
cp tests/site/config.yaml "$site/"
sed -i.bak "s|\"../../../docs/themes\"|\"$PWD/../docs/themes\"|" "$site/config.yaml"
cp "$copy/plugin.toml" "$site/plugins/my-paintings/"
cp "$copy/target/wasm32-wasip1/release/my_paintings.wasm" "$site/plugins/my-paintings/plugin.wasm"
cat > "$site/content/default.md" <<END
---
title: Release
---

\`\`\`paintr
style: rings
title: Installed
\`\`\`

\`\`\`mypaint
style: sunrise
title: My own style
rays: 12
\`\`\`

\`\`\`mypaint
style: sunrise
rays: 100
\`\`\`
END
archive=$(cd target/release-files && ls "$PWD"/accent-paintr-*.tar.gz)
cd "$site"
# This archive is new, or has other bytes than the release. So Accent must not compare it with the checksum of a version
# in the hub, and the hub never has 0.0.0.
accent plugin install accent-paintr@0.0.0 --from "$archive" --allow-unverified
[ -s plugins/accent-paintr/assets/licenses.txt ] || fail "the licenses are missing"
accent build --clean > build.log 2>&1 || fail "accent build: $(cat build.log)"
page=output/index.html
[ "$(grep -o 'viewBox="0 0 1200 630"' "$page" | wc -l)" -eq 2 ] || fail "the two pictures are missing"
grep -q '<title[^>]*>“My own style”' "$page" || fail "the picture of the template is missing"
grep -q 'mypaint, line 2)<' "$page" || fail "the template does not name the line of a mistake"
echo "The release and the template work."
