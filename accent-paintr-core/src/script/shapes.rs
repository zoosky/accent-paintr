//! What a script paints.

use crate::{
    Canvas, Filled, FlatIterPath, Joined, LineCorners, LineEnds, P2, Paint, PlacedImage, V2, World,
};
use lyon_path::{Path, PathEvent};
use palette::{LinSrgb, Srgb};

/// A color with its opacity, as web pages write it.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Color {
    pub srgb: [u8; 3],
    pub alpha: f32,
}

impl Color {
    pub fn light(self) -> LinSrgb {
        let [red, green, blue] = self.srgb;
        Srgb::new(red, green, blue).into_linear()
    }
}

/// A shape in the units of the picture. As everywhere in this crate, y goes up, but not in the script.
pub enum Shape {
    /// A color for the whole picture.
    Ground(Color),
    Photo(PlacedImage),
    Fill(Vec<P2>, Color),
    Line(Vec<P2>, f32, Color),
    /// A line without corners through the points.
    Curve(Vec<P2>, f32, Color),
    Circle(P2, f32, Color),
}

impl Shape {
    pub fn paint(&self, world: &World, canvas: &mut Canvas) {
        let mut set = |color: &Color| canvas.set_color_alpha(color.light(), color.alpha);
        match self {
            Shape::Ground(color) => {
                set(color);
                canvas.paint(Filled(*world));
            }
            Shape::Photo(photo) => {
                canvas.set_image(photo);
                canvas.paint(Filled(*world));
            }
            Shape::Fill(points, color) => {
                set(color);
                let path = FlatIterPath::new(points.iter().copied(), true);
                canvas.paint(Filled(Joined(path)));
            }
            Shape::Line(points, width, color) => {
                set(color);
                stroke(
                    FlatIterPath::new(points.iter().copied(), false),
                    *width,
                    canvas,
                );
            }
            Shape::Curve(points, width, color) => {
                set(color);
                stroke(smooth(points).iter(), *width, canvas);
            }
            Shape::Circle(center, radius, color) => {
                set(color);
                canvas.paint(Filled(circle(*center, *radius).iter()));
            }
        }
    }
}

fn stroke(line: impl Iterator<Item = PathEvent> + Clone, width: f32, canvas: &mut Canvas) {
    line.paint(canvas);
    canvas.set_stroke_width(width);
    // Without points at sharp corners, which could reach into the title.
    canvas.set_line_ends(LineEnds::Round);
    canvas.set_line_corners(LineCorners::Round);
    canvas.stroke();
}

/// Returns a circle from four curves. It needs no `sin`, which is not the same on all systems.
fn circle(center: P2, radius: f32) -> Path {
    const BEND: f32 = 0.552_284_8;
    let point = |x: f32, y: f32| center + V2::new(x, y) * radius;
    let mut path = Path::builder();
    path.begin(point(1., 0.));
    let (mut x, mut y) = (1., 0.);
    for _ in 0..4 {
        // A quarter further.
        let (next_x, next_y): (f32, f32) = (-y, x);
        path.cubic_bezier_to(
            point(x + next_x * BEND, y + next_y * BEND),
            point(next_x + x * BEND, next_y + y * BEND),
            point(next_x, next_y),
        );
        (x, y) = (next_x, next_y);
    }
    path.close();
    path.build()
}

/// Returns the two points that bend a curve from `line[i]` to the next point.
fn controls(line: &[P2], i: usize) -> [P2; 2] {
    let (from, to) = (line[i], line[i + 1]);
    let before = line[i.saturating_sub(1)];
    let after = line[(i + 2).min(line.len() - 1)];
    [from + (to - before) / 6., to - (after - from) / 6.]
}

/// Returns a line without corners through all points.
fn smooth(points: &[P2]) -> Path {
    let mut path = Path::builder();
    path.begin(points[0]);
    for i in 0..points.len() - 1 {
        let [a, b] = controls(points, i);
        path.cubic_bezier_to(a, b, points[i + 1]);
    }
    path.end(false);
    path.build()
}

/// Returns the same line as short straight parts, and how far it can be from them.
pub fn flat(points: &[P2]) -> (Vec<P2>, f32) {
    /// The distance that is small enough, in units of the picture.
    const NEAR: f32 = 0.1;
    const MOST: f32 = 64.;
    let mut line = vec![points[0]];
    let mut distance = 0_f32;
    for i in 0..points.len() - 1 {
        let (from, to) = (points[i].to_vector(), points[i + 1].to_vector());
        let [a, b] = controls(points, i).map(|point| point.to_vector());
        // A curve is never further from n equal parts than its largest second derivative / (8 n²).
        let bend = (from - a * 2. + b).length().max((a - b * 2. + to).length()) * 0.75;
        let parts = (bend / NEAR).sqrt().ceil().clamp(1., MOST);
        distance = distance.max(bend / (parts * parts));
        for part in 1..=parts as usize {
            let t = part as f32 / parts;
            let u = 1. - t;
            let place =
                from * (u * u * u) + a * (3. * u * u * t) + b * (3. * u * t * t) + to * (t * t * t);
            line.push(place.to_point());
        }
    }
    (line, distance)
}
