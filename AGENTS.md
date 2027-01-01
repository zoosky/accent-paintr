# Agents Guide — accent-paintr

## What this is

`accent-paintr` is a Rust library and CLI for generative art.
You write visual compositions as code; the crate renders them to an image,
frame by frame, with repeatable RNG seeds and per-path GLSL shaders.

- Crate name: `accent-paintr` (lib name `accent_paintr`)
- Version: 0.0.21, the same as `accent-paintr-core`
- Rust: edition 2024, with the release and tools from `rust-toolchain.toml`
- Workspace members: `accent-paintr-core` (pictures without a graphics card) and
  `accent-paintr_derive` (proc-macro crate), both path dependencies
- License: MIT

## Repository layout

```
src/                    the desktop tool: window, graphics card, command line
  lib.rs                crate root: Options CLI, run_fn/run, prelude; exports the core
  brushes.rs            values and textures for the shaders of gradients and images
  recipes.rs, main.rs   the program accent-paintr, which paints a recipe file
  raster.rs             Path rasterizer — turns vector paths into GPU vertices
  gpu.rs                GPU handle (wgpu), painting and reading pictures
  glsl.rs               loads GLSL with #include, and adapts it from OpenGL to wgpu
  video.rs              saves all frames as an MP4 file (with ffmpeg) or a GIF file
  watch.rs              --watch: builds the painting again and replaces the program
  window.rs             the preview window (winit)
  render.rs             Renderer — frames, file/screen strategies
  parameters.rs         parameters as command line options, and those of a running painting
  panel.rs              the panel with the sliders (egui), painted with shaders/panel.wgsl
  paper.rs              paper sizes and dots per inch for printing
  preview.rs            keys and seeds of the preview window
  shaders.rs            ShaderProgram — live-reloading GLSL
  uniforms.rs           OwnedUniforms — derive-based GLSL uniform interface
  shaders/              paint.wgsl / default.frag / gradient.frag / image.wgsl / average.wgsl / window.wgsl /
                        panel.wgsl
accent-paintr-core/     what a picture is; no window, no graphics card, no command line
  src/lib.rs            crate root: prelude and types such as P2
  src/world.rs          World, Context
  src/frame.rs          Picture — paints a frame without the desktop tool
  src/canvas.rs         Canvas — the painting surface
  src/element.rs        what a canvas collects: Element, Brush, Clip, CustomShader
  src/forms/            Ngon, Ellipse, Polygon, Rect — shapes
  src/transforms/       rotate, scale, subdivide, translate
  src/attributes/       center
  src/paint.rs          Paint trait — how shapes get drawn
  src/path.rs           FlatIterPath — paths from points
  src/gradient.rs       Gradient — linear and radial
  src/picture.rs        Image — PNG and JPEG files
  src/look.rs           Look — changes the colors of an image, and finds its main colors
  src/text.rs           Font, Text, Letter — text from font files as paths
  src/place.rs          PlacedTitle, Shade — a readable place for a title on a photo
  src/strokes.rs        Strokes — a photo painted again with brush strokes, dots or lines
  src/styles.rs         rings, field, strokes, blocks, and in styles/ layers, print, network — finished designs for recipes; look at the sheet of
                        the example styles_sheet after a change
  src/title.rs          Title, TitleStyle — a text in several lines that fits a space
  src/parameters.rs     Parameters, Choice, Photo — names, kinds and limits of parameters
  src/recipe.rs         Paintings — reads and writes recipes, and paints them within limits
  src/script.rs         scripts in recipes (feature `scripts`): in script/, calls.rs has the calls and the limits,
                        shapes.rs what they paint, and shade.rs keeps the title readable
  src/svg.rs            Svg — the paths as an SVG file; SvgOptions — for web pages
  src/encode.rs         painted pixels as sRGB, and texts in PNG files
  src/pixels.rs         JPEG and PNG files without a graphics card (resvg), feature `pixels`; the
                        preview shows its colors after W
  examples/             docs_other_programs.rs, docs_recipes.rs and docs_styles.rs, the code of pages in
                        docs/content/; styles_sheet.rs paints all styles, titles and photos
  tests/shared/         a painting that the tests of both crates paint, and its SVG for web pages
  tests/shared/script.* a recipe that uses all calls, and its SVG
  tests/wasi.mjs        runs the tests in WebAssembly with Node.js
accent-paintr_derive/   proc-macro crate: the derives UniformSet, Parameters and Choice
plugin/                 the plugin for Accent CMS: recipes in `paintr` code blocks. Its own workspace, because it
                        is built with cargo-component; tests/run.sh tests it in tests/site.
                        pack.sh makes the files of a release, and template/ is a plugin to copy for own styles
examples/photos/        photos of the owner for examples and tests; not under the MIT license
examples/               simple.rs, diamonds.rs (+ pattern.frag, red.frag);
                        docs_* hold the code shown in docs/content/, and
                        gallery_* paint the pictures in the gallery, and style_* are the styles of the core
tests/render.rs         paints the documented examples and checks some pixels
tests/painting.rs       checks what a painting saves, and its command line; MP4 files only if
                        ffmpeg is installed
tests/docs.rs           checks the code blocks in docs/content/ against the code
docs/                   accent CMS documentation site (config.yaml + content/)
specs/                  accent CMS site with decisions, epics, features, bugs, glossary
changelog.md            what to change in paintings after an update
```

## Build and test

```bash
cargo build                      # debug build
cargo test                       # run the test suite
cargo check --all --features=ci  # CI-style check (deny(warnings))
cargo build --all --features=ci  # full build with CI lints
cargo fmt --all                  # format; CI checks this
cargo clippy --all --all-targets -- -D warnings  # lints; CI checks this
cargo run --example simple       # run an example (opens a window)
```

- The `ci` feature turns warnings into errors (`#![cfg_attr(feature = "ci", deny(warnings))]`).
  CI runs `cargo check --features=ci`, a check of the core without its feature `pixels`, Clippy, `cargo build --all`, and `cargo test --all`.
- The tests of the core also run in WebAssembly, with Node.js:

  ```bash
  export CARGO_TARGET_WASM32_WASIP1_RUNNER="node --no-warnings $PWD/accent-paintr-core/tests/wasi.mjs"
  cargo test -p accent-paintr-core --target wasm32-wasip1
  ```
- The plugin is not a part of `--all`. Test it after a change in the core; it needs `accent`,
  `cargo-component`, `wasm-tools` and `curl`. The build writes `src/bindings.rs`, so it comes first:

  ```bash
  plugin/tests/run.sh
  plugin/pack.sh && plugin/tests/release.sh   # the files of a release, and the template
  cd plugin && cargo fmt --check && cargo clippy --target wasm32-wasip1 -- -D warnings && cargo test
  ```
- Examples are binaries built from `examples/`; they use the CLI generated by clap
  from the `Options` struct in `src/lib.rs`.

## Conventions

- The crate name in Cargo.toml (`accent-paintr`) maps to the lib name `accent_paintr`;
  imports in examples use `use accent_paintr::prelude::*;`.
- `accent-paintr-core` never depends on wgpu, winit, egui or clap, and prints nothing. It keeps a
  shader as a `CustomShader`, which only the desktop tool can read. CI checks the dependencies.
- `tests/shared/harbor.svg` has to be the same on all systems. After a wanted change, write it again
  with `UPDATE=1 cargo test -p accent-paintr-core`, and look at it in a browser.
- Scripts are in articles for years. Add calls, but do not change what one does. `tests/shared/script.svg` has to be
  the same on all systems. So `script/` uses `libm`, and not `sin` or `powf` of the standard library.
- After a change of the calls, copy the table from the message of `cargo test --test docs` into
  `docs/content/posts/scripts/`. `script::describe()` is the page for agents that write scripts.
- `tests/pixels.rs` compares the pixels of a JPEG file with a number, also on all systems. If it changes
  after an update of resvg, look at the picture before you write the new number.
- The derives name the crate `accent_paintr`. Programs that only use the core rename it in their
  `Cargo.toml`, see `accent-paintr-core/src/lib.rs`.
- GLSL uniform names use the underscore form (`_accent_paintr_width`) because hyphens
  are invalid in GLSL identifiers.
- The derive crate is a path dependency: `accent-paintr_derive = { version = "0.1.0", path = "accent-paintr_derive" }`.
- Fragment shaders are GLSL as for OpenGL 4. `glsl.rs` puts their uniforms into a block for wgpu, and
  gives an error for what does not work. `v_position` and `v_color` come from `src/shaders/paint.wgsl`.
- `Cargo.lock` is gitignored; do not commit it.

## Documentation site

`docs/` is an [accent CMS](https://accentcms.dev) site (the project's documentation):

- Content: `docs/content/` (home, posts, glossary, about, archives, search)
- Models: `docs/models/` (site-wide frontmatter defaults, and the model of a glossary term)
- Theme: `docs/themes/papermood/` (papermood theme)
- Config: `docs/config.yaml`

Common tasks:

```bash
cd docs
accent validate   # validate content integrity
accent build      # static build into docs/output/
accent serve      # dev server (HTTPS, hot reload)
accent content move <FROM_URL> <TO_URL>   # move a page (keeps the shape)
```

The chapters `posts/accent-cms` and `posts/scripts` need the plugin, or else it shows the recipes as text and no error:

```bash
plugin/pack.sh && mkdir -p docs/plugins && cp -R plugin/target/stage/accent-paintr docs/plugins/
```

A `paintr` block there needs its recipe in the block before it. `tests/docs.rs` paints it.

Pushing a change in `docs/`, `plugin/` or the core to `main` builds the site with the `accent` version set in
`.github/workflows/docs.yml` and publishes it to GitHub Pages. `docs/output/` is not committed.

`specs/` is an Accent site too. Make new pages with `accent new`, which gives them the next number and the
right file name, such as `dNNN-title.md` for decisions. The rules are in `specs/models/`, and
`.github/workflows/specs.yml` runs `accent validate` for each change.

### Language

Write all text in `docs/` and `specs/` in ASD-STE100 Simplified Technical English (STE):

- Use the approved words of the STE dictionary, each with its one approved meaning. Names from the code,
  such as `Canvas`, and terms from `specs/content/glossary/` are permitted as technical names.
- Use the same word for the same thing everywhere.
- Use the active voice and simple verb tenses. Write instructions as commands, one for each sentence.
- Write a maximum of 20 words in a sentence of an instruction, and 25 in a sentence of a description.
- Write a maximum of 6 sentences in a paragraph, about one topic.

This does not apply to code blocks, the CLI help text and quotations.

### Glossary

`docs/content/glossary/` has one page for each term of the public website. `specs/content/glossary/` is for the
work on the project, and also has terms for features that do not exist yet. When you change a term that is in
both, change both.

To add a term, run `accent new glossary "Term" --path content/glossary/` in `docs/`. Delete the
heading from the page body, because the template shows the title. Write the definition as plain text, and put
code names in the page body. Build the site: it finds wrong paths in `related` and `chapter`.

### Moving pages

When moving or renaming a page, use `accent content move` — not `mv` — so the
move keeps the page's on-disk shape and rewrites references.

## Rules of thumb for agents

- Prefer the accent CLI (`accent content`, `accent validate`, `accent build`) over hand-editing
  docs content where it applies.
- Do not edit `docs/output/` — it is generated.
- `rust`, `yaml` (recipes) and GLSL (`c`) blocks in `docs/content/` must appear word for word (indentation aside)
  in `examples/`, `src/`, or `src/` and `examples/` of `accent-paintr-core/`, and the CLI help block must match `--help`. `tests/docs.rs` checks
  this. When you change an example, copy the formatted code into the page; when you add a block,
  add its code to a `docs_*` example. Examples in a subfolder need a `main.rs`, or cargo skips them.
  Also add new `docs_*` examples to `tests/render.rs`, which needs a graphics card, or
  on Linux the package `mesa-vulkan-drivers`, but no display. It also runs the examples of the core,
  `docs_other_programs` and `docs_recipes`, and compares them with `hills.jpg` and `tide.svg` on their page.
  `tests/render.rs` also repaints the `gallery_*` examples and compares them with the pictures in
  `docs/content/posts/gallery/`. After changing one, run its command from the gallery page and
  replace the picture.
  Run the whole `cargo test`: `cargo test --test docs` alone does not compile the examples.
- A new chapter needs `menu.order` in its frontmatter, which sorts the list and the previous and next
  links, and a `cover` picture with `cover_hidden_in_single: true` for the lists of chapters. The home
  page, the Docs page and the list beside the text show it on their own.
- The opening of the home page (`site.extra.papermood.home_info.seeds` in `docs/config.yaml`) shows
  pictures of `gallery_estuary` as JPEG files from `docs/content/home/`. After changing that example,
  paint them again with the command on the page.
- Keep the docs consistent with the crate: crate names, uniform names, and the CLI help text
  in `docs/content/` should match `src/`, `accent-paintr-core/src/` and the examples.
