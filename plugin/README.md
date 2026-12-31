# accent-paintr for Accent CMS

A plugin that turns a few lines of text in an article into an illustration:

````markdown
```paintr
style: layers
title: The quiet hours before a storm
color: "#2f7f86"
```
````

The styles and their values are on the page [Styles](https://zoosky.github.io/accent-paintr/posts/styles/).

## Install

The plugin needs Accent 0.30.0-rc.9 or later. There is no release of the plugin yet, so build it with [cargo-component](https://github.com/bytecodealliance/cargo-component):

```bash
cd plugin
cargo component build --release
mkdir -p ../my-site/plugins/accent-paintr
cp target/wasm32-wasip1/release/accent_paintr_plugin.wasm ../my-site/plugins/accent-paintr/plugin.wasm
cp plugin.toml ../my-site/plugins/accent-paintr/
```

Then turn plugins on in the `config.yaml` of the site:

```yaml
plugins:
  enabled: true
  directory: "./plugins"
```

## Limits

- Photos do not work yet.
- A picture can have 2 MB, 16 million pixels, 100,000 paths and 3 seconds. A web server compresses the SVG to about a third.
- The SVG is a part of the page, so each reader loads all of it. `print` has up to 1.8 MB, and 200 kB with `preset: bold`. The preset `fine` can be too large for `strokes` and `print`.
- `weight: bold` makes the title bold. Italic letters and single bold words are not possible.
- The font is Instrument Sans, for Latin letters. It has the [SIL Open Font License](../examples/docs_text/OFL.txt).

The plugin has no access to files or the network.

## Test

`tests/run.sh` builds the plugin, and uses it in the small site `tests/site` with the real Accent. It needs `accent`, `cargo-component`, `wasm-tools` and `curl`.
