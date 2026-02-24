use std::cell::RefCell;
use magnus::{function, method, prelude::*, Error, Ruby};
use vello::wgpu;
use vello::{RenderParams, Renderer, RendererOptions, Scene};

use crate::window::RbAppWindow;
use crate::window_store;

struct Inner {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    target_texture: wgpu::Texture,
    target_view: wgpu::TextureView,
    blit_pipeline: wgpu::RenderPipeline,
    blit_bind_group_layout: wgpu::BindGroupLayout,
    blit_sampler: wgpu::Sampler,
    width: u32,
    height: u32,
}

#[magnus::wrap(class = "Ranma::GpuSurface", free_immediately, size)]
pub struct RbGpuSurface {
    inner: RefCell<Inner>,
}

unsafe impl Send for RbGpuSurface {}

fn create_target_texture(
    device: &wgpu::Device,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("vello_target"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

fn create_blit_pipeline(
    device: &wgpu::Device,
    surface_format: wgpu::TextureFormat,
) -> (
    wgpu::RenderPipeline,
    wgpu::BindGroupLayout,
    wgpu::Sampler,
) {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("blit_shader"),
        source: wgpu::ShaderSource::Wgsl(include_str!("blit.wgsl").into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("blit_bind_group_layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("blit_pipeline_layout"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });

    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("blit_pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: surface_format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview: None,
        cache: None,
    });

    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("blit_sampler"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });

    (pipeline, bind_group_layout, sampler)
}

impl RbGpuSurface {
    fn new(window: &RbAppWindow) -> Result<Self, Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        let window_id = window.raw_window_id();

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = window_store::with_window(&window_id, |tao_window| {
            let target =
                unsafe { wgpu::SurfaceTargetUnsafe::from_window(tao_window) }.map_err(|e| {
                    Error::new(
                        ruby.exception_runtime_error(),
                        format!("Failed to create surface target: {}", e),
                    )
                })?;
            let surface = unsafe { instance.create_surface_unsafe(target) }.map_err(|e| {
                Error::new(
                    ruby.exception_runtime_error(),
                    format!("Failed to create surface: {}", e),
                )
            })?;
            Ok::<_, Error>(surface)
        })
        .ok_or_else(|| {
            Error::new(ruby.exception_runtime_error(), "Window not found")
        })??;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .map_err(|e| {
            Error::new(
                ruby.exception_runtime_error(),
                format!("No suitable GPU adapter found: {}", e),
            )
        })?;

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("ranma_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
                ..Default::default()
            },
        ))
        .map_err(|e| {
            Error::new(
                ruby.exception_runtime_error(),
                format!("Failed to create device: {}", e),
            )
        })?;

        let (width, height) = window_store::with_window(&window_id, |tao_window| {
            let size = tao_window.inner_size();
            (size.width.max(1), size.height.max(1))
        })
        .unwrap_or((800, 600));

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| !f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let renderer = Renderer::new(
            &device,
            RendererOptions {
                use_cpu: false,
                antialiasing_support: vello::AaSupport::area_only(),
                num_init_threads: None,
                pipeline_cache: None,
            },
        )
        .map_err(|e| {
            Error::new(
                ruby.exception_runtime_error(),
                format!("Failed to create Vello renderer: {:?}", e),
            )
        })?;

        let (target_texture, target_view) = create_target_texture(&device, width, height);
        let (blit_pipeline, blit_bind_group_layout, blit_sampler) =
            create_blit_pipeline(&device, surface_format);

        Ok(RbGpuSurface {
            inner: RefCell::new(Inner {
                device,
                queue,
                surface,
                config,
                renderer,
                target_texture,
                target_view,
                blit_pipeline,
                blit_bind_group_layout,
                blit_sampler,
                width,
                height,
            }),
        })
    }

    fn resize(&self, width: u32, height: u32) -> Result<(), Error> {
        let mut inner = self.inner.borrow_mut();
        let width = width.max(1);
        let height = height.max(1);
        if width == inner.width && height == inner.height {
            return Ok(());
        }
        inner.width = width;
        inner.height = height;
        inner.config.width = width;
        inner.config.height = height;
        inner.surface.configure(&inner.device, &inner.config);

        let (texture, view) = create_target_texture(&inner.device, width, height);
        inner.target_texture = texture;
        inner.target_view = view;
        Ok(())
    }

    fn width(&self) -> u32 {
        self.inner.borrow().width
    }

    fn height(&self) -> u32 {
        self.inner.borrow().height
    }
}

impl RbGpuSurface {
    pub fn render_and_present(&self, scene: &Scene) -> Result<(), Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        let mut inner = self.inner.borrow_mut();

        let width = inner.width;
        let height = inner.height;

        let Inner {
            ref device,
            ref queue,
            ref mut renderer,
            ref surface,
            ref target_view,
            ref blit_pipeline,
            ref blit_bind_group_layout,
            ref blit_sampler,
            ..
        } = *inner;

        renderer
            .render_to_texture(
                device,
                queue,
                scene,
                target_view,
                &RenderParams {
                    base_color: vello::peniko::Color::TRANSPARENT,
                    width,
                    height,
                    antialiasing_method: vello::AaConfig::Area,
                },
            )
            .map_err(|e| {
                Error::new(
                    ruby.exception_runtime_error(),
                    format!("Vello render failed: {:?}", e),
                )
            })?;

        let output = surface.get_current_texture().map_err(|e| {
            Error::new(
                ruby.exception_runtime_error(),
                format!("Failed to get surface texture: {}", e),
            )
        })?;
        let output_view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blit_bind_group"),
            layout: blit_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(target_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(blit_sampler),
                },
            ],
        });

        let mut encoder = device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("blit_encoder"),
            });

        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blit_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &output_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            rpass.set_pipeline(blit_pipeline);
            rpass.set_bind_group(0, &bind_group, &[]);
            rpass.draw(0..3, 0..1);
        }

        queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

pub fn define_surface_class(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let class = module.define_class("GpuSurface", ruby.class_object())?;
    class.define_singleton_method("new", function!(RbGpuSurface::new, 1))?;
    class.define_method("resize", method!(RbGpuSurface::resize, 2))?;
    class.define_method("width", method!(RbGpuSurface::width, 0))?;
    class.define_method("height", method!(RbGpuSurface::height, 0))?;
    Ok(())
}
