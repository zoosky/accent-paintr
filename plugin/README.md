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

## Photos

```yaml
style: rings
title: What the glacier tells us
photo: glacier.jpg
place: top-right
```

`photo` is a file beside the article, or an address on the site that starts with `/media/` or `/content-media/`. The picture only has a link to it, so the article stays small. Accent makes the photo as large as the picture.

The plugin cannot see the photo. So `place` sets where the title is, such as `top-left`, `center` or `bottom-right`, and a shade behind it makes it readable on each photo.

If your site has more than one language, list the others. Then translated pages find the photos beside them:

```yaml
plugins:
  config:
    accent-paintr:
      languages: ["de", "fr"]
```

## Limits

- `rings`, `blocks` and `layers` can show a photo, see above. The other styles need its pixels, which the plugin cannot read.
- An article with photos has to be a folder, such as `storm/default.md`. For a page like `storm.md`, Accent 0.30.0-rc.9 uses different addresses in `accent build` and `accent serve`.
- If a page has its own address, from `url` or from a pattern in `permalinks`, write the whole address of the photo. It has the folder of the page without numbers, such as `/content-media/trips/glacier/glacier.jpg`.
- Accent 0.30.0-rc.9 makes the smaller photos. It does not turn photos from phones that are stored on their side, and transparent parts get black. After you replace a photo, run `accent build --clean`.
- Two photos beside an article need different names. `storm.jpg` and `storm.png` give the same file in `accent build`.
- A picture can have 2 MB, 16 million pixels, 100,000 paths and 3 seconds. A web server compresses the SVG to about a third.
- The SVG is a part of the page, so each reader loads all of it. `print` has up to 1.8 MB, and 200 kB with `preset: bold`. The preset `fine` can be too large for `strokes` and `print`.
- `weight: bold` makes the title bold. Italic letters and single bold words are not possible.
- The font is Instrument Sans, for Latin letters. It has the [SIL Open Font License](../examples/docs_text/OFL.txt).

The plugin has no access to files or the network.

## Test

`tests/run.sh` builds the plugin, and uses it in the small site `tests/site` with the real Accent. It needs `accent`, `cargo-component`, `wasm-tools` and `curl`.
