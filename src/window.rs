//! The preview window.

use crate::{
    Result,
    gpu::{Gpu, texture_entry, uniform_entry},
    panel::{Panel, SharedControls},
    preview::{Action, Keys, fit},
    watch::WindowState,
};
use anyhow::{anyhow, bail};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use wgpu::{
    BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindingResource, BufferUsages, Color, CurrentSurfaceTexture, FragmentState, Instance,
    InstanceDescriptor, LoadOp, Operations, PipelineLayoutDescriptor, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, ShaderStages, StoreOp, Surface,
    SurfaceConfiguration, SurfaceTexture, TextureView, VertexState,
    util::{BufferInitDescriptor, DeviceExt},
};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize, Position, Size},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    monitor::MonitorHandle,
    platform::pump_events::EventLoopExtPumpEvents,
    window::{Window, WindowAttributes, WindowId},
};

/// Returns the size of a window that shows all of the picture on this monitor, or `None` if it
/// already fits.
fn shrink_to_monitor(picture: (u32, u32), monitor: &MonitorHandle) -> Option<(u32, u32)> {
    let size = monitor.size().to_logical::<f64>(monitor.scale_factor());
    // Without a real monitor, X11 reports one with a single pixel.
    if size.width < 100. || size.height < 100. {
        return None;
    }
    // Leave space for the title of the window and the bars of the desktop.
    let space = ((size.width * 0.9) as u32, (size.height * 0.85) as u32);
    (picture.0 > space.0 || picture.1 > space.1).then(|| fit(picture, space))
}

/// Whether windows are placed in units that do not depend on the resolution of a monitor. Only X11
/// uses pixels. Wayland does not tell the position.
fn uses_logical_units(has_position: bool) -> bool {
    cfg!(target_os = "macos") || !has_position
}

fn to_position((x, y): (f64, f64), old: &WindowState) -> Position {
    match uses_logical_units(old.position.is_some()) {
        true => LogicalPosition::new(x, y).into(),
        false => PhysicalPosition::new(x as i32, y as i32).into(),
    }
}

/// Opens the window, and collects what the person asks for.
struct Events {
    picture: (u32, u32),
    /// The window that this one replaces.
    old: Option<WindowState>,
    /// When the window was opened, and whether it got the focus although the old one had none. Then a
    /// person is writing in another program, and does not mean the keys for this one.
    opened: Instant,
    is_unasked: bool,
    window: Option<Result<Arc<Window>>>,
    keys: Keys,
    panel: Option<Panel>,
    actions: Vec<Action>,
}

impl Events {
    fn open(&self, event_loop: &ActiveEventLoop) -> Result<Arc<Window>> {
        let attributes = Window::default_attributes().with_title("accent-paintr");
        let Some(old) = &self.old else {
            return self.open_new(event_loop, attributes);
        };
        // Writing in another program has to go on.
        let mut attributes = attributes.with_active(old.has_focus);
        let position = old.position.map(|position| to_position(position, old));
        if let Some(position) = position {
            attributes = attributes.with_position(position);
        }
        let window = if old.picture == self.picture {
            let (width, height) = old.size;
            let size: Size = match uses_logical_units(old.position.is_some()) {
                true => LogicalSize::new(width, height).into(),
                false => PhysicalSize::new(width as u32, height as u32).into(),
            };
            Arc::new(event_loop.create_window(attributes.with_inner_size(size))?)
        } else {
            self.open_new(event_loop, attributes)?
        };
        // There, new windows are placed without their title bar, and would move up each time.
        if cfg!(target_os = "macos")
            && let Some(position) = position
        {
            window.set_outer_position(position);
        }
        Ok(window)
    }

    fn open_new(
        &self,
        event_loop: &ActiveEventLoop,
        attributes: WindowAttributes,
    ) -> Result<Arc<Window>> {
        let monitor = event_loop
            .primary_monitor()
            .or_else(|| event_loop.available_monitors().next());
        let size = monitor
            .and_then(|monitor| shrink_to_monitor(self.picture, &monitor))
            .unwrap_or(self.picture);
        let window = event_loop
            .create_window(attributes.with_inner_size(LogicalSize::new(size.0, size.1)))?;
        // The desktop may have opened the window on a smaller monitor.
        if let Some(monitor) = window.current_monitor()
            && let Some((width, height)) = shrink_to_monitor(size, &monitor)
        {
            let _ = window.request_inner_size(LogicalSize::new(width, height));
        }
        Ok(Arc::new(window))
    }
}

impl ApplicationHandler for Events {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            self.window = Some(self.open(event_loop));
        }
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::Focused(true) => {
                self.is_unasked = self.old.is_some_and(|old| !old.has_focus)
                    && self.opened.elapsed() < Duration::from_secs(1);
            }
            WindowEvent::Focused(false) | WindowEvent::MouseInput { .. } => self.is_unasked = false,
            _ => {}
        }
        let action = self.keys.read(&event);
        let is_key = matches!(event, WindowEvent::KeyboardInput { .. });
        let (Some(panel), Some(Ok(window))) = (&mut self.panel, &self.window) else {
            self.actions
                .extend(action.filter(|action| {
                    !(is_key && self.is_unasked) && *action != Action::Parameters
                }));
            return;
        };
        let is_typing = panel.wants_keys();
        if !(is_key && self.is_unasked) {
            panel.read(window, &event);
        }
        if is_key && (is_typing || self.is_unasked) {
            return;
        }
        match action {
            Some(Action::Parameters) => panel.show_or_hide(),
            action => self.actions.extend(action),
        }
    }
}

/// The window of the preview.
pub struct PreviewWindow {
    gpu: Gpu,
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
    config: SurfaceConfiguration,
    surface: Surface<'static>,
    window: Arc<Window>,
    events: Events,
    /// Has a clipboard that works on all systems. On Wayland, that has to see how the window gets the
    /// focus before it can copy, so it is there from the start.
    clipboard: egui_winit::State,
    event_loop: EventLoop<()>,
}

impl PreviewWindow {
    /// Opens a window for a picture of this size, in the place of an old one if there was one.
    pub fn open(width: u32, height: u32, old: Option<WindowState>) -> Result<(Gpu, Self)> {
        let mut builder = EventLoop::builder();
        #[cfg(target_os = "macos")]
        winit::platform::macos::EventLoopBuilderExtMacOS::with_activate_ignoring_other_apps(
            &mut builder,
            old.is_none_or(|old| old.has_focus),
        );
        let mut event_loop = builder.build()?;
        let mut events = Events {
            picture: (width, height),
            old,
            opened: Instant::now(),
            is_unasked: false,
            window: None,
            keys: Keys::default(),
            panel: None,
            actions: vec![],
        };
        let start = Instant::now();
        let window = loop {
            event_loop.pump_app_events(Some(Duration::from_millis(10)), &mut events);
            match events.window.take() {
                Some(window) => break window?,
                None if start.elapsed() > Duration::from_secs(10) => {
                    bail!("the system did not open a window")
                }
                None => {}
            }
        };
        events.opened = Instant::now();
        // Otherwise the next event could open a second one.
        events.window = Some(Ok(window.clone()));

        let context = egui::Context::default();
        let clipboard =
            egui_winit::State::new(context, egui::ViewportId::ROOT, &window, None, None, None);

        let instance = Instance::new(InstanceDescriptor::new_with_display_handle(Box::new(
            event_loop.owned_display_handle(),
        )));
        let surface = instance.create_surface(window.clone())?;
        let (gpu, adapter) = Gpu::with_instance(&instance, Some(&surface))?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or_else(|| anyhow!("the graphics card cannot show pictures in this window"))?;
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(format) = formats.iter().find(|format| format.has_srgb_suffix()) {
            config.format = *format;
        }

        let device = gpu.device();
        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/window.wgsl"));
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("window"),
            entries: &[
                uniform_entry(0, ShaderStages::FRAGMENT),
                texture_entry(1, false),
            ],
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("window"),
            layout: Some(&device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some("window"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            })),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("corner"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("show"),
                compilation_options: Default::default(),
                targets: &[Some(config.format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        gpu.check(|| surface.configure(device, &config))?;

        let window = Self {
            gpu: gpu.clone(),
            layout,
            pipeline,
            config,
            surface,
            window,
            events,
            clipboard,
            event_loop,
        };
        Ok((gpu, window))
    }

    /// Shows sliders for the parameters.
    pub fn add_panel(&mut self, controls: SharedControls) -> Result<()> {
        let panel = self
            .gpu
            .check(|| Panel::new(&self.gpu, &self.window, self.config.format, controls))?;
        self.events.panel = Some(panel);
        Ok(())
    }

    pub fn has_panel(&self) -> bool {
        self.events.panel.is_some()
    }

    /// Places a text on the clipboard. It stays there while the preview is open, on some systems also
    /// after that.
    pub fn copy(&mut self, text: &str) {
        self.clipboard.set_clipboard_text(text.to_string());
    }

    /// Whether the panel has to be shown again, although the painting is the same.
    pub fn has_old_panel(&self) -> bool {
        self.events.panel.as_ref().is_some_and(Panel::is_old)
    }

    /// Returns the size in pixels.
    pub fn size(&self) -> (u32, u32) {
        self.window.inner_size().into()
    }

    /// Returns what a new window needs to replace this one.
    pub fn state(&self, picture: (u32, u32)) -> WindowState {
        let position = self.window.outer_position().ok();
        let scale = match uses_logical_units(position.is_some()) {
            true => self.window.scale_factor(),
            false => 1.,
        };
        let size = self.window.inner_size();
        WindowState {
            picture,
            size: (
                f64::from(size.width) / scale,
                f64::from(size.height) / scale,
            ),
            position: position.map(|p| (f64::from(p.x) / scale, f64::from(p.y) / scale)),
            has_focus: self.window.has_focus(),
        }
    }

    /// Shows the seed and the kind of colors in the title.
    pub fn show_seed(&self, seed: u64, web_colors: bool, paused: bool) {
        let web = if web_colors { "web" } else { "print" };
        let paused = if paused { ", paused" } else { "" };
        self.window.set_title(&format!(
            "accent-paintr, seed {}, {} colors{}",
            seed, web, paused
        ));
    }

    /// Returns what the person asked for since the last call, and in the time to wait.
    ///
    /// This also lets the system draw the window. macOS can take a 30th of a second for it, even
    /// without any time to wait, so more than one call for a frame makes the preview slow.
    pub fn read_actions(&mut self, wait: Duration) -> Vec<Action> {
        let end = Instant::now() + wait;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            self.event_loop
                .pump_app_events(Some(left), &mut self.events);
            // It returns early if something happens.
            if Instant::now() >= end {
                return std::mem::take(&mut self.events.actions);
            }
        }
    }

    /// Returns the texture to show next, or nothing if the window cannot be seen.
    fn next_texture(&mut self) -> Result<Option<SurfaceTexture>> {
        let (width, height) = self.size();
        if width == 0 || height == 0 {
            return Ok(None);
        }
        let mut is_new = (self.config.width, self.config.height) == (width, height);
        for _ in 0..3 {
            if !is_new {
                (self.config.width, self.config.height) = (width, height);
                let device = self.gpu.device();
                self.gpu
                    .check(|| self.surface.configure(device, &self.config))?;
            }
            match self.gpu.check(|| self.surface.get_current_texture())? {
                CurrentSurfaceTexture::Success(texture)
                | CurrentSurfaceTexture::Suboptimal(texture) => return Ok(Some(texture)),
                CurrentSurfaceTexture::Timeout | CurrentSurfaceTexture::Occluded => {
                    return Ok(None);
                }
                // The window has changed in the meantime.
                _ => is_new = false,
            }
        }
        Ok(None)
    }

    /// Shows a picture in the middle of the window, with the proportions of the output.
    pub fn show(&mut self, picture: &TextureView, output: (u32, u32)) -> Result<()> {
        let Some(texture) = self.next_texture()? else {
            return Ok(());
        };
        if let Some(panel) = &mut self.events.panel {
            let size = (self.config.width, self.config.height);
            panel.update(&self.gpu, &self.window, size)?;
            if panel.take_change() {
                self.events.actions.push(Action::Change);
            }
            if panel.take_copy() {
                self.events.actions.push(Action::Copy);
            }
        }
        let window = (self.config.width, self.config.height);
        let (width, height) = fit(output, window);
        let place = [
            window.0.saturating_sub(width) / 2,
            window.1.saturating_sub(height) / 2,
            width,
            height,
            u32::from(!self.config.format.has_srgb_suffix()),
            0,
            0,
            0,
        ];
        self.gpu.check(|| {
            let device = self.gpu.device();
            let place = device.create_buffer_init(&BufferInitDescriptor {
                label: Some("place"),
                contents: bytemuck::bytes_of(&place),
                usage: BufferUsages::UNIFORM,
            });
            let group = device.create_bind_group(&BindGroupDescriptor {
                label: Some("window"),
                layout: &self.layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: place.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: BindingResource::TextureView(picture),
                    },
                ],
            });
            let mut encoder = device.create_command_encoder(&Default::default());
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("window"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &texture.texture.create_view(&Default::default()),
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
            if let Some(panel) = &self.events.panel {
                panel.paint(&mut pass);
            }
            drop(pass);
            self.gpu.queue().submit([encoder.finish()]);
            self.window.pre_present_notify();
            self.gpu.queue().present(texture);
        })
    }
}
