//! Path rasterization.

use crate::{P2, Result, gpu::GpuVertex};
use lyon_path::Path;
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
            let ctor = |v: StrokeVertex| -> P2 { v.position() };
            let mut buffers: VertexBuffers<P2, u32> = VertexBuffers::new();
            let mut buffers_builder = BuffersBuilder::new(&mut buffers, ctor);

            let mut tessellator = StrokeTessellator::new();
            tessellator
                .tessellate_path(
                    path,
                    &StrokeOptions::default()
                        .with_line_join(LineJoin::MiterClip)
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

#[cfg(test)]
mod test {
    use super::*;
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
