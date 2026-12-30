//! Finds a place for a title on a photo, where people can read it.

use crate::{
    Align, BlendMode, Canvas, Font, Gradient, P2, Paint, PlacedImage, Rect, Result, Title,
    TitleStyle, Translate, V2, VerticalAlign, World, hex,
};
use half::f16;
use palette::{
    LinSrgb,
    encoding::{FromLinear, IntoLinear, Srgb},
};

/// At how many points along the longer side of the picture the photo is compared.
const POINTS: f32 = 800.;

/// The side of the squares in which it is compared, in points.
const BLOCK: usize = 4;

/// The contrast is a little higher than asked for, because programs round colors and mix neighboring
/// pixels in different ways.
const RESERVE: f32 = 1.12;

/// The strongest bright shade that is better than a dark one. It looks like fog, while a dark shade
/// keeps the colors of the photo.
const MOST_FOG: f32 = 0.25;

/// Returns the contrast of two colors as WCAG, the rules for accessible web pages, defines it: from 1
/// for the same color to 21 for black and white.
pub fn contrast(a: LinSrgb, b: LinSrgb) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(color: LinSrgb) -> f32 {
    0.2126 * color.red + 0.7152 * color.green + 0.0722 * color.blue
}

/// Where a title can be on a photo, and how it looks there.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceOptions {
    /// The sizes of the title. Its `align` and `vertical` come from the place.
    pub style: TitleStyle,
    /// The distance to the edges of the picture.
    pub margin: f32,
    /// The place, if the photo should not decide.
    pub place: Option<(Align, VerticalAlign)>,
    /// The two colors that the letters can have.
    pub light: LinSrgb,
    pub dark: LinSrgb,
    /// The least contrast between the letters and everything behind them.
    pub contrast: f32,
    /// The colors that are painted on the photo before the shade.
    pub art: Vec<LinSrgb>,
}

impl PlaceOptions {
    /// Returns options for a picture of this size, with the contrast of 4.5 that WCAG asks for.
    pub fn new(world: &World) -> Self {
        Self {
            style: TitleStyle::new(world),
            margin: world.width.min(world.height) * 0.08,
            place: None,
            light: hex(0xffffff),
            dark: hex(0x101010),
            contrast: 4.5,
            art: vec![],
        }
    }
}

/// A title at its place on a photo. `PlacedImage::title` makes it.
///
/// Paint the photo first, then art, the shade, and the title at the end.
#[derive(Debug, Clone)]
pub struct PlacedTitle {
    pub title: Title,
    /// The color for the letters.
    pub color: LinSrgb,
    pub shade: Shade,
}

/// A soft layer behind a title. It is as strong as the contrast needs, and gets weaker with the distance
/// to the title.
#[derive(Debug, Clone, PartialEq)]
pub struct Shade {
    /// From 0, where nothing is painted, to 1.
    pub strength: f32,
    look: Layer,
    world: Rect,
    /// Where it starts and ends to be visible.
    ends: [P2; 2],
    /// The part between these two places has the full strength.
    full: [f32; 2],
}

/// How a shade changes the colors behind it.
#[derive(Debug, Copy, Clone, PartialEq)]
enum Layer {
    /// Multiplies them with a color. Dark parts stay as they are, so the photo keeps its contrast, and it
    /// is nearly the same for sRGB values and for light.
    Dark(LinSrgb),
    /// Covers them with a bright color.
    Bright(LinSrgb),
}

impl Paint for Shade {
    fn paint(&self, canvas: &mut Canvas) {
        if self.strength <= 0. {
            return;
        }
        const STEPS: usize = 6;
        let [from, to] = self.ends;
        let (color, opacity, mode) = match self.look {
            Layer::Dark(color) => (dark_factor(color, self.strength), 1., BlendMode::Multiply),
            Layer::Bright(color) => (color, self.strength, BlendMode::Normal),
        };
        let mut gradient = Gradient::linear(from, to);
        let steps = (0..=STEPS).map(|step| step as f32 / STEPS as f32);
        // Without a visible edge at both ends.
        let soft = |part: f32| opacity * part * part * (3. - 2. * part);
        for part in steps.clone() {
            gradient = gradient.color_alpha(part * self.full[0], color, soft(part));
        }
        for part in steps.rev() {
            let place = 1. - part * (1. - self.full[1]);
            gradient = gradient.color_alpha(place, color, soft(part));
        }
        let last_mode = canvas.blend_mode();
        canvas.set_gradient(&gradient);
        canvas.set_blend_mode(mode);
        canvas.paint(self.world);
        canvas.fill();
        canvas.set_blend_mode(last_mode);
    }
}

/// Returns the color that a dark shade of this strength multiplies with.
fn dark_factor(color: LinSrgb, strength: f32) -> LinSrgb {
    let part = |value: f32| decode(1. - strength * (1. - encode(value)));
    LinSrgb::new(part(color.red), part(color.green), part(color.blue))
}

impl PlacedImage {
    /// Finds a calm place for a title on the photo, and a color and a shade that make it readable.
    ///
    /// The same photo always gives the same place. An image that is only a link has no colors. Its
    /// title is at the lower left if the options have no place, and its shade is strong enough for any
    /// photo.
    pub fn title(
        &self,
        world: &World,
        font: &Font,
        text: &str,
        options: &PlaceOptions,
    ) -> Result<PlacedTitle> {
        if !(options.contrast.is_finite() && options.contrast >= 1.) {
            anyhow::bail!("a contrast is at least 1, but it is {}", options.contrast);
        }
        if let Some(problem) = self.problem() {
            anyhow::bail!(problem);
        }
        let map = Map::new(self, world);
        let mut best: Option<(f32, Title)> = None;
        for align in [Align::Left, Align::Right, Align::Center] {
            if options.place.is_some_and(|(wanted, _)| wanted != align) {
                continue;
            }
            let (title, inner) = fit(world, font, text, options, align)?;
            for row in 0..=4 {
                let vertical = match row {
                    0 => Some(VerticalAlign::Bottom),
                    2 => Some(VerticalAlign::Middle),
                    4 => Some(VerticalAlign::Top),
                    _ => None,
                };
                if options
                    .place
                    .is_some_and(|(_, wanted)| Some(wanted) != vertical)
                {
                    continue;
                }
                let bounds = title.bounds();
                let free = inner.height - bounds.height;
                let y = inner.bottom_left.y + free * row as f32 / 4.;
                let title = title
                    .clone()
                    .translate(V2::new(0., y - bounds.bottom_left.y));
                // People look for a title at the lower left and at the edges.
                let unusual = match row {
                    0 => 0.,
                    4 => 0.01,
                    _ => 0.03,
                } + match align {
                    Align::Left => 0.,
                    Align::Right => 0.015,
                    Align::Center => 0.03,
                };
                let score = map.unrest(title.bounds()) + unusual;
                if best.as_ref().is_none_or(|(least, _)| score < *least) {
                    best = Some((score, title));
                }
            }
        }
        let Some((_, title)) = best else {
            anyhow::bail!("found no place for the title");
        };
        self.make_readable(world, title, options)
    }

    /// Chooses the color of the letters that needs the weaker shade.
    fn make_readable(
        &self,
        world: &World,
        title: Title,
        options: &PlaceOptions,
    ) -> Result<PlacedTitle> {
        let bounds = title.bounds();
        let pad = title.size() * 0.15;
        let area = Rect {
            bottom_left: bounds.bottom_left - V2::new(pad, pad),
            width: bounds.width + 2. * pad,
            height: bounds.height + 2. * pad,
        };
        let behind = Behind::new(self, area, &options.art);
        let light = behind.shade(options.light, options.contrast);
        let dark = behind.shade(options.dark, options.contrast);
        let (color, (look, strength)) = match (light, dark) {
            (Some(light), Some(dark)) if dark.1 > MOST_FOG || light.1 <= dark.1 => {
                (options.light, light)
            }
            (_, Some(dark)) => (options.dark, dark),
            (Some(light), None) => (options.light, light),
            (None, None) => anyhow::bail!(
                "neither the light nor the dark color for the letters can have a contrast of {}",
                options.contrast
            ),
        };
        let is_empty = title.lines().is_empty() && title.note().is_none();
        let strength = if is_empty { 0. } else { strength };
        let (ends, full) = fades(world, area);
        Ok(PlacedTitle {
            title,
            color,
            shade: Shade {
                strength,
                look,
                world: world.rect(),
                ends,
                full,
            },
        })
    }
}

/// Returns the title in a corner, and the space where it can move up and down.
fn fit(
    world: &World,
    font: &Font,
    text: &str,
    options: &PlaceOptions,
    align: Align,
) -> Result<(Title, Rect)> {
    let margin = options.margin;
    let inner = Rect {
        bottom_left: P2::new(margin, margin),
        width: world.width - 2. * margin,
        height: world.height - 2. * margin,
    };
    let style = TitleStyle {
        align,
        vertical: VerticalAlign::Bottom,
        ..options.style.clone()
    };
    // A part of the photo stays free, if the title is not too long for that.
    let width = match world.width > world.height * 1.2 {
        true => inner.width * 0.65,
        false => inner.width,
    };
    let share = match align {
        Align::Left => 0.,
        Align::Center => 0.5,
        Align::Right => 1.,
    };
    let small = Rect {
        bottom_left: inner.bottom_left + V2::new((inner.width - width) * share, 0.),
        width,
        height: inner.height * 0.5,
    };
    let title = match font.title(text, small, &style) {
        Ok(title) => title,
        Err(_) => font.title(text, inner, &style)?,
    };
    Ok((title, inner))
}

/// Returns the ends of the shade, and between which places it has its full strength. It goes across the
/// whole picture, in the direction in which it covers less.
fn fades(world: &World, area: Rect) -> ([P2; 2], [f32; 2]) {
    let fade = world.width.min(world.height) * 0.4;
    let (from, to) = (
        area.bottom_left,
        area.bottom_left + V2::new(area.width, area.height),
    );
    // How much of the picture a layer from the nearer edge covers.
    let covered = |from: f32, to: f32, side: f32| to.min(side - from) / side;
    let is_vertical =
        covered(from.y, to.y, world.height) <= covered(from.x, to.x, world.width) * 1.2;
    let (ends, length) = if is_vertical {
        let ends = [from.y - fade, to.y + fade].map(|y| P2::new(0., y));
        (ends, area.height)
    } else {
        let ends = [from.x - fade, to.x + fade].map(|x| P2::new(x, 0.));
        (ends, area.width)
    };
    let all = length + 2. * fade;
    (ends, [fade / all, (fade + length) / all])
}

/// How bright the photo is, and how much that changes, at points of the picture.
struct Map {
    /// How many blocks there are per unit of the world.
    scale: f32,
    size: (usize, usize),
    /// From the lower left.
    blocks: Vec<Block>,
}

struct Block {
    /// The mean brightness, and how much it changes inside of the block.
    mean: f32,
    change: f32,
    /// The part that the photo does not cover.
    open: f32,
}

impl Map {
    fn new(photo: &PlacedImage, world: &World) -> Self {
        let scale = POINTS / world.width.max(world.height);
        let count = |side: f32| ((side * scale).round() as usize).max(1);
        let size = (count(world.width), count(world.height));
        let (width, height) = photo.image.size();
        let shrink = |side: u32, shown: f32| ((shown * scale).ceil().max(1.) as u32).min(side);
        let is_link = photo.image.pixels().is_empty();
        let photo = PlacedImage {
            image: photo.image.shrunken((
                shrink(width, photo.rect.width),
                shrink(height, photo.rect.height),
            )),
            rect: photo.rect,
        };
        // Nothing where the photo is not.
        let brightness = |x: usize, y: usize| -> Option<f32> {
            let point = P2::new((x as f32 + 0.5) / scale, (y as f32 + 0.5) / scale);
            if is_link {
                let place = point - photo.rect.bottom_left;
                let is_inside = (0. ..=photo.rect.width).contains(&place.x)
                    && (0. ..=photo.rect.height).contains(&place.y);
                return is_inside.then_some(0.5);
            }
            let color = photo.color_at(point)?;
            // About as bright as it looks.
            (color.alpha > OPAQUE).then(|| luminance(color.color).max(0.).sqrt())
        };
        let blocks_in = (size.0.div_ceil(BLOCK), size.1.div_ceil(BLOCK));
        let mut blocks = vec![];
        for row in 0..blocks_in.1 {
            for column in 0..blocks_in.0 {
                let range = |i: usize, side: usize| i * BLOCK..((i + 1) * BLOCK).min(side);
                let (mut sum, mut squares, mut count, mut open) = (0., 0., 0., 0.);
                for y in range(row, size.1) {
                    for x in range(column, size.0) {
                        let value = brightness(x, y);
                        open += if value.is_none() { 1. } else { 0. };
                        let value = value.unwrap_or(0.5);
                        sum += value;
                        squares += value * value;
                        count += 1.;
                    }
                }
                let mean: f32 = sum / count;
                blocks.push(Block {
                    mean,
                    change: (squares / count - mean * mean).max(0.).sqrt(),
                    open: open / count,
                });
            }
        }
        Self {
            scale: scale / BLOCK as f32,
            size: blocks_in,
            blocks,
        }
    }

    /// Returns how much the brightness changes in an area: 0 for one color, and about 0.2 for a busy
    /// place. It is above 1 where the photo is not.
    fn unrest(&self, area: Rect) -> f32 {
        let range = |from: f32, length: f32, count: usize| {
            let first = ((from * self.scale).floor().max(0.) as usize).min(count);
            let last = (((from + length) * self.scale).ceil().max(0.) as usize).min(count);
            first..last
        };
        let xs = range(area.bottom_left.x, area.width, self.size.0);
        let ys = range(area.bottom_left.y, area.height, self.size.1);
        let blocks: Vec<&Block> = ys
            .flat_map(|y| &self.blocks[y * self.size.0 + xs.start..y * self.size.0 + xs.end])
            .collect();
        if blocks.is_empty() {
            return 0.;
        }
        let average = |values: &[f32]| values.iter().sum::<f32>() / values.len() as f32;
        let part = |f: fn(&Block) -> f32| -> Vec<f32> { blocks.iter().map(|b| f(b)).collect() };
        let mean = average(&part(|block| block.mean));
        let squares = average(&part(|block| block.mean * block.mean));
        // Details disturb more than a slow change. A small thing in a calm place, such as a boat, counts
        // more than its size, because a title should not cover it.
        let mut changes = part(|block| block.change);
        changes.sort_by(f32::total_cmp);
        let largest = &changes[changes.len() * 9 / 10..];
        let open = average(&part(|block| block.open));
        (average(&changes) + average(largest)) / 2.
            + (squares - mean * mean).max(0.).sqrt() * 0.5
            + if open > 0. { 1. + open } else { 0. }
    }
}

/// All colors that are behind a title.
struct Behind {
    /// Groups of similar colors, with the least and the largest sRGB values that each group can have.
    groups: Vec<[LinSrgb; 2]>,
    mean: LinSrgb,
}

/// The least opacity of a pixel that hides what is behind it.
const OPAQUE: f32 = 0.999;

impl Behind {
    /// Looks at each pixel of the photo, and not at a smaller version. So the contrast is right in all
    /// sizes, whether a program mixes neighboring pixels or not.
    fn new(photo: &PlacedImage, area: Rect, art: &[LinSrgb]) -> Self {
        const STEPS: f32 = 32.;
        let step = |value: f32| ((encode(value) * STEPS) as u16).min(STEPS as u16 - 1);
        let index = |[red, green, blue]: [u16; 3]| usize::from(red << 10 | green << 5 | blue);
        // The least and the largest value of each channel.
        let mut limits = vec![[[f16::INFINITY; 3], [f16::ZERO; 3]]; 1 << 15];
        let mut add = |color: [f16; 3], steps: [u16; 3]| {
            let [least, largest] = &mut limits[index(steps)];
            for i in 0..3 {
                least[i] = least[i].min(color[i]);
                largest[i] = largest[i].max(color[i]);
            }
        };
        for color in art {
            let color = [color.red, color.green, color.blue].map(|value| value.clamp(0., 1.));
            add(color.map(f16::from_f32), color.map(step));
        }

        let rect = photo.rect;
        let (width, height) = photo.image.size();
        // The pixels in the area, and those next to it.
        let range = |from: f32, to: f32, count: u32| {
            let place = |part: f32| part.clamp(0., 1.) * count as f32;
            let first = (place(from).floor() as usize).saturating_sub(1);
            first..(place(to).ceil() as usize + 1).min(count as usize)
        };
        let left = (area.bottom_left.x - rect.bottom_left.x) / rect.width;
        let right = left + area.width / rect.width;
        let bottom = (area.bottom_left.y - rect.bottom_left.y) / rect.height;
        let top = bottom + area.height / rect.height;
        // Where nothing covers it, there can be any color.
        let mut is_open = left < 0. || right > 1. || bottom < 0. || top > 1.;

        let (mut sum, mut count) = ([0_f64; 3], 0_f64);
        let pixels = photo.image.pixels();
        if !pixels.is_empty() {
            // There are only so many different numbers, and encoding is slow.
            let steps: Vec<u16> = (0..=u16::MAX)
                .map(|bits| step(f16::from_bits(bits).to_f32()))
                .collect();
            let columns = range(left, right, width);
            for row in range(1. - top, 1. - bottom, height) {
                let start = row * width as usize;
                for pixel in &pixels[start + columns.start..start + columns.end] {
                    let [red, green, blue, alpha] = *pixel;
                    if alpha.to_f32() <= OPAQUE {
                        is_open = true;
                        continue;
                    }
                    let color = [red, green, blue];
                    add(
                        color,
                        color.map(|value| steps[usize::from(value.to_bits())]),
                    );
                    for (sum, value) in sum.iter_mut().zip(color) {
                        *sum += value.to_f64();
                    }
                    count += 1.;
                }
            }
        }
        let found = limits.iter().filter(|[least, _]| least[0].is_finite());
        let mut groups: Vec<_> = found
            .map(|limits| {
                limits.map(|color| {
                    let [red, green, blue] = color.map(f16::to_f32);
                    LinSrgb::new(red, green, blue)
                })
            })
            .collect();
        if pixels.is_empty() {
            groups.push(photo.image.limits());
        }
        if is_open {
            groups.push([LinSrgb::new(0., 0., 0.), LinSrgb::new(1., 1., 1.)]);
        }
        let mean = match count > 0. {
            true => sum.map(|sum| (sum / count) as f32),
            false => [0.2; 3],
        };
        Self {
            groups,
            mean: LinSrgb::new(mean[0], mean[1], mean[2]),
        }
    }

    /// Returns the least strength of a shade that gives letters of this color enough contrast. Returns
    /// nothing if no shade can do that.
    fn shade(&self, letters: LinSrgb, contrast: f32) -> Option<(Layer, f32)> {
        let is_light = luminance(letters) > 0.18;
        let (black, white) = (LinSrgb::new(0., 0., 0.), LinSrgb::new(1., 1., 1.));
        // More than on black and on white is not possible.
        let most = self::contrast(letters, black).max(self::contrast(letters, white)) * 0.999;
        let contrast = (contrast * RESERVE).min(most).max(contrast);
        // The shade has a bit of the color of the photo, if the contrast permits that.
        let layers = if is_light {
            let most = self.mean.red.max(self.mean.green).max(self.mean.blue);
            [self.mean * (0.08 / most.max(0.08)), black].map(Layer::Dark)
        } else {
            let mean = luminance(self.mean);
            let part = ((0.85 - mean) / (1. - mean).max(1e-3)).clamp(0., 1.);
            [self.mean * (1. - part) + white * part, white].map(Layer::Bright)
        };
        layers.into_iter().find_map(|layer| {
            let works = |strength: f32| {
                // All colors have to be on the same side, or else a mix of two could be like the letters.
                [0, 1].into_iter().any(|side| {
                    self.groups.iter().all(|limits| {
                        let mixes = layer.apply(limits[side], strength);
                        mixes.into_iter().all(|behind| {
                            let is_darker = luminance(behind) < luminance(letters);
                            is_darker == (side == 1) && self::contrast(letters, behind) >= contrast
                        })
                    })
                })
            };
            if works(0.) {
                return Some((layer, 0.));
            }
            if !works(1.) {
                return None;
            }
            // The first number is too weak, and the second one works.
            let (mut weak, mut strong) = (0., 1.);
            for _ in 0..8 {
                let middle = (weak + strong) / 2.;
                match works(middle) {
                    true => strong = middle,
                    false => weak = middle,
                }
            }
            Some((layer, strong))
        })
    }
}

impl Layer {
    /// Returns what the layer makes of a color: as the graphics card, which mixes light, and as
    /// browsers, which mix the sRGB values.
    fn apply(self, color: LinSrgb, strength: f32) -> [LinSrgb; 2] {
        let srgb = |mix: &dyn Fn(f32, f32) -> f32, other: LinSrgb| {
            let mix = |a: f32, b: f32| decode(mix(encode(a), encode(b)));
            LinSrgb::new(
                mix(color.red, other.red),
                mix(color.green, other.green),
                mix(color.blue, other.blue),
            )
        };
        match self {
            Self::Dark(shade) => {
                let factor = dark_factor(shade, strength);
                [color * factor, srgb(&|a, b| a * b, factor)]
            }
            Self::Bright(shade) => {
                let mix = |a: f32, b: f32| a * (1. - strength) + b * strength;
                [
                    color * (1. - strength) + shade * strength,
                    srgb(&mix, shade),
                ]
            }
        }
    }
}

fn encode(value: f32) -> f32 {
    Srgb::from_linear(value.clamp(0., 1.))
}

fn decode(value: f32) -> f32 {
    Srgb::into_linear(value)
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{Image, Look};

    fn font() -> Font {
        let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
        Font::from_bytes(&font[..]).unwrap()
    }

    fn world() -> World {
        World::new(1200., 630., 0)
    }

    /// Makes a photo of 600 by 315 pixels from the brightness of each pixel, from the top left.
    fn photo(paint: impl Fn(u32, u32) -> [u8; 3]) -> Image {
        let mut file = std::io::Cursor::new(vec![]);
        image::RgbImage::from_fn(600, 315, |x, y| image::Rgb(paint(x, y)))
            .write_to(&mut file, image::ImageFormat::Png)
            .unwrap();
        Image::from_bytes(file.into_inner()).unwrap()
    }

    fn noise(x: u32, y: u32) -> u8 {
        (x.wrapping_mul(7919) ^ y.wrapping_mul(104_729)).wrapping_mul(2_654_435_761) as u8
    }

    fn place(image: &Image, options: &PlaceOptions) -> PlacedTitle {
        let photo = image.covering(world().rect());
        let title = photo.title(&world(), &font(), "The quiet hours", options);
        title.unwrap()
    }

    #[test]
    fn contrast_is_that_of_wcag() {
        assert!((contrast(hex(0), hex(0xffffff)) - 21.).abs() < 0.01);
        assert!((contrast(hex(0x767676), hex(0xffffff)) - 4.54).abs() < 0.01);
        assert_eq!(contrast(hex(0x123456), hex(0x123456)), 1.);
    }

    #[test]
    fn titles_go_to_the_calm_part() {
        let center = |image: &Image| {
            let bounds = place(image, &PlaceOptions::new(&world())).title.bounds();
            let middle = bounds.bottom_left + V2::new(bounds.width, bounds.height) / 2.;
            (middle.x > 600., middle.y > 315.)
        };
        // Busy everywhere but in one corner.
        for (right, top) in [(false, false), (true, false), (false, true), (true, true)] {
            let image = photo(|x, y| {
                let is_calm = (x > 200 || !right) && (x < 400 || right) && (y < 130) == top;
                [if is_calm { 90 } else { noise(x, y) }; 3]
            });
            assert_eq!(center(&image), (right, top));
        }
        // The usual place, if all are the same.
        assert_eq!(center(&photo(|_, _| [90; 3])), (false, false));
    }

    #[test]
    fn calm_photos_need_no_shade() {
        let options = PlaceOptions::new(&world());
        let night = place(&photo(|_, _| [20, 25, 40]), &options);
        assert_eq!((night.shade.strength, night.color), (0., options.light));
        let snow = place(&photo(|_, _| [240, 245, 250]), &options);
        assert_eq!((snow.shade.strength, snow.color), (0., options.dark));
    }

    #[test]
    fn authors_can_set_the_place() {
        let image = photo(|x, y| [noise(x, y); 3]);
        for align in [Align::Left, Align::Center, Align::Right] {
            for (vertical, y) in [
                (VerticalAlign::Bottom, 50.4),
                (VerticalAlign::Top, 630. - 50.4),
            ] {
                let options = PlaceOptions {
                    place: Some((align, vertical)),
                    ..PlaceOptions::new(&world())
                };
                let placed = place(&image, &options);
                let bounds = placed.title.bounds();
                let edge = match vertical {
                    VerticalAlign::Bottom => bounds.bottom_left.y,
                    _ => bounds.bottom_left.y + bounds.height,
                };
                assert!((edge - y).abs() < 0.1);
                assert!(placed.shade.strength > 0.3);
            }
        }
    }

    #[test]
    fn unknown_colors_get_enough_shade() {
        let options = PlaceOptions::new(&world());
        let linked = Image::linked("/a.jpg", (1200, 630)).unwrap();
        let placed = place(&linked, &options);
        let white = LinSrgb::new(1., 1., 1.);
        for behind in placed.shade.look.apply(white, placed.shade.strength) {
            assert!(contrast(placed.color, behind) >= 4.5);
        }
        // A look that makes each photo dark needs less.
        let dark = linked.with_look(Look::shade(hex(0), 0.8));
        assert!(place(&dark, &options).shade.strength < placed.shade.strength);

        // Art with a bright color needs a shade, also on a dark photo.
        let night = photo(|_, _| [20, 25, 40]);
        let art = PlaceOptions {
            art: vec![hex(0xffee88)],
            ..options.clone()
        };
        assert!(place(&night, &art).shade.strength > 0.3);
        let wrong = PlaceOptions {
            light: hex(0x808080),
            dark: hex(0x707070),
            contrast: 7.,
            ..options
        };
        let photo = night.covering(world().rect());
        // The most that white letters can have.
        let most = PlaceOptions {
            contrast: 20.5,
            ..PlaceOptions::new(&world())
        };
        let black = self::photo(|_, _| [0; 3]);
        assert_eq!(place(&black, &most).shade.strength, 0.);
        let error = photo.title(&world(), &font(), "a", &wrong).err().unwrap();
        assert!(error.to_string().contains("contrast of 7"));
    }

    #[test]
    fn titles_stay_on_the_photo() {
        let busy = photo(|x, y| [noise(x, y); 3]);
        let half = Rect {
            width: 700.,
            ..world().rect()
        };
        let options = PlaceOptions::new(&world());
        let linked = Image::linked("/a.jpg", (600, 315)).unwrap();
        for image in [busy, linked] {
            let photo = image.stretched(half);
            let title = photo.title(&world(), &font(), "Go", &options).unwrap();
            let bounds = title.title.bounds();
            assert!(bounds.bottom_left.x + bounds.width < 700.);
        }
        // Next to a photo there can be any color, whatever its look is.
        let dark = photo(|_, _| [200; 3]).with_look(Look::shade(hex(0), 0.9));
        let small = Rect {
            width: 60.,
            ..world().rect()
        };
        let title = dark
            .stretched(small)
            .title(&world(), &font(), "Go", &options);
        let title = title.unwrap();
        let white = LinSrgb::new(1., 1., 1.);
        for behind in title.shade.look.apply(white, title.shade.strength) {
            assert!(contrast(title.color, behind) >= 4.5);
        }
    }

    /// Thin dark lines on a bright photo are gone in a small version, but not in a large one.
    #[test]
    fn details_of_large_photos_count() {
        let mut file = std::io::Cursor::new(vec![]);
        image::RgbImage::from_fn(4000, 200, |x, _| {
            image::Rgb([if x % 10 < 2 { 0 } else { 230 }; 3])
        })
        .write_to(&mut file, image::ImageFormat::Png)
        .unwrap();
        let photo = Image::from_bytes(file.into_inner()).unwrap();
        let options = PlaceOptions::new(&world());
        assert!(place(&photo, &options).shade.strength > 0.5);
    }

    #[test]
    fn letters_can_have_medium_colors() {
        let options = PlaceOptions {
            dark: hex(0xe8402f),
            contrast: 3.,
            ..PlaceOptions::new(&world())
        };
        let placed = place(&photo(|_, _| [255; 3]), &options);
        assert_eq!((placed.shade.strength, placed.color), (0., options.dark));
    }

    #[test]
    fn empty_titles_have_no_shade() {
        let photo = photo(|x, y| [noise(x, y); 3]).covering(world().rect());
        let options = PlaceOptions::new(&world());
        let placed = photo.title(&world(), &font(), "", &options).unwrap();
        assert_eq!(placed.shade.strength, 0.);
    }

    #[test]
    fn shades_keep_the_blend_mode() {
        let photo = photo(|x, y| [noise(x, y); 3]);
        let shade = place(&photo, &PlaceOptions::new(&world())).shade;
        let mut canvas = Canvas::new(1.);
        canvas.set_blend_mode(BlendMode::Screen);
        canvas.paint(shade);
        assert_eq!(canvas.blend_mode(), BlendMode::Screen);
    }
}
