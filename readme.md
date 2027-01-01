# accent-paintr

[![Rust](https://github.com/zoosky/accent-paintr/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/zoosky/accent-paintr/actions/workflows/rust.yml)
[![Docs](https://github.com/zoosky/accent-paintr/actions/workflows/docs.yml/badge.svg?branch=main)](https://github.com/zoosky/accent-paintr/actions/workflows/docs.yml)
[![Specs](https://github.com/zoosky/accent-paintr/actions/workflows/specs.yml/badge.svg?branch=main)](https://github.com/zoosky/accent-paintr/actions/workflows/specs.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](license.md)

A brush for generative art.

**[Website](https://zoosky.github.io/accent-paintr/)** · **[Guide](https://zoosky.github.io/accent-paintr/posts/)** · **[Gallery](https://zoosky.github.io/accent-paintr/posts/gallery/)** · **[Examples](examples)**

accent-paintr is a graphics library and command line tool for print and web. You write a composition in Rust, and it paints it in a window or saves it as images.

![Downpour, a drip painting](docs/content/posts/gallery/gallery-downpour.png)

*Downpour*, from the [gallery](https://zoosky.github.io/accent-paintr/posts/gallery/). Its source is in [`examples/gallery_downpour.rs`](examples/gallery_downpour.rs).

## Features

* Repeatable paintings: every random number comes from a seed
* Export at any resolution without changing the picture
* A different GLSL shader for each path, if you like
* Live editing of shaders, with `#include` support
* Uniforms from plain Rust structs, with a derive macro
* Animation, and a brainstorm mode to compare seeds
* [Scripts](https://zoosky.github.io/accent-paintr/posts/scripts/) that paint a picture without Rust, in an article or on your computer
* A [core](accent-paintr-core) without a window or a graphics card, for other programs and WebAssembly

## Getting Started

You need a current stable version of Rust, and a graphics card with Metal, Vulkan or DirectX 12.

```bash
cargo new illustrations && cd illustrations
cargo add --git https://github.com/zoosky/accent-paintr accent-paintr
```

The [guide](https://zoosky.github.io/accent-paintr/) continues from here. To see an example first, clone this repository and run:

```bash
cargo run --release --example gallery_downpour
```

## Credits

accent-paintr is partially based on [valora](https://github.com/turnage/valora) by Payton Turnage, 2018, used under the MIT license.

## License

[MIT](license.md). The photos in `examples/photos/` are © 2026 Zoo Sky, all rights reserved, see [their license](examples/photos/license.md).
