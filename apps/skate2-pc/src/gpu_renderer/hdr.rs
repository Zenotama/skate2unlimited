//! HDR presentation for both lighting modes. Keep native display bytes,
//! captures and UI colours independent of the monitor's swapchain.
use skate2_core::ui::hdr as calibration;
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;
use winit::window::Window;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Levels {
    white: f32,
    peak: f32,
}

#[cfg(windows)]
fn override_nits(key: &str, default: f32) -> f32 {
    std::env::var(key)
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|n| n.is_finite())
        .unwrap_or(default)
}

#[cfg(windows)]
fn detect(size: (u32, u32)) -> Option<Levels> {
    use windows::Devices::Display::Core::{
        DisplayManager, DisplayManagerOptions, DisplayWireFormatEotf,
    };
    let manager = DisplayManager::Create(DisplayManagerOptions::None).ok()?;
    let read = || {
        let state = manager
            .TryReadCurrentStateForAllTargets()
            .ok()?
            .State()
            .ok()?;
        let mut match_peak = None;
        for view in state.Views().ok()? {
            for path in view.Paths().ok()? {
                let source = path.SourceResolution().ok()?.Value().ok()?;
                if (
                    u32::try_from(source.Width).ok()?,
                    u32::try_from(source.Height).ok()?,
                ) != size
                {
                    continue;
                }
                // Winit exposes the desktop dimensions but no WinRT target ID.
                // Ambiguous desktop sizes and cloned outputs stay on SDR.
                if match_peak.is_some()
                    || path.WireFormat().ok()?.Eotf().ok()? != DisplayWireFormatEotf::HdrSmpte2084
                {
                    return None;
                }
                match_peak = Some(
                    path.Target()
                        .ok()?
                        .TryGetMonitor()
                        .ok()?
                        .MaxLuminanceInNits()
                        .ok()?,
                );
            }
        }
        let peak = override_nits("SKATE2_HDR_PEAK", match_peak?);
        if !(250.0..=10000.0).contains(&peak) {
            return None;
        }
        Some(Levels {
            white: override_nits("SKATE2_HDR_WHITE", 180.).clamp(80., peak.min(400.)),
            peak,
        })
    };
    let result = read();
    let _ = manager.Close();
    result
}

#[cfg(not(windows))]
fn detect(_size: (u32, u32)) -> Option<Levels> {
    None
}

pub(super) struct Output {
    supported: bool,
    monitor: Option<(u32, u32)>,
    checked: Option<Instant>,
    pending: Option<std::sync::mpsc::Receiver<Option<Levels>>>,
    levels: Option<Levels>,
    pub(super) pass: Option<Pass>,
}

impl Output {
    pub(super) fn new(caps: &wgpu::SurfaceCapabilities) -> Self {
        let supported = cfg!(windows)
            && std::env::var("SKATE2_HDR").as_deref() != Ok("0")
            && caps.format_capabilities.iter().any(|c| {
                c.format == FORMAT
                    && c.color_spaces
                        .contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB_LINEAR)
            });
        Self {
            supported,
            monitor: None,
            checked: None,
            pending: None,
            levels: None,
            pass: None,
        }
    }

    // Never query the Windows display graph on the render thread. Drop old
    // receivers on a move so a delayed result cannot enable the wrong screen.
    pub(super) fn update(&mut self, window: &Window, eligible: bool) -> bool {
        if !self.supported {
            return false;
        }
        let previous = self.levels;
        let monitor = (eligible && calibration::current().enabled)
            .then(|| window.current_monitor())
            .flatten()
            .map(|m| m.size().into());
        if self.monitor != monitor {
            self.monitor = monitor;
            self.levels = None;
            self.pending = None;
            self.checked = None;
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(levels) => {
                    self.levels = levels;
                    self.pending = None;
                    if previous != levels
                        || std::env::var_os("SKATE2_DIAGNOSTIC_BACKGROUND_WINDOW").is_some()
                    {
                        eprintln!("Windows display {monitor:?}, HDR levels {levels:?}");
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.levels = None;
                    self.pending = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(size) = monitor
            && self.pending.is_none()
            && self
                .checked
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(8))
        {
            let (tx, rx) = std::sync::mpsc::channel();
            self.checked = Some(Instant::now());
            if std::thread::Builder::new()
                .name("display capabilities".into())
                .spawn(move || {
                    let _ = tx.send(detect(size));
                })
                .is_ok()
            {
                self.pending = Some(rx);
            }
        }
        if previous != self.levels {
            calibration::report_peak(self.levels.map_or(0, |levels| levels.peak.round() as u16));
        }
        previous != self.levels
    }

    pub(super) fn configure(
        &mut self,
        surface: &wgpu::Surface<'_>,
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
    ) {
        self.pass = self.levels.map(|levels| Pass::new(device, config, levels));
        let mut actual = config.clone();
        if self.pass.is_some() {
            actual.format = FORMAT;
            actual.view_formats.clear();
            actual.color_space = wgpu::SurfaceColorSpace::ExtendedSrgbLinear;
            actual.usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
        }
        eprintln!(
            "Presentation {:?} {:?} {}x{}",
            actual.format, actual.color_space, actual.width, actual.height
        );
        surface.configure(device, &actual);
    }
}

pub(super) struct Pass {
    pub(super) texture: wgpu::Texture,
    pub(super) light: wgpu::TextureView,
    buffer: wgpu::Buffer,
    detected: Levels,
    applied: std::cell::Cell<Option<[f32; 8]>>,
    pipeline: wgpu::RenderPipeline,
    binding: wgpu::BindGroup,
}

impl Pass {
    fn new(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration, levels: Levels) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("HDR composite"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: config.usage
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[config.format.add_srgb_suffix()],
        });
        let light = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Scene colour and HDR energy before HUD"),
                size: texture.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scRGB presentation"),
            source: wgpu::ShaderSource::Wgsl(include_str!("hdr.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HDR presentation"),
            layout: None,
            cache: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
        });
        let data = [levels.white, levels.peak, 1., 0., 0., 0., 0., 0.]
            .map(f32::to_ne_bytes)
            .concat();
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Paper white and peak nits"),
            contents: &data,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("HDR input"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(
                        &texture.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&light),
                },
            ],
        });
        Self {
            texture,
            light,
            buffer,
            detected: levels,
            applied: std::cell::Cell::new(None),
            pipeline,
            binding,
        }
    }
    pub(super) fn calibrate(&self, queue: &wgpu::Queue, preview: bool, precise: bool, scene: bool) {
        let settings = calibration::current();
        let peak = if settings.peak == 0 {
            self.detected.peak
        } else {
            f32::from(settings.peak)
        };
        let white = if settings.white == 180 {
            self.detected.white
        } else {
            f32::from(settings.white)
        };
        let values = [
            white.min(peak),
            peak,
            f32::from(settings.highlights) / 100.,
            f32::from(settings.shadows) * 0.05,
            f32::from(preview),
            f32::from(precise),
            f32::from(!scene),
            0.,
        ];
        if self.applied.replace(Some(values)) == Some(values) {
            return;
        }
        if std::env::var_os("SKATE2_TRACE_HDR").is_some() {
            eprintln!(
                "HDR calibration [white, peak, highlights, shadows, chart, FP16, UI only, reserved] {values:?}"
            );
        }
        queue.write_buffer(&self.buffer, 0, &values.map(f32::to_ne_bytes).concat());
    }

    pub(super) fn draw(
        &self,
        device: &wgpu::Device,
        target: &wgpu::Texture,
    ) -> wgpu::CommandBuffer {
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let view = target.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("HDR output"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.binding, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.finish()
    }
}

#[cfg(test)]
#[path = "hdr_tests.rs"]
mod tests;
