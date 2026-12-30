//! The panel with sliders in the preview window.

use crate::{
    Result,
    gpu::{Gpu, uniform_entry},
    parameters::{Controls, Digits, Kind, LONGEST_TEXT, Value},
};
use egui::{TextureId, epaint::Primitive};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, BlendState, BufferUsages, ColorTargetState,
    ColorWrites, Extent3d, FilterMode, FragmentState, IndexFormat, Origin3d,
    PipelineLayoutDescriptor, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    SamplerBindingType, SamplerDescriptor, ShaderStages, TexelCopyBufferLayout,
    TexelCopyTextureInfo, Texture, TextureAspect, TextureDescriptor, TextureDimension,
    TextureFormat, TextureSampleType, TextureUsages, TextureViewDimension, VertexBufferLayout,
    VertexState, VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};
use winit::{event::WindowEvent, window::Window};

/// The parameters of the painting. The preview changes them, and the painting reads them when it is
/// set up.
pub type SharedControls = Rc<RefCell<Controls>>;

pub struct Panel {
    context: egui::Context,
    input: egui_winit::State,
    controls: SharedControls,
    is_visible: bool,
    /// Whether the panel looks different now than in the window.
    is_old: bool,
    /// Whether a value has changed since the last call of `take_change`.
    has_change: bool,
    /// Whether the person has asked for a recipe since the last call of `take_copy`.
    has_copy: bool,
    painter: Painter,
}

impl Panel {
    pub fn new(
        gpu: &Gpu,
        window: &Window,
        format: TextureFormat,
        controls: SharedControls,
    ) -> Self {
        let context = egui::Context::default();
        let input = egui_winit::State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(gpu.largest_side() as usize),
        );
        Self {
            context,
            input,
            controls,
            is_visible: true,
            is_old: true,
            has_change: false,
            has_copy: false,
            painter: Painter::new(gpu, format),
        }
    }

    /// Whether the person is typing a number, so that keys do not belong to the preview.
    pub fn wants_keys(&self) -> bool {
        self.is_visible && self.context.egui_wants_keyboard_input()
    }

    pub fn read(&mut self, window: &Window, event: &WindowEvent) {
        let is_key = matches!(event, WindowEvent::KeyboardInput { .. });
        if self.is_visible && (!is_key || self.wants_keys()) {
            self.is_old |= self.input.on_window_event(window, event).repaint;
        }
    }

    pub fn show_or_hide(&mut self) {
        self.is_visible = !self.is_visible;
        self.is_old = true;
    }

    pub fn is_old(&self) -> bool {
        self.is_old
    }

    pub fn take_change(&mut self) -> bool {
        std::mem::take(&mut self.has_change)
    }

    pub fn take_copy(&mut self) -> bool {
        std::mem::take(&mut self.has_copy)
    }

    /// Prepares the next look of the panel for `paint`, on a texture of this size. The window may
    /// have another one already.
    pub fn update(&mut self, gpu: &Gpu, window: &Window, size: (u32, u32)) -> Result<()> {
        let input = self.input.take_egui_input(window);
        let mut controls = self.controls.borrow_mut();
        let before = controls.values.clone();
        let output = self.context.run_ui(input, |ui| {
            if self.is_visible {
                egui::Window::new("Parameters")
                    .default_pos([8., 8.])
                    .auto_sized()
                    .show(ui.ctx(), |ui| {
                        self.has_copy |= show_controls(ui, &mut controls);
                    });
            }
        });
        self.has_change |= controls.values != before;
        self.input
            .handle_platform_output(window, output.platform_output);
        // Some things move for a moment, such as a list that opens.
        self.is_old = self.is_visible && self.context.has_requested_repaint();
        let shapes = self
            .context
            .tessellate(output.shapes, output.pixels_per_point);
        let points = output.pixels_per_point;
        self.painter
            .update(gpu, size, output.textures_delta, shapes, points)
    }

    pub fn paint(&self, pass: &mut RenderPass) {
        self.painter.paint(pass);
    }
}

/// Returns whether the person asks for a recipe.
fn show_controls(ui: &mut egui::Ui, controls: &mut Controls) -> bool {
    egui::Grid::new("parameters").num_columns(2).show(ui, |ui| {
        for (parameter, value) in controls.parameters.iter().zip(&mut controls.values) {
            let name = ui.label(parameter.name.replace('-', " "));
            if !parameter.help.is_empty() {
                name.on_hover_text(parameter.help);
            }
            match (parameter.kind, &mut *value) {
                (Kind::Number { min, max, digits }, Value::Number(number)) => {
                    let slider = egui::Slider::new(number, min..=max);
                    ui.add(match digits {
                        Digits::None => slider.integer(),
                        _ => slider,
                    });
                }
                (Kind::Switch, Value::Switch(is_on)) => {
                    ui.checkbox(is_on, "");
                }
                (Kind::Choice(names), Value::Choice(place)) => {
                    egui::ComboBox::from_id_salt(parameter.name)
                        .selected_text(names[*place].replace('-', " "))
                        .show_ui(ui, |ui| {
                            for (i, name) in names.iter().enumerate() {
                                ui.selectable_value(place, i, name.replace('-', " "));
                            }
                        });
                }
                (Kind::Text, Value::Text(text)) => {
                    ui.add(text_field(text));
                    text.retain(|c| !c.is_control());
                }
                (Kind::Color, Value::Color(color)) => {
                    ui.color_edit_button_srgb(color);
                }
                (Kind::Photo, Value::Photo(name)) => {
                    // While somebody is typing, there is no such file.
                    let id = ui.scope_id().with(parameter.name);
                    let typed = ui.data(|data| data.get_temp::<String>(id));
                    let mut text = typed.unwrap_or_else(|| name.clone());
                    let field = ui.add(text_field(&mut text).hint_text("a file"));
                    text.retain(|c| !c.is_control());
                    if field.has_focus() {
                        ui.data_mut(|data| data.insert_temp(id, text));
                    } else if field.lost_focus() {
                        *name = text.trim().to_string();
                        ui.data_mut(|data| data.remove::<String>(id));
                    }
                }
                _ => {}
            }
            let rounded = parameter.round(value.clone());
            *value = rounded;
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        let is_changed = controls.has_changed();
        if ui
            .add_enabled(is_changed, egui::Button::new("Reset"))
            .clicked()
        {
            controls.values = controls.start.clone();
        }
        ui.button("Copy as recipe").clicked()
    })
    .inner
}

fn text_field(text: &mut String) -> egui::TextEdit<'_> {
    egui::TextEdit::singleline(text)
        .char_limit(LONGEST_TEXT)
        .desired_width(240.)
}

/// Triangles with the same texture, and the part of the window that they can be in.
struct Shapes {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
    texture: TextureId,
    /// The left and top edge, the width and the height in pixels.
    space: [u32; 4],
}

/// Paints what the user interface library wants to show.
struct Painter {
    pipeline: RenderPipeline,
    texture_layout: BindGroupLayout,
    sampler: wgpu::Sampler,
    textures: HashMap<TextureId, (Texture, BindGroup)>,
    view: Option<BindGroup>,
    shapes: Vec<Shapes>,
    encode: bool,
}

impl Painter {
    fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let device = gpu.device();
        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/panel.wgsl"));
        let view_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("panel"),
            entries: &[uniform_entry(0, ShaderStages::VERTEX_FRAGMENT)],
        });
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let texture_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("panel texture"),
            entries: &[
                entry(
                    0,
                    BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(1, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("panel"),
            layout: Some(&device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("panel"),
                bind_group_layouts: &[Some(&view_layout), Some(&texture_layout)],
                immediate_size: 0,
            })),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("corner"),
                compilation_options: Default::default(),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: size_of::<egui::epaint::Vertex>() as u64,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4
                    ],
                })],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("paint"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("panel"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        Self {
            pipeline,
            texture_layout,
            sampler,
            textures: HashMap::new(),
            view: None,
            shapes: vec![],
            encode: !format.has_srgb_suffix(),
        }
    }

    fn update(
        &mut self,
        gpu: &Gpu,
        (width, height): (u32, u32),
        mut textures: egui::TexturesDelta,
        shapes: Vec<egui::ClippedPrimitive>,
        pixels_per_point: f32,
    ) -> Result<()> {
        let result = gpu.check(|| {
            for (id, changes) in &textures.set {
                for change in changes {
                    self.update_texture(gpu, *id, change);
                }
            }

            let device = gpu.device();
            let points = |pixels: u32| (pixels as f32 / pixels_per_point).to_bits();
            let view = [points(width), points(height), u32::from(self.encode), 0];
            let view = device.create_buffer_init(&BufferInitDescriptor {
                label: Some("panel"),
                contents: bytemuck::bytes_of(&view),
                usage: BufferUsages::UNIFORM,
            });
            self.view = Some(device.create_bind_group(&BindGroupDescriptor {
                label: Some("panel"),
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &[BindGroupEntry {
                    binding: 0,
                    resource: view.as_entire_binding(),
                }],
            }));

            self.shapes.clear();
            for shape in shapes {
                let Primitive::Mesh(mesh) = shape.primitive else {
                    continue;
                };
                let pixels = |points: f32, limit: u32| {
                    ((points * pixels_per_point).round().max(0.) as u32).min(limit)
                };
                let clip = shape.clip_rect;
                let (left, right) = (pixels(clip.min.x, width), pixels(clip.max.x, width));
                let (top, bottom) = (pixels(clip.min.y, height), pixels(clip.max.y, height));
                if left >= right || top >= bottom || mesh.indices.is_empty() {
                    continue;
                }
                let buffer = |contents: &[u8], usage| {
                    device.create_buffer_init(&BufferInitDescriptor {
                        label: Some("panel"),
                        contents,
                        usage,
                    })
                };
                self.shapes.push(Shapes {
                    vertices: buffer(bytemuck::cast_slice(&mesh.vertices), BufferUsages::VERTEX),
                    indices: buffer(bytemuck::cast_slice(&mesh.indices), BufferUsages::INDEX),
                    count: mesh.indices.len() as u32,
                    texture: mesh.texture_id,
                    space: [left, top, right - left, bottom - top],
                });
            }
        });
        // The new shapes do not need these.
        for id in &textures.free {
            self.textures.remove(id);
        }
        // The library panics if changes are lost.
        textures.clear();
        result
    }

    fn update_texture(&mut self, gpu: &Gpu, id: TextureId, change: &egui::epaint::ImageDelta) {
        let egui::ImageData::Color(image) = &change.image;
        let [width, height] = change.image.resolution().map(|side| side as u32);
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        if change.pos.is_none() {
            let device = gpu.device();
            let texture = device.create_texture(&TextureDescriptor {
                label: Some("panel"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
                texture_binding_view_dimension: None,
            });
            let group = device.create_bind_group(&BindGroupDescriptor {
                label: Some("panel texture"),
                layout: &self.texture_layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: BindingResource::TextureView(
                            &texture.create_view(&Default::default()),
                        ),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            self.textures.insert(id, (texture, group));
        }
        let Some((texture, _)) = self.textures.get(&id) else {
            return;
        };
        let [x, y] = change.pos.unwrap_or_default().map(|side| side as u32);
        gpu.queue().write_texture(
            TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: Origin3d { x, y, z: 0 },
                aspect: TextureAspect::All,
            },
            bytemuck::cast_slice(image.pixels()),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            size,
        );
    }

    fn paint(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.view, &[]);
        for shapes in &self.shapes {
            let Some((_, texture)) = self.textures.get(&shapes.texture) else {
                continue;
            };
            let [left, top, width, height] = shapes.space;
            pass.set_scissor_rect(left, top, width, height);
            pass.set_bind_group(1, texture, &[]);
            pass.set_vertex_buffer(0, shapes.vertices.slice(..));
            pass.set_index_buffer(shapes.indices.slice(..), IndexFormat::Uint32);
            pass.draw_indexed(0..shapes.count, 0, 0..1);
        }
    }
}
