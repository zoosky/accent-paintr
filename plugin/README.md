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

The plugin works with Accent 0.30.0-rc.9. A photo beside an article needs a later version. There is no release of the plugin yet, so build it with [cargo-component](https://github.com/bytecodealliance/cargo-component):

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

This is the same for a translated article, for a page that is one file such as `storm.md`, and for a page that sets its own address with `url` or `permalinks`. The plugin needs no settings.

## Limits

- `rings`, `blocks` and `layers` can show a photo, see above. The other styles need its pixels, which the plugin cannot read.
- `photo` cannot name a file in a folder below the article.
- A picture can have 2 MB, 16 million pixels, 100,000 paths and 3 seconds. A web server compresses the SVG to about a third.
- The SVG is a part of the page, so each reader loads all of it. `print` has up to 1.8 MB, and 200 kB with `preset: bold`. The preset `fine` can be too large for `strokes` and `print`.
- `weight: bold` makes the title bold. Italic letters and single bold words are not possible.
- The font is Instrument Sans, for Latin letters. It has the [SIL Open Font License](../examples/docs_text/OFL.txt).

The plugin has no access to files or the network.

### Photos with Accent 0.30.0-rc.9

A later version of Accent does not have these limits:

- The plugin does not know where the files beside an article are, so write the address of the photo. It has the folders without their numbers: `/content-media/trips/glacier.jpg` for a photo in `01.trips`.
- An article with photos has to be a folder, such as `storm/default.md`. For a page like `storm.md`, `accent build` and `accent serve` use different addresses.
- Photos from phones that are stored on their side stay so, and transparent parts get black.
- After you replace a photo, run `accent build --clean`.
- Two photos beside an article need different names. `storm.jpg` and `storm.png` give the same file in `accent build`.

## Test

`tests/run.sh` builds the plugin, and uses it in the small site `tests/site` with the real Accent. It needs `accent`, `cargo-component`, `wasm-tools` and `curl`.
