# Changelog

## 0.0.21

The parts that describe a picture are now in their own crate, `accent-paintr-core`. It needs no window and no graphics card, and works in WebAssembly. `accent-paintr` exports all of it, so most paintings need no change.

New:

- `Picture::paint` paints a frame without the desktop tool, and `Picture::svg` returns it for a web page: with its own ids, a size limit, a title and a description for screen readers, and photos as links

What to change:

- `Image::load(&gpu, file)` is now `Image::load(file)`, and `Image::from_bytes(&gpu, content)` is `Image::from_bytes(content)`. An image that is too large for the graphics card gives an error when it is painted, not when it is loaded
- `Options::world` has the type `WorldOptions`, with the same fields as before. `World::from(options.world)` turns it into a `World`. Paintings get a `World` as before
