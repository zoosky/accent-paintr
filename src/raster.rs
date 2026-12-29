//! Path rasterization.

use crate::{P2, Result, V2, gpu::GpuVertex};
use lyon_path::{Path, PathEvent, path::Builder};
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, FillVertex, LineJoin, StrokeOptions,
    StrokeTessellator, StrokeVertex, VertexBuffers,
};
use palette::LinSrgba;

/// The method by which the rasterizer will rasterize the vector path.
#[derive(Debug, Clone, Copy)]
pub enum Method {
    /// In fill method, the rasterizer will treat all the area inside the path as part of the
    /// raster area. In this method, paths are automatically closed by assuming an edge from the
    /// last to the first vertex.
    Fill,
    /// In stroke method, the rasterizer will treat the area immediately adjacent the path within
    /// the given width as part of the rastered area. In this method, paths are left open
    /// and no edge between the last and first vertex is assumed.
    Stroke(f32),
}

/// The longest pointed corner of a line, in line widths. Corners under about 29 degrees would be
/// longer. They are cut off one line width from the corner, as in lyon_tessellation 0.15.
const MITER_LIMIT: f32 = 2.;

pub fn raster_path(
    path: &Path,
    method: Method,
    color: LinSrgba,
) -> Result<(Vec<GpuVertex>, Vec<u32>)> {
    match method {
        Method::Fill => {
            let ctor = |v: FillVertex| -> P2 { v.position() };
            let mut buffers: VertexBuffers<P2, u32> = VertexBuffers::new();
            let mut buffers_builder = BuffersBuilder::new(&mut buffers, ctor);

            let mut tessellator = FillTessellator::new();
            tessellator
                .tessellate_path(
                    path,
                    &FillOptions::default().with_tolerance(0.05),
                    &mut buffers_builder,
                )
                .map_err(|e| failure::format_err!("could not fill a path: {:?}", e))?;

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
        Method::Stroke(width) => {
            let split = split_at_reversals(path);
            let ctor = |v: StrokeVertex| -> P2 { v.position() };
            let mut buffers: VertexBuffers<P2, u32> = VertexBuffers::new();
            let mut buffers_builder = BuffersBuilder::new(&mut buffers, ctor);

            let mut tessellator = StrokeTessellator::new();
            tessellator
                .tessellate_path(
                    split.as_ref().unwrap_or(path),
                    &StrokeOptions::default()
                        .with_line_join(LineJoin::MiterClip)
                        .with_miter_limit(MITER_LIMIT)
                        .with_line_width(width)
                        .with_tolerance(0.05),
                    &mut buffers_builder,
                )
                .map_err(|e| failure::format_err!("could not stroke a path: {:?}", e))?;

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

/// Splits a path where it turns back on itself, or returns nothing if it never does.
///
/// lyon_tessellation 1.0 narrows a line to a point there. Two lines that end at this place keep
/// their width.
fn split_at_reversals(path: &Path) -> Option<Path> {
    let mut builder = Path::builder();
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
                found |= add_split(&mut builder, first, &mut segments, close);
            }
            segment => segments.push(segment),
        }
    }
    found.then(|| builder.build())
}

/// Adds a part of a path, split where it turns back. Returns whether it does.
fn add_split(builder: &mut Builder, first: P2, segments: &mut [PathEvent], close: bool) -> bool {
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
    builder.begin(segments.first().map_or(first, |segment| segment.from()));
    for (i, segment) in segments.iter().enumerate() {
        if turns[i] && i > 0 {
            builder.end(false);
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
    builder.end(close && turn.is_none());
    turn.is_some()
}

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
    let start = points.iter().find(|p| **p != from)?;
    let end = points.iter().rev().find(|p| **p != to)?;
    Some(((*start - from).normalize(), (to - *end).normalize()))
}

#[cfg(test)]
mod test {
    use super::*;

    /// Strokes a path with a width of 10, and returns the vertices.
    fn stroke(points: &[(f32, f32)], close: bool) -> Vec<P2> {
        let mut path = Path::svg_builder();
        path.move_to(points[0].into());
        for point in &points[1..] {
            path.line_to((*point).into());
        }
        if close {
            path.close();
        }
        let color = LinSrgba::new(1., 1., 1., 1.);
        let (vertices, _) = raster_path(&path.build(), Method::Stroke(10.), color).unwrap();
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
            done.send(raster_path(&path, Method::Fill, color).unwrap())
        });
        let (vertices, indices) = result
            .recv_timeout(Duration::from_secs(10))
            .expect("filling the shape ends");
        assert!(vertices.len() >= 4);
        assert!(!indices.is_empty());
    }
}
