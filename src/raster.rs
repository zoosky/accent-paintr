//! Path rasterization.

use crate::{
    P2, Result, V2,
    canvas::{LineCorners, LineEnds},
    gpu::GpuVertex,
};
use lyon_path::{Path, PathEvent};
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, LineCap, LineJoin,
    StrokeOptions, StrokeTessellator, StrokeVertex, VertexBuffers,
};
use palette::LinSrgba;
use std::mem::replace;

/// The method by which the rasterizer will rasterize the vector path.
#[derive(Debug, Clone, Copy)]
pub enum Method {
    /// In fill method, the rasterizer will treat all the area inside the path as part of the
    /// raster area. In this method, paths are automatically closed by assuming an edge from the
    /// last to the first vertex.
    Fill(FillRule),
    /// In stroke method, the rasterizer will treat the area immediately adjacent the path within
    /// the given width as part of the rastered area. In this method, paths are left open
    /// and no edge between the last and first vertex is assumed.
    Stroke(Line),
}

/// How a path is stroked.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub width: f32,
    pub ends: LineEnds,
    pub corners: LineCorners,
}

/// The longest pointed corner of a line, in line widths. Corners under about 29 degrees would be
/// longer. They are cut off one line width from the corner, as in lyon_tessellation 0.15.
pub const MITER_LIMIT: f32 = 2.;

pub fn raster_path(
    path: &Path,
    method: Method,
    color: LinSrgba,
) -> Result<(Vec<GpuVertex>, Vec<u32>)> {
    match method {
        Method::Fill(rule) => {
            let ctor = |v: FillVertex| -> P2 { v.position() };
            let mut buffers: VertexBuffers<P2, u32> = VertexBuffers::new();
            let mut buffers_builder = BuffersBuilder::new(&mut buffers, ctor);

            let mut tessellator = FillTessellator::new();
            tessellator
                .tessellate_path(
                    path,
                    &FillOptions::default()
                        .with_fill_rule(rule)
                        .with_tolerance(0.05),
                    &mut buffers_builder,
                )
                .map_err(|e| anyhow::anyhow!("could not fill a path: {:?}", e))?;

            Ok((
                buffers
                    .vertices
                    .into_iter()
                    .map(|v| GpuVertex {
                        vpos: [v.x, v.y],
                        vcol: [
                            color.color.red,
                            color.color.green,
                            color.color.blue,
                            color.alpha,
                        ],
                    })
                    .collect(),
                buffers.indices,
            ))
        }
        Method::Stroke(line) => {
            let ctor = |v: StrokeVertex| -> P2 { v.position() };
            let mut buffers: VertexBuffers<P2, u32> = VertexBuffers::new();
            let mut tessellator = StrokeTessellator::new();
            let mut stroke = |path: &Path, start: LineCap, end: LineCap| {
                let options = StrokeOptions::default()
                    .with_start_cap(start)
                    .with_end_cap(end)
                    .with_line_join(match line.corners {
                        LineCorners::Pointed => LineJoin::MiterClip,
                        LineCorners::Round => LineJoin::Round,
                        LineCorners::Cut => LineJoin::Bevel,
                    })
                    .with_miter_limit(MITER_LIMIT)
                    .with_line_width(line.width.abs())
                    .with_tolerance(0.05);
                let mut builder = BuffersBuilder::new(&mut buffers, ctor);
                tessellator
                    .tessellate_path(path, &options, &mut builder)
                    .map_err(|e| anyhow::anyhow!("could not stroke a path: {:?}", e))
            };

            let end = match line.ends {
                LineEnds::Flat => LineCap::Butt,
                LineEnds::Round => LineCap::Round,
                LineEnds::Square => LineCap::Square,
            };
            // Where a line turns back is a corner, not an end.
            let turn = match line.corners {
                LineCorners::Round => LineCap::Round,
                LineCorners::Pointed | LineCorners::Cut => LineCap::Butt,
            };
            match split_at_reversals(path) {
                Some(parts) => {
                    for part in parts {
                        // The part before has the round cap. Transparent paint would show a second.
                        let start = if part.starts_at_turn {
                            LineCap::Butt
                        } else {
                            end
                        };
                        let end = if part.ends_at_turn { turn } else { end };
                        stroke(&part.path, start, end)?;
                    }
                }
                None => stroke(path, end, end)?,
            }

            Ok((
                buffers
                    .vertices
                    .into_iter()
                    .map(|v| GpuVertex {
                        vpos: [v.x, v.y],
                        vcol: [
                            color.color.red,
                            color.color.green,
                            color.color.blue,
                            color.alpha,
                        ],
                    })
                    .collect(),
                buffers.indices,
            ))
        }
    }
}

/// A part of a path that never turns back on itself.
struct Part {
    path: Path,
    starts_at_turn: bool,
    ends_at_turn: bool,
}

/// Splits a path where it turns back on itself, or returns nothing if it never does.
///
/// lyon_tessellation 1.0 narrows a line to a point there. Two lines that end at this place keep
/// their width.
fn split_at_reversals(path: &Path) -> Option<Vec<Part>> {
    let mut parts = vec![];
    let mut segments = vec![];
    let mut found = false;
    for event in path {
        match event {
            PathEvent::Begin { .. } => segments.clear(),
            PathEvent::End { last, first, close } => {
                if close && last != first {
                    segments.push(PathEvent::Line {
                        from: last,
                        to: first,
                    });
                }
                found |= add_split(&mut parts, first, &mut segments, close);
            }
            segment => segments.push(segment),
        }
    }
    found.then_some(parts)
}

/// Adds the parts of one line, split where it turns back. Returns whether it does.
fn add_split(parts: &mut Vec<Part>, first: P2, segments: &mut [PathEvent], close: bool) -> bool {
    let mut turns = vec![false; segments.len()];
    let known: Vec<_> = (0..segments.len())
        .filter_map(|i| directions(&segments[i]).map(|(start, end)| (i, start, end)))
        .collect();
    for (n, &(i, start, _)) in known.iter().enumerate() {
        let before = match n {
            0 if close => known.last(),
            0 => None,
            _ => known.get(n - 1),
        };
        // lyon uses the same limit.
        turns[i] = before.is_some_and(|(_, _, end)| (*end + start).square_length() < 1e-4);
    }

    let turn = turns.iter().position(|turn| *turn);
    // A closed path has no ends, so start it where it turns back.
    if let (true, Some(turn)) = (close, turn) {
        segments.rotate_left(turn);
        turns.rotate_left(turn);
    }
    let is_open = !close || turn.is_some();
    let mut starts_at_turn = close && turn.is_some();
    let mut builder = Path::builder();
    builder.begin(segments.first().map_or(first, |segment| segment.from()));
    for (i, segment) in segments.iter().enumerate() {
        if turns[i] && i > 0 {
            builder.end(false);
            parts.push(Part {
                path: replace(&mut builder, Path::builder()).build(),
                starts_at_turn,
                ends_at_turn: true,
            });
            starts_at_turn = true;
            builder.begin(segment.from());
        }
        match *segment {
            PathEvent::Line { to, .. } => builder.line_to(to),
            PathEvent::Quadratic { ctrl, to, .. } => builder.quadratic_bezier_to(ctrl, to),
            PathEvent::Cubic {
                ctrl1, ctrl2, to, ..
            } => builder.cubic_bezier_to(ctrl1, ctrl2, to),
            PathEvent::Begin { .. } | PathEvent::End { .. } => continue,
        };
    }
    builder.end(!is_open);
    parts.push(Part {
        path: builder.build(),
        starts_at_turn,
        ends_at_turn: close && turn.is_some(),
    });
    turn.is_some()
}

/// Points that are closer than this are the same. Rounding can put the end of a circle a bit behind
/// its start.
const MERGE_DISTANCE: f32 = 0.01;

/// The directions in which a line or curve starts and ends, or nothing if it has no length.
fn directions(segment: &PathEvent) -> Option<(V2, V2)> {
    let points = match *segment {
        PathEvent::Line { from, to } => vec![from, to],
        PathEvent::Quadratic { from, ctrl, to } => vec![from, ctrl, to],
        PathEvent::Cubic {
            from,
            ctrl1,
            ctrl2,
            to,
        } => vec![from, ctrl1, ctrl2, to],
        PathEvent::Begin { .. } | PathEvent::End { .. } => return None,
    };
    let (from, to) = (points[0], points[points.len() - 1]);
    let is_far = |a: P2, b: P2| (a - b).length() > MERGE_DISTANCE;
    if !points.iter().any(|p| is_far(*p, from)) {
        return None;
    }
    let start = points.iter().find(|p| **p != from)?;
    let end = points.iter().rev().find(|p| **p != to)?;
    Some(((*start - from).normalize(), (to - *end).normalize()))
}

#[cfg(test)]
mod test {
    use super::*;

    /// Strokes a path with a width of 10, and returns the vertices.
    fn stroke(points: &[(f32, f32)], close: bool) -> Vec<P2> {
        stroke_with(points, close, LineEnds::default(), LineCorners::default())
    }

    fn stroke_with(
        points: &[(f32, f32)],
        close: bool,
        ends: LineEnds,
        corners: LineCorners,
    ) -> Vec<P2> {
        let mut path = Path::svg_builder();
        path.move_to(points[0].into());
        for point in &points[1..] {
            path.line_to((*point).into());
        }
        if close {
            path.close();
        }
        let color = LinSrgba::new(1., 1., 1., 1.);
        let line = Line {
            width: 10.,
            ends,
            corners,
        };
        let (vertices, _) = raster_path(&path.build(), Method::Stroke(line), color).unwrap();
        vertices.iter().map(|v| v.vpos.into()).collect()
    }

    fn has(vertices: &[P2], x: f32, y: f32) -> bool {
        let point = P2::new(x, y);
        vertices.iter().any(|v| (*v - point).length() < 0.01)
    }

    #[test]
    fn sharp_corners_are_cut_off() {
        // A corner of 20 degrees at the origin that points to the right.
        let (sin, cos) = 10_f32.to_radians().sin_cos();
        let ends = [(-90. * cos, 90. * sin), (0., 0.), (-90. * cos, -90. * sin)];
        let right = stroke(&ends, false).iter().map(|v| v.x).fold(0., f32::max);
        assert!((right - 10.).abs() < 0.01, "reaches {}", right);
    }

    #[test]
    fn ends_and_corners_can_be_set() {
        let right = |points: &[(f32, f32)], ends, corners| {
            let line = stroke_with(points, false, ends, corners);
            line.iter().map(|v| v.x).fold(f32::MIN, f32::max)
        };
        let is = |a: f32, b: f32| (a - b).abs() < 0.06;
        let line = [(0., 0.), (100., 0.)];
        let dot = [(100., 0.), (100., 0.)];
        // A right angle that points to the right, and a line that turns back.
        let corner = [(90., 10.), (100., 0.), (90., -10.)];
        let turn = [(0., 0.), (100., 0.), (50., 0.)];
        let half = 5. / 2_f32.sqrt();
        for corners in [LineCorners::Pointed, LineCorners::Round, LineCorners::Cut] {
            assert!(is(right(&line, LineEnds::Flat, corners), 100.));
            assert!(is(right(&line, LineEnds::Round, corners), 105.));
            assert!(is(right(&line, LineEnds::Square, corners), 105.));
            assert!(is(right(&dot, LineEnds::Round, corners), 105.));
            assert!(is(right(&dot, LineEnds::Square, corners), 105.));
        }
        for ends in [LineEnds::Flat, LineEnds::Round, LineEnds::Square] {
            let pointed = right(&corner, ends, LineCorners::Pointed);
            assert!(is(pointed, 100. + 2. * half), "{}", pointed);
            assert!(is(right(&corner, ends, LineCorners::Round), 105.));
            assert!(is(right(&corner, ends, LineCorners::Cut), 100. + half));
            assert!(is(right(&turn, ends, LineCorners::Pointed), 100.));
            assert!(is(right(&turn, ends, LineCorners::Round), 105.));
            assert!(is(right(&turn, ends, LineCorners::Cut), 100.));
        }
    }

    /// How often a point is painted.
    fn layers(path: &Path, line: Line, point: P2) -> usize {
        let color = LinSrgba::new(1., 1., 1., 1.);
        let (vertices, indices) = raster_path(path, Method::Stroke(line), color).unwrap();
        let covers = |corners: &[u32]| {
            let corner = |i: usize| P2::from(vertices[corners[i] as usize].vpos);
            let side = |a: P2, b: P2| (b - a).cross(point - a);
            let sides = [
                side(corner(0), corner(1)),
                side(corner(1), corner(2)),
                side(corner(2), corner(0)),
            ];
            sides.iter().all(|s| *s > 0.) || sides.iter().all(|s| *s < 0.)
        };
        indices.chunks(3).filter(|corners| covers(corners)).count()
    }

    #[test]
    fn round_corners_are_painted_once() {
        let line = Line {
            width: 20.,
            ends: LineEnds::Flat,
            corners: LineCorners::Round,
        };
        let mut turn = Path::svg_builder();
        turn.move_to(P2::new(0., 0.));
        turn.line_to(P2::new(100., 0.));
        turn.line_to(P2::new(50., 0.));
        assert_eq!(layers(&turn.build(), line, P2::new(105.1, 2.3)), 1);

        // Its end is a rounding error behind its start.
        let mut circle = Path::svg_builder();
        circle.move_to(P2::new(356., 325.));
        circle.line_to(P2::new(256., 425.));
        circle.line_to(P2::new(156., 325.));
        circle.line_to(P2::new(356., 325.00003));
        circle.close();
        assert!(split_at_reversals(&circle.build()).is_none());
        let mut canvas = Path::svg_builder();
        canvas.move_to(P2::new(356., 325.));
        canvas.arc(
            P2::new(256., 325.),
            V2::new(100., 100.),
            crate::Angle::two_pi(),
            crate::Angle::zero(),
        );
        canvas.close();
        let circle = canvas.build();
        for y in [317.3, 322.3, 327.3, 332.3] {
            assert_eq!(layers(&circle, line, P2::new(357.1, y)), 1, "at {}", y);
        }
    }

    #[test]
    fn the_sign_of_the_width_makes_no_difference() {
        let mut path = Path::svg_builder();
        path.move_to(P2::new(0., 0.));
        path.line_to(P2::new(100., 0.));
        let path = path.build();
        let line = Line {
            width: -20.,
            ends: LineEnds::Round,
            corners: LineCorners::Cut,
        };
        assert_eq!(layers(&path, line, P2::new(105.1, 2.3)), 1);
    }

    #[test]
    fn lines_that_turn_back_keep_their_width() {
        let line = stroke(&[(0., 0.), (100., 0.), (50., 0.)], false);
        assert!(has(&line, 100., 5.) && has(&line, 100., -5.), "{:?}", line);

        // The same as a part of a closed path, which keeps its other corners.
        let closed = [(0., 0.), (100., 0.), (50., 0.), (50., 50.), (0., 50.)];
        let closed = stroke(&closed, true);
        assert!(
            has(&closed, 100., 5.) && has(&closed, 100., -5.),
            "{:?}",
            closed
        );
        assert!(has(&closed, -5., -5.), "{:?}", closed);
        assert!(has(&closed, 55., 55.), "{:?}", closed);
    }
    use std::{sync::mpsc, thread, time::Duration};

    #[test]
    fn thin_shapes_at_print_size_are_filled() {
        // lyon_tessellation 0.15 never returned from this shape. It is a part of an island in
        // gallery_strata with 4000 by 5000 pixels.
        let mut path = Path::svg_builder();
        path.move_to(P2::new(3362.063, 2160.0168));
        path.line_to(P2::new(3358.9663, 2159.7163));
        path.line_to(P2::new(3356.3518, 2160.0352));
        path.line_to(P2::new(3340.7378, 2157.9482));
        path.close();
        let path = path.build();

        let (done, result) = mpsc::channel();
        thread::spawn(move || {
            let color = LinSrgba::new(1., 1., 1., 1.);
            done.send(raster_path(&path, Method::Fill(FillRule::EvenOdd), color).unwrap())
        });
        let (vertices, indices) = result
            .recv_timeout(Duration::from_secs(10))
            .expect("filling the shape ends");
        assert!(vertices.len() >= 4);
        assert!(!indices.is_empty());
    }
}
