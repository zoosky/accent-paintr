---
title: Accent CMS
date: 2026-12-31
lead: Illustrations for the articles of a website, from a few lines of text.
tags: [docs, plugin]
cover: cover.jpg
cover_alt: "Hills of cut paper in green and blue, with a title on the first hill."
cover_hidden_in_single: true
menu:
  order: 12
---

[Accent CMS](https://accentcms.dev) makes websites from Markdown files. With the plugin `accent-paintr`, an author writes a [recipe](/posts/other-programs#recipes) in an article, and the website shows a picture:

````markdown
```paintr
style: layers
title: The quiet hours before a storm
color: "#2f7f86"
```
````

```paintr
style: layers
title: The quiet hours before a storm
color: "#2f7f86"
```

The plugin painted each picture on this page. You do not need Rust or a graphics card to use it.

## Install the Plugin

The plugin needs Accent 0.30.0-rc.9 or a later version. Download the plugin from its [release](https://github.com/zoosky/accent-paintr/releases/tag/plugin-v0.1.0), and install it in the folder of your website:

```bash
cd my-site
curl -LO https://github.com/zoosky/accent-paintr/releases/download/plugin-v0.1.0/accent-paintr-0.1.0.tar.gz
accent plugin install accent-paintr --allow-unverified --from accent-paintr-0.1.0.tar.gz
```

Then turn on plugins in the `config.yaml` of your website:

```yaml
plugins:
  enabled: true
  directory: "./plugins"
```

## The Styles

Each style is a finished design. If you change the title, the picture changes. The page [Styles](/posts/styles) has all parameters and the presets.

`rings` paints fine arcs around a point:

```yaml
style: rings
title: The quiet hours before a storm
note: By Ágnes Jäger
```

```paintr
style: rings
title: The quiet hours before a storm
note: By Ágnes Jäger
```

`field` paints lines that flow around the title:

```yaml
style: field
title: A house at the end of the road
color: "#2f7f86"
```

```paintr
style: field
title: A house at the end of the road
color: "#2f7f86"
```

`strokes` paints brush strokes:

```yaml
style: strokes
title: Market day
preset: bold
```

```paintr
style: strokes
title: Market day
preset: bold
```

`blocks` paints simple shapes, like a printed poster:

```yaml
style: blocks
title: Why every harbor counts its boats
```

```paintr
style: blocks
title: Why every harbor counts its boats
```

`layers` paints hills of cut paper:

```yaml
style: layers
title: First light over the hills
note: A walk in five parts
```

```paintr
style: layers
title: First light over the hills
note: A walk in five parts
```

`print` paints dots with two inks:

```yaml
style: print
title: What the glacier tells us
preset: bold
```

```paintr
style: print
title: What the glacier tells us
preset: bold
```

`network` paints points that are joined by thin lines:

```yaml
style: network
title: How small towns share their power
```

```paintr
style: network
title: How small towns share their power
```

## Photos of the Article

`rings`, `blocks` and `layers` can show a photo. Put the file into the folder of the article, and write its name:

```yaml
style: rings
title: What the lake keeps
photo: lake.jpg
place: top-left
```

```paintr
style: rings
title: What the lake keeps
photo: lake.jpg
place: top-left
```

The plugin cannot see the photo, thus it does not know where the calm parts are. Use `place` to set where the title is. A shade behind the title makes sure that people can read it.

The photo can also have an address on your website that starts with `/media/` or `/content-media/`. Photos from other websites are not possible.

If your website has more than one language, write the other languages in `config.yaml`. Then translated pages find the photos:

```yaml
plugins:
  enabled: true
  directory: "./plugins"
  config:
    accent-paintr:
      languages: ["de"]
```

Photo: © 2026 Zoo Sky. All rights reserved.

## What the Plugin Cannot Do

- The pictures do not move, and they cannot use shaders.
- Some colors are different from the desktop tool. The page [Web Colors](/glossary/web-colors) tells you why.
- The font is Instrument Sans, which has only Latin letters.
- `field`, `strokes`, `print` and `network` cannot show a photo, because they need its pixels.
- A picture can have a maximum of 2 MB. If it is too large, use `preset: bold`.
- The picture is only in the article. Lists of articles and links on social networks do not show it.

The title in the picture does not replace the title of the article. Always write a title for the page too. For a picture with a photo, add a `description` for people who cannot see it.

## Your Own Style

For your own design, write a [script](/posts/scripts) in the article. For a design that needs more than the calls of a script, make a plugin with a painting in Rust. The folder `plugin/template` of the repository is a complete plugin with one style. Make a copy of it, and build it:

```bash
cp -R accent-paintr/plugin/template my-paintings
cd my-paintings
cargo component build --release
mkdir -p ../my-site/plugins/my-paintings
cp plugin.toml ../my-site/plugins/my-paintings/
cp target/wasm32-wasip1/release/my_paintings.wasm ../my-site/plugins/my-paintings/plugin.wasm
```

`plugin.toml` contains the word that starts a code block:

```toml
[diagram]
# The word after the three backticks of a code block. Each plugin needs its own.
languages = ["mypaint"]
```

The [parameters](/posts/parameters) of the painting are the lines that an author can write:

```rust
#[derive(Parameters)]
struct Sunrise {
    #[parameter(default = "Untitled")]
    title: String,
    #[parameter(default = hex(0xe4572e))]
    color: LinSrgb,
    #[parameter(default = 9, min = 1, max = 40)]
    rays: u32,
}
```

Design the painting in the preview of the desktop tool first. Then put its function into the plugin.
