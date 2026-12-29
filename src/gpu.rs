//! GPU handle and types.

use crate::{
    Result,
    multisample::MultisampleFns,
    preview::fit,
    raster::{Method, raster_path},
    uniforms::*,
};
use glium::{
    Blend, BlendingFunction, DrawParameters, Frame, IndexBuffer, LinearBlendingFactor, Program,
    Surface, VertexBuffer,
    backend::{
        Context, Facade,
        glutin::{Display, headless::Headless},
    },
    glutin::event_loop::EventLoop,
    implement_vertex,
    index::PrimitiveType,
    texture::{
        MipmapsOption, RawImage2d, UncompressedFloatFormat, texture2d::Texture2d,
        texture2d_multisample::Texture2dMultisample,
    },
    uniforms::{MagnifySamplerFilter, UniformValue, Uniforms},
};
use glutin::dpi::PhysicalSize;
use itertools::Itertools;
use lyon_path::Path;
use palette::LinSrgba;
use rand::random;
use std::rc::Rc;

#[derive(Debug, Copy, Clone)]
pub struct GpuVertex {
    pub vpos: [f32; 2],
    pub vcol: [f32; 4],
}

implement_vertex!(GpuVertex, vpos, vcol);

pub(crate) const TEXTURE_FORMAT: UncompressedFloatFormat = UncompressedFloatFormat::F32F32F32F32;

pub const VERTEX_SHADER: &str = include_str!("shaders/default.vert");
const FRAGMENT_SHADER: &str = include_str!("shaders/default.frag");

#[derive(Default, Clone)]
pub struct UniformBuffer {
    user_uniforms: Option<Rc<dyn OwnedUniforms>>,
    uniforms: Vec<(String, UniformValue<'static>)>,
}

impl UniformBuffer {
    pub fn push(&mut self, name: String, value: UniformValue<'static>) {
        self.uniforms.push((name, value));
    }
}

impl Uniforms for UniformBuffer {
    fn visit_values<'a, F: FnMut(&str, UniformValue<'a>)>(&'a self, mut f: F) {
        if let Some(user_uniforms) = self.user_uniforms.as_ref().map(Rc::as_ref) {
            user_uniforms.visit_owned_values(&mut |name, v| {
                let uniform_value = v.into_uniform_value();
                let uniform_value: UniformValue<'a> = unsafe { std::mem::transmute(uniform_value) };
                f(name, uniform_value)
            });
        }
        for (name, value) in &self.uniforms {
            f(name.as_str(), *value);
        }
    }
}

impl<U> From<U> for UniformBuffer
where
    U: OwnedUniforms + 'static,
{
    fn from(src: U) -> Self {
        UniformBuffer {
            user_uniforms: Some(Rc::new(src)),
            uniforms: vec![],
        }
    }
}

/// A shader which can be used to shade paths. See `ShaderProgram` for construction.
#[derive(Clone)]
pub struct Shader {
    id: u64,
    program: Rc<Program>,
    uniforms: UniformBuffer,
}

/// A rasterable element in a composition.
pub struct Element {
    pub path: Path,
    pub color: LinSrgba,
    pub raster_method: Method,
    pub shader: Shader,
}

pub struct DisplayFacade(Display);

impl Facade for DisplayFacade {
    fn get_context(&self) -> &Rc<Context> {
        self.0.get_context()
    }
}

pub trait FacadeExt: Facade {
    fn get_frame(&self) -> Option<Frame> {
        None
    }

    /// Sets the title of the window, if there is one.
    fn set_title(&self, _title: &str) {}
}

impl FacadeExt for Headless {}

impl FacadeExt for DisplayFacade {
    fn get_frame(&self) -> Option<Frame> {
        Some(self.0.draw())
    }

    fn set_title(&self, title: &str) {
        self.0.gl_window().window().set_title(title);
    }
}

/// The most samples per pixel to paint with. The GPU may support fewer.
const MAX_SAMPLES: u32 = 16;

/// A handle to the GPU for managing buffers and shaders.
#[derive(Clone)]
pub struct Gpu {
    pub(crate) ctx: Rc<dyn FacadeExt>,
    program: Rc<Program>,
    multisample: MultisampleFns,
}

struct GpuCommand<'a, S> {
    pub vertices: VertexBuffer<GpuVertex>,
    pub indices: IndexBuffer<u32>,
    pub target: &'a mut S,
    pub program: &'a Program,
    pub uniforms: &'a UniformBuffer,
}

/// Returns the size of a window that shows all of the picture on this monitor, or `None` if it
/// already fits.
fn shrink_to_monitor(
    picture: (u32, u32),
    monitor: &winit::monitor::MonitorHandle,
) -> Option<(u32, u32)> {
    let size = monitor.size().to_logical::<f64>(monitor.scale_factor());
    // Without a real monitor, X11 reports one with a single pixel.
    if size.width < 100. || size.height < 100. {
        return None;
    }
    // Leave space for the title of the window and the bars of the desktop.
    let space = ((size.width * 0.9) as u32, (size.height * 0.85) as u32);
    (picture.0 > space.0 || picture.1 > space.1).then(|| fit(picture, space))
}

/// Returns how many samples per pixel the preview uses for this size.
fn preview_samples(width: u32, height: u32) -> u32 {
    const BYTES_PER_SAMPLE: u64 = 16;
    let bytes =
        |samples: u32| u64::from(width) * u64::from(height) * u64::from(samples) * BYTES_PER_SAMPLE;
    [8, 4]
        .into_iter()
        .find(|n| bytes(*n) <= 1 << 30)
        .unwrap_or(2)
}

impl Gpu {
    pub(crate) fn new() -> Result<(Self, EventLoop<()>)> {
        let events_loop = EventLoop::new();
        let ctx = glium::glutin::ContextBuilder::new()
            // Painting happens in a texture. Newer Mesa versions have no sRGB format to offer here.
            .with_srgb(false)
            .with_multisampling(0)
            .build_headless(
                &events_loop,
                PhysicalSize {
                    width: 0,
                    height: 0,
                },
            )?;
        let ctx = unsafe { ctx.make_current() }.map_err(|(_, e)| e)?;
        let multisample = MultisampleFns::load(|name| ctx.get_proc_address(name))?;
        let ctx = Rc::new(Headless::new(ctx)?);

        let program = Rc::new(Program::from_source(
            ctx.as_ref(),
            VERTEX_SHADER,
            FRAGMENT_SHADER,
            None,
        )?);

        Ok((
            Gpu {
                program,
                ctx,
                multisample,
            },
            events_loop,
        ))
    }

    /// Opens a window for a picture of this size. It is smaller if the picture does not fit on the
    /// screen.
    pub(crate) fn with_window(width: u32, height: u32) -> Result<(Self, EventLoop<()>)> {
        let events_loop = EventLoop::new();
        let monitor = events_loop
            .primary_monitor()
            .or_else(|| events_loop.available_monitors().next());
        let window_size = monitor
            .and_then(|monitor| shrink_to_monitor((width, height), &monitor))
            .unwrap_or((width, height));
        let wb = winit::window::WindowBuilder::new()
            .with_inner_size(glutin::dpi::LogicalSize {
                width: window_size.0 as f64,
                height: window_size.1 as f64,
            })
            .with_title("accent-paintr");
        let cb = glium::glutin::ContextBuilder::new()
            .with_srgb(false)
            .with_multisampling(8);
        let window = cb.build_windowed(wb, &events_loop)?;
        let window = unsafe { window.make_current() }.map_err(|(_, e)| e)?;
        // The desktop may have opened the window on a smaller monitor.
        if let Some(monitor) = window.window().current_monitor()
            && let Some((width, height)) = shrink_to_monitor(window_size, &monitor)
        {
            window
                .window()
                .set_inner_size(glutin::dpi::LogicalSize::new(width, height));
        }
        let multisample = MultisampleFns::load(|name| window.get_proc_address(name))?;
        let display = glium::Display::from_gl_window(window)?;
        let ctx = Rc::new(DisplayFacade(display));

        let program = Rc::new(Program::from_source(
            ctx.as_ref(),
            VERTEX_SHADER,
            FRAGMENT_SHADER,
            None,
        )?);

        Ok((
            Gpu {
                program,
                ctx,
                multisample,
            },
            events_loop,
        ))
    }

    pub(crate) fn get_frame(&self) -> Option<Frame> {
        self.ctx.get_frame()
    }

    /// Returns the size of the window in pixels.
    pub(crate) fn window_size(&self) -> (u32, u32) {
        self.ctx.get_context().get_framebuffer_dimensions()
    }

    /// Shows the seed in the title of the window, if there is one.
    pub(crate) fn show_seed(&self, seed: u64, paused: bool) {
        let paused = if paused { ", paused" } else { "" };
        self.ctx
            .set_title(&format!("accent-paintr, seed {}{}", seed, paused));
    }

    pub(crate) fn default_shader(&self) -> Shader {
        Shader {
            id: random(),
            program: self.program.clone(),
            uniforms: UniformBuffer::default(),
        }
    }

    pub(crate) fn compile_glsl(&self, source: &str) -> Result<Rc<Program>> {
        Ok(Rc::new(Program::from_source(
            self.ctx.as_ref(),
            VERTEX_SHADER,
            source,
            None,
        )?))
    }

    pub(crate) fn build_shader(
        &self,
        program: Rc<Program>,
        uniforms: impl Into<UniformBuffer>,
    ) -> Shader {
        Shader {
            id: random(),
            program,
            uniforms: uniforms.into(),
        }
    }

    /// Builds a texture for the preview. The window shows 8 samples of each pixel, and large ones get
    /// fewer, so that the texture needs about 1 GB at most.
    pub(crate) fn build_preview_texture(
        &self,
        width: u32,
        height: u32,
    ) -> Result<Texture2dMultisample> {
        self.multisample.build_texture(
            self.ctx.as_ref(),
            width,
            height,
            preview_samples(width, height),
        )
    }

    pub fn build_texture(&self, width: u32, height: u32) -> Result<Texture2dMultisample> {
        self.multisample
            .build_texture(self.ctx.as_ref(), width, height, MAX_SAMPLES)
    }

    fn build_ram_texture(&self, width: u32, height: u32) -> Result<Texture2d> {
        Ok(Texture2d::empty_with_format(
            self.ctx.as_ref(),
            TEXTURE_FORMAT,
            MipmapsOption::NoMipmap,
            width,
            height,
        )?)
    }

    /// Copies a texture to main memory, in linear light and without loss.
    pub fn read_to_ram(&self, texture: &Texture2dMultisample) -> Result<RawImage2d<'_, f32>> {
        let (width, height) = texture.dimensions();
        let target = self.build_ram_texture(width, height)?;
        texture.as_surface().blit_color(
            &glium::Rect {
                bottom: 0,
                left: 0,
                width,
                height,
            },
            &target.as_surface(),
            &glium::BlitTarget {
                bottom: 0,
                left: 0,
                width: width as i32,
                height: height as i32,
            },
            MagnifySamplerFilter::Linear,
        );
        // Safe because the type matches `TEXTURE_FORMAT`. `read` would round to 8 bits.
        Ok(unsafe { target.unchecked_read::<_, (f32, f32, f32, f32)>() })
    }

    pub fn render(
        &self,
        width: u32,
        height: u32,
        elements: &[Element],
        target: &mut impl Surface,
    ) -> Result<()> {
        for (_id, batch) in &elements.iter().chunk_by(|e| e.shader.id) {
            let mut batch = batch.peekable();
            let mut first = if let Some(first) = batch.peek() {
                first.shader.clone()
            } else {
                continue;
            };

            // TODO: reconcile conflicts between user uniforms and the defaults
            first.uniforms.push(
                String::from("_accent_paintr_width"),
                UniformValue::Float(width as f32),
            );
            first.uniforms.push(
                String::from("_accent_paintr_height"),
                UniformValue::Float(height as f32),
            );
            first.uniforms.push(
                String::from("_accent_paintr_height_sign"),
                // Files start with the top row, and the preview turns the picture around.
                UniformValue::Float(1.),
            );

            let (_, cpu_vertices, cpu_indices) = batch
                .try_fold::<_, _, Result<(u32, Vec<GpuVertex>, Vec<u32>)>>(
                    (0, vec![], vec![]),
                    |(idx, mut vertices, mut indices), element| {
                        let (mut new_vertices, new_indices) =
                            raster_path(&element.path, element.raster_method, element.color)?;
                        vertices.append(&mut new_vertices);
                        indices.extend(new_indices.into_iter().map(|i| i + idx));
                        Ok((vertices.len() as u32, vertices, indices))
                    },
                )?;

            let vertices = VertexBuffer::new(self.ctx.as_ref(), cpu_vertices.as_slice())?;
            let indices = IndexBuffer::new(
                self.ctx.as_ref(),
                PrimitiveType::TrianglesList,
                cpu_indices.as_slice(),
            )?;

            self.draw_to_texture(GpuCommand {
                indices,
                vertices,
                target,
                program: first.program.as_ref(),
                uniforms: &first.uniforms,
            })?;
        }

        Ok(())
    }

    fn draw_to_texture<S: Surface>(&self, cmd: GpuCommand<S>) -> Result<()> {
        Ok(cmd.target.draw(
            &cmd.vertices,
            &cmd.indices,
            cmd.program,
            cmd.uniforms,
            &DrawParameters {
                blend: Blend {
                    color: BlendingFunction::Addition {
                        source: LinearBlendingFactor::SourceAlpha,
                        destination: LinearBlendingFactor::OneMinusSourceAlpha,
                    },
                    alpha: BlendingFunction::Addition {
                        source: LinearBlendingFactor::One,
                        destination: LinearBlendingFactor::OneMinusSourceAlpha,
                    },
                    constant_value: (0.0, 0.0, 0.0, 0.0),
                },
                line_width: Some(1.0),
                multisampling: true,
                dithering: false,
                smooth: Some(glium::draw_parameters::Smooth::Nicest),
                ..Default::default()
            },
        )?)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn large_previews_use_fewer_samples() {
        assert_eq!(preview_samples(512, 650), 8);
        assert_eq!(preview_samples(2560, 1440), 8);
        assert_eq!(preview_samples(5120, 2880), 4);
        assert_eq!(preview_samples(7680, 4320), 2);
    }
}
