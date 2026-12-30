---
title: Running a Painting
date: 2026-12-29
lead: Preview a painting, find a seed you like, and export it.
tags: [docs, cli]
cover: anemone-seed-3.png
cover_alt: "Thousands of fine threads that spread out from a ring."
cover_hidden_in_single: true
menu:
  order: 2
---

Every painting that uses `Options::from_args()` is also a command line program. Put its options after `--`, so that cargo passes them on:

```bash
cargo run --release -- --seed 7
```

Always use `--release`. Debug builds paint much more slowly.

### Previewing in a Window

Without `--output`, the painting opens in a window and runs until you close it. These keys work there:

- **Right** goes to the next seed, **Left** goes back to the one before
- **R** picks a random seed. **Left** also leads back from there
- **S** saves the current frame as a PNG file, in the size that `--output` would give it
- **Space** pauses and continues
- **Enter** starts again with the same seed
- **W** switches the view between print colors and web colors. It saves nothing
- **C** copies the seed, the size and the parameters as a [recipe](/posts/parameters#copying-a-recipe)
- **P** shows or hides the sliders, if the painting has [parameters](/posts/parameters)
- **Escape** closes the window

If the painting is too large for the screen, the window is smaller and shows all of it. You can also resize the window. Saved pictures always have the full size.

The title of the window also shows the seed, and the terminal lists every seed that you look at. Pass it to `--seed` to paint the picture again.

**S** saves into the folder that you started the painting from. The file is named after the seed and the frame, for example `7_12.png`, and never replaces another file. The terminal shows its path.

Web pages mix half transparent colors in another way than the graphics card. The preview starts with print colors, which are those of saved PNG files, or with web colors if you use `--format svg`. After **W**, it shows web colors: what readers of a page see in an [SVG or JPEG picture](/posts/other-programs). The title of the window says which colors you see. Custom shaders are missing there, and there is white where nothing is painted. This needs more time for each frame, and does not work with `--keep-paint`. **S** saves the same file in both views: a PNG file with print colors, or with `--format svg` a file that has web colors in a browser.

`--frames 48` closes the window after 48 frames. Add `--brainstorm`, and the painting starts over instead of closing.

### Changing the Code

With `--watch`, you see changes to your code without starting the painting again:

```bash
cargo run -- --watch
```

When you save a file, the painting is built again, and the window goes on with the same seed, in the same place. An animation starts from its first frame. If the new code cannot be built, the terminal shows the mistake, and the old picture stays until it is fixed. If it stops with an error while it paints, the window waits for the next change.

Without `--release`, building is faster, but painting is slower. Try both. This works on macOS and Linux. Options that you pass to cargo itself, such as `--features`, are not used when it builds again. On Linux, the desktop may give the focus to the new window while you write. It ignores your keys then, until you click on it or come back to it.

### Saving to Files

With `--output`, accent-paintr opens no window and saves each frame as a PNG file in the folder you name:

```bash
cargo run --release -- --frames 1 --output out
```

This saves `out/0_1.png`. The name consists of the seed and the frame number. Frame 0 is never saved, so the first file is frame 1. Existing files with the same name are overwritten.

Without `--frames`, one frame is saved.

If a painting needs time to develop, skip its first frames with `--delay`. This saves only frame 101:

```bash
cargo run --release -- --delay 100 --frames 1 --output out
```

### Building Up a Picture

Each frame starts empty. With `--keep-paint`, a frame is painted on top of the one before, so a picture can grow over many frames:

```bash
cargo run --release -- --keep-paint --delay 100 --frames 1 --output out
```

If a painting always needs this, set `keep_paint` to `true` in the `Options` that you pass to `run` or `run_fn`. A new seed always starts empty.

### Comparing Seeds

With `--brainstorm` and `--output`, each file gets the next seed. This saves 20 different pictures, with the seeds 0 to 19:

```bash
cargo run --release -- --brainstorm --frames 20 --output out
```

Pick one, and paint it again with its `--seed`.

### Exporting at a Higher Resolution

`--width` and `--height` set the size of the world that you compose in. `--scale` multiplies the number of pixels and leaves the composition as it is. This saves the default world of 512 by 650 as an image of 4096 by 5200 pixels:

```bash
cargo run --release -- --scale 8 --frames 1 --output print
```

How far you can go depends on your graphics card. If the picture is too large, the error message tells you the largest scale that it can paint. Its memory can set a lower limit: a picture needs about 80 bytes per pixel, and more with `--keep-paint`.

Change the scale, not the width and height, to get a larger version of the same picture. If you use [custom shaders](/posts/custom-shaders), they have to take the scale into account.

### Printing

`--size` works out the scale for a paper size. This saves an A3 picture with 3508 by 4961 pixels:

```bash
cargo run --release -- --height 724 --size A3 --dpi 300 --output print
```

The sizes A0 to A6, `letter`, `legal` and `tabloid` have names. For others, give the width and height in mm, cm or inches, such as `30x40cm`. The paper is turned to match a painting that is wider than high.

The painting needs the proportions of the paper, because `--size` never changes the composition. The default world of 512 by 650 does not fit on A3, so the command above sets the height. If the proportions are wrong, the error message tells you a height that fits.

`--dpi` is the number of dots per inch, and 300 if you leave it out. The PNG file stores it, so that other programs show the size on paper. You can also use it with `--scale` or alone, where it does not change the number of pixels.

PNG files have 8 bits per color channel. If you want to edit the picture further, add `--bits 16`, so that gradients stay smooth. These files are larger, and not every program reads them.

### Saving Paths as SVG

`--format svg` saves the paths instead of pixels, for plotters and for programs such as Inkscape:

```bash
cargo run --release -- --format svg --output out
```

Curves stay curves, and you can change every path afterwards. The file has the width and height of the painting, or of the paper with `--size`. The scale makes no difference. **S** in the preview saves an SVG file too if you start it with `--format svg`.

Some things look different than in a PNG file:

- SVG files cannot have [custom shaders](/posts/custom-shaders). These paths get the color from `set_color`, and the terminal shows a warning
- Transparent colors come out lighter or darker, because other programs mix them in another way
- Very pointed corners of lines are cut off a bit shorter

Paths that reach over the edge are stored whole. Programs hide the rest, but a plotter may draw it.

### Painting a Picture Again

Every PNG file holds the settings it was painted with, so you can rename it without losing the seed. Many image viewers show them, and so does [ExifTool](https://exiftool.org):

```bash
exiftool -Seed -Settings -Commit picture.png
```

Add the text of `Settings` and a folder to your command, and you get the same picture again, with the same frame number:

```bash
cargo run --release -- --seed 7 --width 512 --height 650 --scale 1 --bits 8 \
  --frames_per_second 24 --delay 29 --output again
```

Only frame 0, which you can save from the preview, has no `Settings`, because exports start with frame 1.

The file also has the version of accent-paintr. If you run the painting with `cargo` in a git repository, `Commit` is the version of your code. It ends with `-dirty` if there was code that you had not committed. No names of people or folders are stored.

### Making a Video

`--format mp4` saves all frames as one video. At the default rate of 24 frames per second, 120 frames make a video of five seconds:

```bash
cargo run --release -- --frames 120 --format mp4 --output out
```

This saves `out/0.mp4`, named after the seed. It needs [ffmpeg](https://ffmpeg.org). If it is not installed, the error message tells you how to get it.

`--format gif` saves an animation that repeats, and needs no other program. GIF files have at most 256 colors in each frame, and can become much larger than videos. They are good for short and small animations.

Videos and animations are not transparent. As in the preview, there is black where nothing is painted.

For another kind of video, save the frames as PNG files and join them yourself:

```bash
cargo run --release -- --frames 120 --output out
ffmpeg -framerate 24 -i out/0_%03d.png -pix_fmt yuv420p painting.mp4
```

`%03d` stands for a frame number with three digits. accent-paintr fills frame numbers with zeros up to the length of the `--frames` value, so use `%02d` for `--frames 48`.

### All Options

`--help` prints this list, and `-h` a short version.

```
A brush for generative art.

Usage: simple [OPTIONS]

Options:
  -e, --seed <SEED>
          The RNG seed for this painting
          
          [default: 0]

  -w, --width <WIDTH>
          The width in coordinate space of the painting.
          
          Coordinate space may differ from output space. If width is 500 but scale is 10, the
          painting will have a coordinate space width of 500, but the final output will have a width
          of 5000 pixels.
          
          [default: 512]

      --height <HEIGHT>
          The height in coordinate space of the painting.
          
          Coordinate space may differ from output space. If height is 500 but scale is 10, the
          painting will have a coordinate space height of 500, but the final output will have a
          height of 5000 pixels.
          
          [default: 650]

  -s, --scale <SCALE>
          The scale of the output.
          
          The final output space is (width*scale)x(height*scale). This value is useful for painting
          and doing work at one quickly rendering resolution, and later exporting at a much higher
          resolution while preserving the composition exactly.
          
          This value may be needed when writing shaders or using other raster graphics, to adjust
          them for the real output size. Vector painting such as with paths should not need to
          consider this.
          
          [default: 1.0]

  -f, --frames <FRAMES>
          The total number of frames in this painting. If it is not set, the preview runs until you
          close it, and one frame is saved to file

  -r, --frames_per_second <FRAMERATE>
          The number of frames (to try) to render per second
          
          [default: 24]

  -b, --brainstorm
          Compare seeds, or repeat the preview.
          
          * When rendering a limited number of frames to screen, the preview will not close.
          
          * When rendering to file, every frame will be rendered with a different seed.

      --watch
          Build the painting again when you save its code, and go on with the same seed. This works
          for previews that are started with `cargo run`, on macOS and Linux

      --keep-paint
          Keep the paint of the frame before, to build up a picture over many frames. Without this,
          each frame starts empty. A new seed always starts empty

  -d, --delay <DELAY>
          The number of frames to delay saving to file. For example, if delay=100, 100 frames will
          be rendered silently and then the 101st and those after it will be saved to file
          
          [default: 0]

  -o, --output <OUTPUT>
          Prefix of output path. Output is <prefix>/<seed>_<frame_number>.png, or .svg with --format
          svg. Videos are <prefix>/<seed>.mp4 or .gif, with all frames

      --format <FORMAT>
          The kind of files to save. SVG files hold the paths, for plotters and for editing, but no
          custom shaders. Their width and height are those of the painting, or of the paper with
          --size

          Possible values:
          - png: Pixels
          - svg: Paths
          - mp4: A video of all frames. This needs the program ffmpeg
          - gif: An animation of all frames, with at most 256 colors in each
          
          [default: png]

      --size <SIZE>
          The size for printing, instead of a scale: A0 to A6, letter, legal, tabloid, or a size
          such as 300x400mm, 30x40cm or 12x16in.
          
          The paper is turned to match the painting. If its proportions are different, there is an
          error.

      --dpi <DPI>
          The dots per inch for printing. PNG files store it, so that other programs show the size
          on paper. With a paper size, it is 300 if it is not set, and also sets the number of
          pixels

      --bits <BITS>
          The bits per color channel in PNG files, 8 or 16. With 16, gradients stay smooth when you
          edit the picture, but the files are larger
          
          [default: 8]

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
```
