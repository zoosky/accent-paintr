# Changelog

## 0.0.21

The parts that describe a picture are now in their own crate, `accent-paintr-core`. It needs no window and no graphics card, and works in WebAssembly. `accent-paintr` exports all of it, so most paintings need no change.

New:

- `Picture::paint` paints a frame without the desktop tool, and `Picture::svg` returns it for a web page: with its own ids, a size limit, a title and a description for screen readers, and photos as links
- `Picture::image_file` returns it as a JPEG or PNG file, painted without a graphics card
- `plugin/` is a plugin for Accent CMS. It turns a recipe in a `paintr` code block into a picture. Its first release is `plugin-v0.1.0`, see its README
- Recipes: a few lines of text name a painting, its seed, its size and its parameters. `Paintings` reads them, with limits for the size, the paths and the time. **C** in the preview copies the current values as a recipe
- A recipe can have a script in place of a style: a short program in the language Rhai below a line `---`. It paints with 14 calls, such as `curve`, `circle` and `noise`, and its title always stays readable. It cannot read files or the network, and its work is limited. `styles::all` also reads such recipes, and `Paintings::with_scripts` adds them to your own paintings. Without the feature `scripts` of the core, there are none
- The program `accent-paintr` paints a recipe file: `cargo run --release -- storm.paintr --watch`. `run_recipe` does the same in your own program
- `Font::title` puts a text into a space: it breaks the lines, and finds the largest letters that fit. `bounds` and `outline` tell the painting where the title is
- `Image::with_look` changes the colors of a photo: `Look::duotone`, `tint`, `gray` and `shade`, each with a strength. `Image::colors` returns its main colors
- `PlacedImage::title` finds a calm place for a title on a photo, and gives it letters and a shade with sufficient contrast. `contrast` compares two colors
- `PlacedImage::strokes` paints a photo again with brush strokes, dots or lines that follow its edges. `StrokeOptions` sets their size, how much detail is left, their limit, and a calm place for a title
- `styles` has seven finished designs for any title, with and without a photo: `rings`, `field`, `strokes`, `blocks`, `layers`, `print` and `network`. `styles::all` returns them for recipes. `weight: bold` gives a bold title, and `place` sets where it is
- A recipe can have a `preset`, a name for some values. `Paintings::preset` adds one. If your painting has a parameter with the name `preset`, change its name
- `Font` also reads WOFF and WOFF2 files, the fonts of websites. `with_weight` selects a weight, if the file has more than one. `TitleStyle::note_font` is another font for the note
- `TitleStyle` and `PlaceOptions` cannot be compared with `==` now, because they can contain a font
- `PlaceOptions::space` is the part of the picture where a title can be
- `Canvas::set_description` says what a picture shows, for people who cannot see it. `Picture::description` returns it, and `Picture::svg` tells it to screen readers
- Parameters can also be a text, a color or a photo, with the types `String`, `LinSrgb` and `Photo`
- **W** in the preview switches the view between print colors and web colors, which are those that readers of a web page see. With `--format svg`, it starts with web colors

What to change:

- `Image::load(&gpu, file)` is now `Image::load(file)`, and `Image::from_bytes(&gpu, content)` is `Image::from_bytes(content)`. An image that is too large for the graphics card gives an error when it is painted, not when it is loaded
- `Options::world` has the type `WorldOptions`, with the same fields as before. `World::from(options.world)` turns it into a `World`. Paintings get a `World` as before
