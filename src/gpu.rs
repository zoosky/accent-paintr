//! GPU handle and types.

use crate::{
    Result,
    glsl::{self, Fragment},
    gradient::Gradient,
    picture::PlacedImage,
    raster::{Method, raster_path},
    uniforms::*,
    window::PreviewWindow,
};
use anyhow::{anyhow, bail};
use bytemuck::{Pod, Zeroable};
use itertools::Itertools;
use lyon_path::Path;
use palette::LinSrgba;
use rand::random;
use std::{collections::HashMap, rc::Rc};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, BlendComponent, BlendFactor,
    BlendOperation, BlendState, Buffer, BufferBindingType, BufferDescriptor, BufferUsages, Color,
    ColorTargetState, ColorWrites, Device, DeviceDescriptor, ErrorFilter, Extent3d, Features,
    FilterMode, FragmentState, IndexFormat, Instance, InstanceDescriptor, LoadOp, MapMode,
    MipmapFilterMode, MultisampleState, Operations, Origin3d, PipelineLayout,
    PipelineLayoutDescriptor, PollType, Queue, RenderPassColorAttachment, RenderPassDescriptor,
    RenderPipeline, RenderPipelineDescriptor, RequestAdapterOptions, SamplerBindingType,
    SamplerDescriptor, ShaderModule, ShaderModuleDescriptor, ShaderSource, ShaderStages, StoreOp,
    Surface, TexelCopyBufferInfo, TexelCopyBufferLayout, TexelCopyTextureInfo, Texture,
    TextureAspect, TextureDescriptor, TextureDimension, TextureFormat, TextureFormatFeatureFlags,
    TextureSampleType, TextureUsages, TextureView, TextureViewDimension, VertexBufferLayout,
    VertexState, VertexStepMode,
    naga::ShaderStage,
    util::{BufferInitDescriptor, DeviceExt},
};

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct GpuVertex {
    pub vpos: [f32; 2],
    pub vcol: [f32; 4],
}

const FRAGMENT_SHADER: &str = include_str!("shaders/default.frag");
/// The values that `image.wgsl` needs. They are encoded like those of other shaders.
const IMAGE_VALUES: &str = "uniform vec2 corner; uniform vec2 size; out vec4 frag;
    void main() { frag = vec4(corner, size); }";
const GRADIENT_SHADER: &str = include_str!("shaders/gradient.frag");

/// The samples per pixel that the graphics card paints at once. All cards have 4, but not all have
/// more. `average.wgsl` has the same number.
const SAMPLES: u32 = 4;

/// Memory for reading a picture. Large ones are read in parts.
const READ_BYTES: u64 = 1 << 28;

/// A compiled fragment shader.
pub struct Program {
    pipeline: RenderPipeline,
    fragment: Fragment,
}

/// A shader which can be used to shade paths. See `ShaderProgram` for construction.
#[derive(Clone)]
pub struct Shader {
    id: u64,
    program: Rc<Program>,
    uniforms: Rc<HashMap<String, UniformValue>>,
    /// The image, if the program needs one.
    image: Option<BindGroup>,
}

/// A rasterable element in a composition.
pub struct Element {
    pub path: Path,
    pub color: LinSrgba,
    pub raster_method: Method,
    pub shader: Shader,
    pub brush: Brush,
}

/// What an element is painted with. The shader has the values for it.
#[derive(Clone)]
pub enum Brush {
    /// The color, or a custom shader.
    Color,
    Gradient(Rc<Gradient>),
    Image(PlacedImage),
}

impl Shader {
    /// Returns the same shader with other values.
    pub(crate) fn with_values(&self, values: HashMap<String, UniformValue>) -> Self {
        Self {
            id: random(),
            program: self.program.clone(),
            uniforms: Rc::new(values),
            image: self.image.clone(),
        }
    }
}

/// How often a picture is painted, each time shifted by less than a pixel. The mean has smoother
/// edges than the graphics card can paint at once.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Passes(&'static [[f32; 2]]);

impl Passes {
    const ONE: Self = Self(&[[0., 0.]]);

    /// For the preview, with 8 samples per pixel.
    ///
    /// The shifts are in pixels. Together with the places of the 4 samples, which are the same on all
    /// graphics cards, all samples are in different rows and columns. That makes the most steps
    /// where a line is almost horizontal or vertical. All samples stay inside of their pixel, or
    /// else shapes that end between two pixels would be blurred.
    pub const PREVIEW: Self = Self(&[[-1. / 16., -1. / 16.], [1. / 16., 1. / 16.]]);

    /// For files, with 16 samples per pixel.
    pub const FILE: Self = Self(&[
        [-1.5 / 16., -0.5 / 16.],
        [-0.5 / 16., 1.5 / 16.],
        [0.5 / 16., -1.5 / 16.],
        [1.5 / 16., 0.5 / 16.],
    ]);

    fn fewer(self) -> Option<Self> {
        match self {
            Self::FILE => Some(Self::PREVIEW),
            Self::PREVIEW => Some(Self::ONE),
            _ => None,
        }
    }

    /// Returns fewer passes if they need too much memory. That is only so if the paint is kept,
    /// because each pass has its own texture then.
    fn limit(self, width: u32, height: u32, keep_paint: bool) -> Self {
        const BYTES_PER_SAMPLE: u64 = 16;
        let pixels = u64::from(width) * u64::from(height);
        let bytes =
            |passes: Self| pixels * passes.0.len() as u64 * u64::from(SAMPLES) * BYTES_PER_SAMPLE;
        if !keep_paint {
            return self;
        }
        std::iter::successors(Some(self), |passes| passes.fewer())
            .find(|passes| bytes(*passes) <= 4 << 30)
            .unwrap_or(Self::ONE)
    }
}

/// A texture that is painted on.
pub struct Sheet {
    width: u32,
    height: u32,
    passes: Passes,
    /// What the passes are painted on. If the paint is kept, each has its own, or else they share
    /// one.
    layers: Vec<Layer>,
    /// The mean of the passes.
    picture: Texture,
}

struct Layer {
    view: TextureView,
    /// For the calculation of the mean.
    group: BindGroup,
}

impl Sheet {
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn picture(&self) -> TextureView {
        self.picture.create_view(&Default::default())
    }
}

/// A handle to the GPU for managing buffers and shaders.
#[derive(Clone)]
pub struct Gpu {
    device: Device,
    queue: Queue,
    format: TextureFormat,
    /// For a single uniform buffer.
    uniform_layout: BindGroupLayout,
    paint_layout: PipelineLayout,
    vertex_shader: ShaderModule,
    average_layout: BindGroupLayout,
    average: RenderPipeline,
    program: Option<Rc<Program>>,
    gradient: Option<Rc<Program>>,
    image_layout: BindGroupLayout,
    image: Option<Rc<Program>>,
}

/// Triangles with the same shader.
struct Batch {
    program: Rc<Program>,
    uniforms: BindGroup,
    image: Option<BindGroup>,
    vertices: Buffer,
    indices: Buffer,
    count: u32,
}

/// Waits for a result. There is no window or network behind it, so it does not take long.
fn wait<T>(future: impl Future<Output = T>) -> T {
    pollster::block_on(future)
}

pub fn uniform_entry(binding: u32, visibility: ShaderStages) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visibility,
        ty: BindingType::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

pub fn texture_entry(binding: u32, multisampled: bool) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visibility: ShaderStages::FRAGMENT,
        ty: BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable: false },
            view_dimension: TextureViewDimension::D2,
            multisampled,
        },
        count: None,
    }
}

/// Replaces what is there with this color, or keeps it.
fn attachment(view: &TextureView, clear: Option<Color>) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load: clear.map_or(LoadOp::Load, LoadOp::Clear),
            store: StoreOp::Store,
        },
    })
}

impl Gpu {
    /// Without a window. This does not need a screen.
    pub(crate) fn new() -> Result<Self> {
        let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
        Ok(Self::with_instance(&instance, None)?.0)
    }

    /// Opens a window for a picture of this size. It is smaller if the picture does not fit on the
    /// screen.
    pub(crate) fn with_window(width: u32, height: u32) -> Result<(Self, PreviewWindow)> {
        PreviewWindow::open(width, height)
    }

    /// Connects to the graphics card, to the one that can show the surface if there is one.
    pub(crate) fn with_instance(
        instance: &Instance,
        surface: Option<&Surface>,
    ) -> Result<(Self, wgpu::Adapter)> {
        let adapter = wait(instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: surface,
            ..Default::default()
        }))
        .map_err(|e| {
            anyhow!(
                "found no graphics card that works. On Linux, the Vulkan driver may be missing: {}",
                e
            )
        })?;

        let optional =
            Features::FLOAT32_BLENDABLE | Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
        let features = adapter.features() & optional;
        let flags = adapter
            .get_texture_format_features(TextureFormat::Rgba32Float)
            .flags;
        let format = if features == optional
            && flags.contains(TextureFormatFeatureFlags::BLENDABLE)
            && flags.sample_count_supported(SAMPLES)
        {
            TextureFormat::Rgba32Float
        } else {
            // All cards can paint on this one.
            TextureFormat::Rgba16Float
        };

        let (device, queue) = wait(adapter.request_device(&DeviceDescriptor {
            required_features: features,
            // The defaults allow only small pictures.
            required_limits: adapter.limits(),
            ..Default::default()
        }))?;

        let vertex_shader = device.create_shader_module(wgpu::include_wgsl!("shaders/paint.wgsl"));
        let average_shader =
            device.create_shader_module(wgpu::include_wgsl!("shaders/average.wgsl"));
        let uniform_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("uniforms"),
            entries: &[uniform_entry(0, ShaderStages::VERTEX_FRAGMENT)],
        });
        let average_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("samples"),
            entries: &[texture_entry(0, true)],
        });
        let image_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("image"),
            entries: &[
                BindGroupLayoutEntry {
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    ..texture_entry(0, false)
                },
                BindGroupLayoutEntry {
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    ..texture_entry(1, false)
                },
                BindGroupLayoutEntry {
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    ..texture_entry(2, false)
                },
            ],
        });
        let paint_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("paint"),
            bind_group_layouts: &[Some(&uniform_layout), Some(&uniform_layout)],
            immediate_size: 0,
        });
        // Adds a part of each pass.
        let add = BlendComponent {
            src_factor: BlendFactor::Constant,
            dst_factor: BlendFactor::One,
            operation: BlendOperation::Add,
        };
        let average = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("average"),
            layout: Some(&device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("average"),
                bind_group_layouts: &[Some(&average_layout)],
                immediate_size: 0,
            })),
            vertex: VertexState {
                module: &average_shader,
                entry_point: Some("corner"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &average_shader,
                entry_point: Some("mean"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState {
                        color: add,
                        alpha: add,
                    }),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let mut gpu = Gpu {
            device,
            queue,
            format,
            uniform_layout,
            paint_layout,
            vertex_shader,
            average_layout,
            average,
            program: None,
            gradient: None,
            image_layout,
            image: None,
        };
        gpu.program = Some(gpu.compile_glsl(FRAGMENT_SHADER)?);
        gpu.gradient = Some(gpu.compile_glsl(GRADIENT_SHADER)?);
        gpu.image = Some(gpu.compile_image_shader()?);
        Ok((gpu, adapter))
    }

    /// Returns the largest width and height of a picture in pixels.
    pub(crate) fn largest_side(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d
    }

    /// Whether the graphics card can paint with 32 bits per channel, and not only 16.
    pub(crate) fn is_precise(&self) -> bool {
        self.format == TextureFormat::Rgba32Float
    }

    pub(crate) fn device(&self) -> &Device {
        &self.device
    }

    pub(crate) fn queue(&self) -> &Queue {
        &self.queue
    }

    /// Returns the errors of the graphics library, which would end the program otherwise.
    pub(crate) fn check<T>(&self, f: impl FnOnce() -> T) -> Result<T> {
        let memory = self.device.push_error_scope(ErrorFilter::OutOfMemory);
        let internal = self.device.push_error_scope(ErrorFilter::Internal);
        let validation = self.device.push_error_scope(ErrorFilter::Validation);
        let result = f();
        let errors = [
            wait(validation.pop()),
            wait(internal.pop()),
            wait(memory.pop()),
        ];
        match errors.into_iter().flatten().next() {
            Some(wgpu::Error::OutOfMemory { .. }) => {
                bail!(
                    "the graphics card does not have enough memory for this picture. Use a smaller \
                     --scale or --dpi"
                )
            }
            Some(error) => bail!("{}", error),
            None => Ok(result),
        }
    }

    pub(crate) fn uniform_group(&self, content: &[u8]) -> BindGroup {
        let buffer = self.device.create_buffer_init(&BufferInitDescriptor {
            label: Some("uniforms"),
            contents: content,
            usage: BufferUsages::UNIFORM,
        });
        self.device.create_bind_group(&BindGroupDescriptor {
            label: Some("uniforms"),
            layout: &self.uniform_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        })
    }

    /// Whether a shader is the one that paints with the plain color.
    pub(crate) fn is_default(&self, shader: &Shader) -> bool {
        self.program
            .as_ref()
            .is_some_and(|program| Rc::ptr_eq(program, &shader.program))
    }

    /// Returns the shader for gradients, which still needs its values.
    pub(crate) fn gradient_shader(&self) -> Shader {
        Shader {
            id: random(),
            program: self.gradient.clone().expect("it is set in the constructor"),
            uniforms: Default::default(),
            image: None,
        }
    }

    pub(crate) fn default_shader(&self) -> Shader {
        Shader {
            id: random(),
            program: self.program.clone().expect("it is set in the constructor"),
            uniforms: Default::default(),
            image: None,
        }
    }

    pub(crate) fn compile_glsl(&self, source: &str) -> Result<Rc<Program>> {
        let fragment = Fragment::new(source)?;
        // The graphics library does not say what is wrong with a shader.
        glsl::check(&fragment.glsl)?;
        let pipeline = self.check(|| {
            let shader = self.device.create_shader_module(ShaderModuleDescriptor {
                label: Some("shader"),
                source: ShaderSource::Glsl {
                    shader: fragment.glsl.as_str().into(),
                    stage: ShaderStage::Fragment,
                    defines: &[],
                },
            });
            self.build_pipeline(&shader, &self.paint_layout)
        })?;
        Ok(Rc::new(Program { pipeline, fragment }))
    }

    fn build_pipeline(&self, shader: &ShaderModule, layout: &PipelineLayout) -> RenderPipeline {
        self.device
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: Some("paint"),
                layout: Some(layout),
                vertex: VertexState {
                    module: &self.vertex_shader,
                    entry_point: Some("main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(VertexBufferLayout {
                        array_stride: size_of::<GpuVertex>() as u64,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4],
                    })],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: MultisampleState {
                    count: SAMPLES,
                    ..Default::default()
                },
                fragment: Some(FragmentState {
                    module: shader,
                    entry_point: Some("main"),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: self.format,
                        blend: Some(BlendState::ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
    }

    fn compile_image_shader(&self) -> Result<Rc<Program>> {
        let fragment = Fragment::new(IMAGE_VALUES)?;
        let pipeline = self.check(|| {
            let shader = self
                .device
                .create_shader_module(wgpu::include_wgsl!("shaders/image.wgsl"));
            let layout = self
                .device
                .create_pipeline_layout(&PipelineLayoutDescriptor {
                    label: Some("image"),
                    bind_group_layouts: &[
                        Some(&self.uniform_layout),
                        Some(&self.uniform_layout),
                        Some(&self.image_layout),
                    ],
                    immediate_size: 0,
                });
            self.build_pipeline(&shader, &layout)
        })?;
        Ok(Rc::new(Program { pipeline, fragment }))
    }

    /// Returns a shader for an image, which still needs the values for its place. The versions of
    /// the image have half the size each.
    pub(crate) fn build_image(
        &self,
        size: (u32, u32),
        versions: &[Vec<[half::f16; 4]>],
    ) -> Result<Shader> {
        let size = Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        };
        let image = self.check(|| {
            let texture = self.device.create_texture(&TextureDescriptor {
                label: Some("image"),
                size,
                mip_level_count: versions.len() as u32,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba16Float,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            for (level, pixels) in (0..).zip(versions) {
                let size = size.mip_level_size(level, TextureDimension::D2);
                self.queue.write_texture(
                    TexelCopyTextureInfo {
                        texture: &texture,
                        mip_level: level,
                        origin: Origin3d::ZERO,
                        aspect: TextureAspect::All,
                    },
                    bytemuck::cast_slice(pixels),
                    TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(size.width * 8),
                        rows_per_image: None,
                    },
                    size,
                );
            }
            let sampler = |anisotropy_clamp| {
                self.device.create_sampler(&SamplerDescriptor {
                    label: Some("image"),
                    mag_filter: FilterMode::Linear,
                    min_filter: FilterMode::Linear,
                    mipmap_filter: MipmapFilterMode::Linear,
                    anisotropy_clamp,
                    ..Default::default()
                })
            };
            self.device.create_bind_group(&BindGroupDescriptor {
                label: Some("image"),
                layout: &self.image_layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: BindingResource::TextureView(
                            &texture.create_view(&Default::default()),
                        ),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: BindingResource::Sampler(&sampler(1)),
                    },
                    // For images that shrink more in one direction than in the other.
                    BindGroupEntry {
                        binding: 2,
                        resource: BindingResource::Sampler(&sampler(16)),
                    },
                ],
            })
        })?;
        Ok(Shader {
            id: random(),
            program: self.image.clone().expect("it is set in the constructor"),
            uniforms: Default::default(),
            image: Some(image),
        })
    }

    pub(crate) fn build_shader(
        &self,
        program: Rc<Program>,
        uniforms: &dyn OwnedUniforms,
    ) -> Result<Shader> {
        let mut values = HashMap::new();
        uniforms.visit_owned_values(&mut |name, value| {
            values.insert(name.to_string(), value.into_uniform_value());
        });
        // Wrong values are errors here, and not only when painting.
        program.fragment.encode(&values)?;
        Ok(Shader {
            id: random(),
            program,
            uniforms: Rc::new(values),
            image: None,
        })
    }

    /// Builds an empty texture to paint on. With `keep_paint`, frames can be painted on top of each
    /// other.
    pub(crate) fn build_sheet(
        &self,
        width: u32,
        height: u32,
        passes: Passes,
        keep_paint: bool,
    ) -> Result<Sheet> {
        let passes = passes.limit(width, height, keep_paint);
        let sheet = self.try_build_sheet(width, height, passes, keep_paint);
        match passes.fewer() {
            // Without kept paint, the passes share their memory.
            Some(fewer) if keep_paint && sheet.is_err() => {
                self.build_sheet(width, height, fewer, keep_paint)
            }
            _ => sheet,
        }
    }

    fn try_build_sheet(
        &self,
        width: u32,
        height: u32,
        passes: Passes,
        keep_paint: bool,
    ) -> Result<Sheet> {
        let limit = self.largest_side();
        if width == 0 || height == 0 {
            bail!(
                "the picture has no pixels, because its size is {}x{}",
                width,
                height
            );
        }
        if width > limit || height > limit {
            bail!(
                "the picture has {}x{} pixels, but this graphics card can only paint {}x{}",
                width,
                height,
                limit,
                limit
            );
        }
        let texture = |samples, usage| {
            self.device.create_texture(&TextureDescriptor {
                label: Some("sheet"),
                size: Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: samples,
                dimension: TextureDimension::D2,
                format: self.format,
                usage: usage | TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        self.check(|| {
            let layers = (0..if keep_paint { passes.0.len() } else { 1 })
                .map(|_| {
                    let view =
                        texture(SAMPLES, TextureUsages::empty()).create_view(&Default::default());
                    let group = self.device.create_bind_group(&BindGroupDescriptor {
                        label: Some("samples"),
                        layout: &self.average_layout,
                        entries: &[BindGroupEntry {
                            binding: 0,
                            resource: BindingResource::TextureView(&view),
                        }],
                    });
                    Layer { view, group }
                })
                .collect();
            Sheet {
                width,
                height,
                passes,
                layers,
                picture: texture(1, TextureUsages::COPY_SRC),
            }
        })
    }

    /// Paints on a sheet, on top of what is there, or on an empty one with `clear`. The sheet may
    /// have another size than the output.
    pub(crate) fn paint(
        &self,
        output: (u32, u32),
        elements: &[Element],
        sheet: &Sheet,
        clear: bool,
    ) -> Result<()> {
        let output = [output.0 as f32, output.1 as f32];
        let batches: Vec<_> = elements
            .iter()
            .chunk_by(|e| e.shader.id)
            .into_iter()
            .map(|(_, elements)| self.build_batch(output, elements))
            .collect::<Result<_>>()?;

        let passes = sheet.passes.0;
        let part = 1. / passes.len() as f64;
        for (i, [x, y]) in passes.iter().enumerate() {
            let shift = [2. * x / sheet.width as f32, 2. * y / sheet.height as f32];
            let layer = sheet.layers.get(i).unwrap_or(&sheet.layers[0]);
            self.check(|| {
                let view = self.uniform_group(bytemuck::bytes_of(&[output, shift]));
                let mut encoder = self.device.create_command_encoder(&Default::default());

                let transparent = clear.then_some(Color::TRANSPARENT);
                let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                    label: Some("paint"),
                    color_attachments: &[attachment(&layer.view, transparent)],
                    ..Default::default()
                });
                pass.set_bind_group(0, &view, &[]);
                for batch in batches.iter().flatten() {
                    pass.set_pipeline(&batch.program.pipeline);
                    pass.set_bind_group(1, &batch.uniforms, &[]);
                    if let Some(image) = &batch.image {
                        pass.set_bind_group(2, image, &[]);
                    }
                    pass.set_vertex_buffer(0, batch.vertices.slice(..));
                    pass.set_index_buffer(batch.indices.slice(..), IndexFormat::Uint32);
                    pass.draw_indexed(0..batch.count, 0, 0..1);
                }
                drop(pass);

                let first = (i == 0).then_some(Color::TRANSPARENT);
                let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                    label: Some("average"),
                    color_attachments: &[attachment(&sheet.picture(), first)],
                    ..Default::default()
                });
                pass.set_pipeline(&self.average);
                pass.set_bind_group(0, &layer.group, &[]);
                pass.set_blend_constant(Color {
                    r: part,
                    g: part,
                    b: part,
                    a: part,
                });
                pass.draw(0..3, 0..1);
                drop(pass);

                self.queue.submit([encoder.finish()]);
            })?;
        }
        Ok(())
    }

    /// Returns nothing if there is nothing to paint.
    fn build_batch<'a>(
        &self,
        output: [f32; 2],
        elements: impl Iterator<Item = &'a Element>,
    ) -> Result<Option<Batch>> {
        let mut shader = None;
        let mut vertices: Vec<GpuVertex> = vec![];
        let mut indices: Vec<u32> = vec![];
        for element in elements {
            shader.get_or_insert(&element.shader);
            let start = vertices.len() as u32;
            let (new_vertices, new_indices) =
                raster_path(&element.path, element.raster_method, element.color)?;
            vertices.extend(new_vertices);
            indices.extend(new_indices.into_iter().map(|i| i + start));
        }
        let Some(shader) = shader.filter(|_| !indices.is_empty()) else {
            return Ok(None);
        };

        // TODO: reconcile conflicts between user uniforms and the defaults
        let mut values = shader.uniforms.as_ref().clone();
        for (name, value) in [
            ("width", output[0]),
            ("height", output[1]),
            ("height_sign", 1.),
        ] {
            values.insert(
                format!("_accent_paintr_{}", name),
                value.into_uniform_value(),
            );
        }
        let uniforms = shader.program.fragment.encode(&values)?;
        let (vertices, count) = (bytemuck::cast_slice(&vertices), indices.len() as u32);
        let indices = bytemuck::cast_slice(&indices);
        let limit = self.device.limits().max_buffer_size;
        if vertices.len().max(indices.len()) as u64 > limit {
            bail!(
                "the painting has more shapes in a row with the same shader than the graphics card can paint at once"
            );
        }
        self.check(|| {
            // `create_buffer_init` would panic without enough memory.
            let buffer = |contents: &[u8], usage| {
                let buffer = self.device.create_buffer(&BufferDescriptor {
                    label: Some("triangles"),
                    size: contents.len() as u64,
                    usage: usage | BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                self.queue.write_buffer(&buffer, 0, contents);
                buffer
            };
            Some(Batch {
                program: shader.program.clone(),
                uniforms: self.uniform_group(&uniforms),
                image: shader.image.clone(),
                vertices: buffer(vertices, BufferUsages::VERTEX),
                indices: buffer(indices, BufferUsages::INDEX),
                count,
            })
        })
    }

    /// Reads a picture in linear light, from the top left, and gives it to the function in parts.
    pub(crate) fn read(&self, sheet: &Sheet, mut f: impl FnMut(&[[f32; 4]])) -> Result<()> {
        let texel = self.format.block_copy_size(None).unwrap_or(16);
        let row = sheet.width * texel;
        let stride = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let rows = (READ_BYTES / u64::from(stride)).clamp(1, u64::from(sheet.height)) as u32;
        let buffer = self.check(|| {
            self.device.create_buffer(&BufferDescriptor {
                label: Some("read"),
                size: u64::from(stride) * u64::from(rows),
                usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        })?;
        for top in (0..sheet.height).step_by(rows as usize) {
            let height = rows.min(sheet.height - top);
            let used = ..u64::from(stride) * u64::from(height);
            let (sender, receiver) = std::sync::mpsc::channel();
            self.check(|| {
                let mut encoder = self.device.create_command_encoder(&Default::default());
                encoder.copy_texture_to_buffer(
                    TexelCopyTextureInfo {
                        texture: &sheet.picture,
                        mip_level: 0,
                        origin: Origin3d { x: 0, y: top, z: 0 },
                        aspect: TextureAspect::All,
                    },
                    TexelCopyBufferInfo {
                        buffer: &buffer,
                        layout: TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(stride),
                            rows_per_image: None,
                        },
                    },
                    Extent3d {
                        width: sheet.width,
                        height,
                        depth_or_array_layers: 1,
                    },
                );
                self.queue.submit([encoder.finish()]);
                buffer.map_async(MapMode::Read, used, move |result| {
                    let _ = sender.send(result);
                });
            })?;
            self.device.poll(PollType::wait_indefinitely())?;
            receiver.recv()??;
            {
                let bytes = buffer.get_mapped_range(used)?;
                let mut pixels = Vec::with_capacity(sheet.width as usize * height as usize);
                for bytes in bytes.chunks_exact(stride as usize) {
                    let bytes = &bytes[..row as usize];
                    if self.format == TextureFormat::Rgba32Float {
                        pixels.extend(
                            bytes
                                .as_chunks::<16>()
                                .0
                                .iter()
                                .map(|b| bytemuck::pod_read_unaligned::<[f32; 4]>(b)),
                        );
                    } else {
                        pixels.extend(bytes.as_chunks::<8>().0.iter().map(|b| {
                            bytemuck::pod_read_unaligned::<[u16; 4]>(b)
                                .map(|half| half::f16::from_bits(half).to_f32())
                        }));
                    }
                }
                f(&pixels);
            }
            buffer.unmap();
        }
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn samples_are_in_different_rows_and_columns() {
        // The places of the 4 samples, in 16ths of a pixel from its center.
        let samples = [[-2., -6.], [6., -2.], [-6., 2.], [2., 6.]];
        for passes in [Passes::PREVIEW, Passes::FILE] {
            let count = passes.0.len() * samples.len();
            for axis in [0, 1] {
                let mut places: Vec<f32> = passes
                    .0
                    .iter()
                    .flat_map(|shift| samples.map(|sample| sample[axis] + 16. * shift[axis]))
                    .collect();
                places.sort_by(f32::total_cmp);
                let distance = 16. / count as f32;
                for gap in places.windows(2).map(|p| p[1] - p[0]) {
                    assert!((gap - distance).abs() < 0.01, "{:?}", places);
                }
                assert!(places.iter().all(|place| place.abs() < 8.), "{:?}", places);
                // The picture stays in its place.
                assert!(places.iter().sum::<f32>().abs() < 0.01);
            }
        }
    }

    #[test]
    fn large_pictures_with_kept_paint_have_fewer_passes() {
        assert_eq!(Passes::FILE.limit(4000, 4000, true), Passes::FILE);
        assert_eq!(Passes::FILE.limit(5000, 6000, true), Passes::PREVIEW);
        assert_eq!(Passes::FILE.limit(9933, 14043, true), Passes::ONE);
        assert_eq!(Passes::FILE.limit(9933, 14043, false), Passes::FILE);
    }
}
