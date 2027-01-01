# accent-paintr for Accent CMS

A plugin that turns a few lines of text in an article into an illustration:

````markdown
```paintr
style: layers
title: The quiet hours before a storm
color: "#2f7f86"
```
````

The guide shows [each style with its recipe](https://zoosky.github.io/accent-paintr/posts/accent-cms/), painted by the plugin. The page [Styles](https://zoosky.github.io/accent-paintr/posts/styles/) has all values.

## Install

The plugin needs Accent 0.30.0-rc.9 or later. Download the plugin from its [release](https://github.com/zoosky/accent-paintr/releases/tag/plugin-v0.1.0), and install it in the folder of the site:

```bash
cd my-site
curl -LO https://github.com/zoosky/accent-paintr/releases/download/plugin-v0.1.0/accent-paintr-0.1.0.tar.gz
accent plugin install accent-paintr --allow-unverified --from accent-paintr-0.1.0.tar.gz
```

To build it yourself, run `plugin/pack.sh`. It needs [cargo-component](https://github.com/bytecodealliance/cargo-component), and writes the same kind of file to `plugin/target/release-files/`.

Then turn plugins on in the `config.yaml` of the site:

```yaml
plugins:
  enabled: true
  directory: "./plugins"
```

## Scripts

Below a line `---`, a recipe can have a script in place of a style:

````markdown
```paintr
title: The quiet hours before a storm
---
background("#0b1020");
for i in 0..40 {
    circle(random(0, W), random(0, H), random(1, 30), "#4e8098", 0.5);
}
```
````

The guide has [all calls](https://zoosky.github.io/accent-paintr/posts/scripts/). Version 0.1.0 does not have them yet.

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
- A script can have 30 million steps, 20,000 shapes and about 32 MB of memory. Lists with thousands of points are slow.
- The SVG is a part of the page, so each reader loads all of it. `print` has up to 1.8 MB, and 200 kB with `preset: bold`. The preset `fine` can be too large for `strokes` and `print`.
- `weight: bold` makes the title bold. Italic letters and single bold words are not possible.
- The font is Instrument Sans, for Latin letters. It has the [SIL Open Font License](../examples/docs_text/OFL.txt).
- The scripts use the library [smartstring](https://crates.io/crates/smartstring/1.0.1) without a change. It has the Mozilla Public License 2.0. All licenses are in `assets/licenses.txt` of the plugin.

The plugin has no access to files or the network.

## Own Styles

`template/` is a complete plugin with one own style. Copy the folder and change it.

## Test

`tests/run.sh` builds the plugin, and uses it in the small site `tests/site` with the real Accent. It needs `accent`, `cargo-component`, `wasm-tools` and `curl`.

`pack.sh` makes the files of a release, and `tests/release.sh` installs them in a new site, together with a plugin from the template.

## Release

1. Set the version in `plugin.toml` and `Cargo.toml`, and in the commands of the guide and of this page.
2. Start the workflow Release by hand. It makes the files and publishes nothing.
3. Push the tag, such as `plugin-v0.1.0`. The workflow makes the release with the archive, its checksum and `hub-entry-0.1.0.json`.
4. For the hub, open a pull request in [AccentCMS/hub-registry](https://github.com/AccentCMS/hub-registry) with that file as `plugins/accent-paintr/0.1.0.json`. Do not use the file from your computer, because its archive has other bytes.

A published version cannot change. For a mistake, make a new version.
