//! The core's composition on the GPU (DEVICES.md 7.1, "On the GPU"): each
//! layer a texture, sent only where its damage says it changed, and the
//! frame stacked from the textures every draw, in the same order and with
//! the same premultiplied blending as the CPU path (`compose`), which stays
//! the fallback (headless runs by default, systems without a GPU, builds
//! without the feature `gpu`). The core still does not know what a layer
//! holds: a texture is a picture, drawn at the place and size the
//! compositor gives it.
//!
//! What is drawn is a list of quads, bottom to top, each a texture into a
//! rectangle of the frame, cut to a clip rectangle:
//!
//! - a picture the core made on the CPU (a scene, the phosphor tube, a
//!   plate, the consent prompt): opaque;
//! - a machine's layers: an opaque black rectangle, then each layer over
//!   it, premultiplied (`src + dst × (1 − src alpha)`), at its size (a
//!   texel a pixel, nearest) or, while a new size settles, scaled into the
//!   new rectangle (bilinear).
//!
//! Textures are BGRA8 (`Bgra8Unorm`): a layer's u32 `0xAARRGGBB`,
//! little-endian, is its bytes as they are; nothing is converted.

#[cfg(not(feature = "gpu"))]
/// No GPU in this build (feature `gpu`).
pub enum Gpu {}

#[cfg(not(feature = "gpu"))]
impl Gpu {
    pub fn name(&self) -> &str {
        match *self {}
    }

    pub fn warm(&self, _size: (u32, u32)) -> Result<(), String> {
        match *self {}
    }
}

#[cfg(feature = "gpu")]
pub use imp::*;

#[cfg(feature = "gpu")]
mod imp {
    use std::cell::RefCell;

    use terse_host::soft::base::IRect;

    /// A texture and its bind group.
    pub struct Tex {
        texture: wgpu::Texture,
        bind: wgpu::BindGroup,
        pub size: (u32, u32),
    }

    /// How a quad is drawn.
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Mode {
        /// A picture made on the CPU (XRGB): opaque.
        Opaque,
        /// A layer (premultiplied) over what is below, a texel a pixel.
        Over,
        /// A layer over what is below, scaled (bilinear).
        OverScaled,
        /// Opaque black (under a machine's layers).
        Black,
    }

    impl Mode {
        fn code(self) -> f32 {
            match self {
                Mode::Opaque => 0.0,
                Mode::Over => 1.0,
                Mode::OverScaled => 2.0,
                Mode::Black => 3.0,
            }
        }
    }

    /// One quad: a texture (None: black) into `dest` (frame pixels), cut
    /// to `clip`.
    pub struct Quad<'a> {
        pub tex: Option<&'a Tex>,
        pub mode: Mode,
        pub dest: IRect,
        pub clip: IRect,
    }

    const SHADER: &str = r#"
struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) mode: f32,
};

@vertex
fn vs(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) mode: f32) -> VOut {
    var o: VOut;
    o.pos = vec4<f32>(pos, 0.0, 1.0);
    o.uv = uv;
    o.mode = mode;
    return o;
}

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var near: sampler;
@group(0) @binding(2) var lin: sampler;

@fragment
fn fs(i: VOut) -> @location(0) vec4<f32> {
    let n = textureSample(tex, near, i.uv);
    let l = textureSample(tex, lin, i.uv);
    if i.mode < 0.5 {
        return vec4<f32>(n.rgb, 1.0);
    }
    if i.mode < 1.5 {
        return n;
    }
    if i.mode < 2.5 {
        return l;
    }
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}
"#;

    /// The frame's format: BGRA, not sRGB (the values are blended as the
    /// CPU path blends them, as stored).
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8Unorm;

    /// Floats per vertex: position, texture coordinates, mode.
    const VERTEX: usize = 5;

    pub struct Gpu {
        pub device: wgpu::Device,
        pub queue: wgpu::Queue,
        /// The adapter's name and backend.
        name: String,
        pipeline: wgpu::RenderPipeline,
        layout: wgpu::BindGroupLayout,
        near: wgpu::Sampler,
        lin: wgpu::Sampler,
        /// A texture for quads that sample nothing.
        blank: Tex,
        vertices: RefCell<Option<(wgpu::Buffer, u64)>>,
        /// The offscreen frame (headless).
        target: RefCell<Option<(wgpu::Texture, (u32, u32))>>,
        /// The format the frame is drawn in.
        pub format: wgpu::TextureFormat,
    }

    /// An adapter and its device: a hardware one, else a software one
    /// (`software`: may it be one).
    pub async fn device(
        instance: &wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
        software: bool,
    ) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface,
            ..Default::default()
        };
        let adapter = match instance.request_adapter(&options).await {
            Ok(a) => a,
            Err(_) if software => instance
                .request_adapter(&wgpu::RequestAdapterOptions { force_fallback_adapter: true, ..options })
                .await
                .map_err(|e| format!("no graphics adapter: {e}"))?,
            Err(e) => return Err(format!("no graphics adapter: {e}")),
        };
        if !software && adapter.get_info().device_type == wgpu::DeviceType::Cpu {
            return Err(format!("no graphics adapter but a software one ({})", adapter.get_info().name));
        }
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor::default()).await.map_err(|e| format!("cannot open graphics device: {e}"))?;
        Ok((adapter, device, queue))
    }

    impl Gpu {
        /// The adapter's name and backend.
        pub fn name(&self) -> &str {
            &self.name
        }

        /// A GPU for drawing offscreen (headless, screenshots, tests).
        /// `software`: a software adapter will do.
        pub fn headless(software: bool) -> Result<Gpu, String> {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
            let (adapter, device, queue) = pollster::block_on(device(&instance, None, software))?;
            Ok(Gpu::new(&adapter, device, queue, FORMAT))
        }

        /// A GPU on `device`, drawing frames in `format` (not sRGB).
        pub fn new(adapter: &wgpu::Adapter, device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Gpu {
            let info = adapter.get_info();
            let name = format!("{} ({:?})", info.name, info.backend);
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("compose"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
            let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            };
            let sampler_entry = |binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("compose"),
                entries: &[tex_entry(0), sampler_entry(1), sampler_entry(2)],
            });
            let pipeline_layout =
                device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("compose"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
            let attributes = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32];
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("compose"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: (VERTEX * 4) as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &attributes,
                    })],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
            let clamp = wgpu::AddressMode::ClampToEdge;
            let sampler = |filter| {
                device.create_sampler(&wgpu::SamplerDescriptor {
                    label: Some("compose"),
                    address_mode_u: clamp,
                    address_mode_v: clamp,
                    address_mode_w: clamp,
                    mag_filter: filter,
                    min_filter: filter,
                    ..Default::default()
                })
            };
            let near = sampler(wgpu::FilterMode::Nearest);
            let lin = sampler(wgpu::FilterMode::Linear);
            let blank = make_texture(&device, &layout, &near, &lin, (1, 1));
            Gpu { device, queue, name, pipeline, layout, near, lin, blank, vertices: RefCell::new(None), target: RefCell::new(None), format }
        }

        /// Readies the GPU for frames of `size` (at start, before the first
        /// frame): the pipeline built and run once, and a frame's worth of
        /// pixels sent, so that the first frame does not pay for them.
        pub fn warm(&self, size: (u32, u32)) -> Result<(), String> {
            let tex = self.texture(size);
            let zero = vec![0u32; (size.0 * size.1) as usize];
            self.upload(&tex, &zero, size.0 as usize, IRect::of_size(size));
            let q = [Quad { tex: Some(&tex), mode: Mode::Over, dest: IRect::of_size(size), clip: IRect::of_size(size) }];
            self.draw_offscreen(size, &q)
        }

        /// A texture of `size` pixels, transparent black until sent (wgpu
        /// clears a texture before its first use).
        pub fn texture(&self, size: (u32, u32)) -> Tex {
            make_texture(&self.device, &self.layout, &self.near, &self.lin, size)
        }

        /// Sends `r` (texture pixels) of `pixels`, rows `stride` pixels apart
        /// and starting at the texture's (0, 0), to `tex`.
        pub fn upload(&self, tex: &Tex, pixels: &[u32], stride: usize, r: IRect) {
            let r = r.intersect(&IRect::of_size(tex.size));
            if r.is_empty() {
                return;
            }
            // SAFETY: u32s viewed as their bytes.
            let bytes = unsafe { std::slice::from_raw_parts(pixels.as_ptr() as *const u8, pixels.len() * 4) };
            self.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x: r.x0 as u32, y: r.y0 as u32, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: ((r.y0 as usize * stride + r.x0 as usize) * 4) as u64,
                    bytes_per_row: Some(stride as u32 * 4),
                    rows_per_image: None,
                },
                wgpu::Extent3d { width: r.width() as u32, height: r.height() as u32, depth_or_array_layers: 1 },
            );
        }

        /// Draws `quads`, bottom to top, over black, into `view` (a frame
        /// of `viewport` pixels; the quads are placed in those pixels, so a
        /// view of another size shows the frame scaled).
        pub fn draw(&self, view: &wgpu::TextureView, viewport: (u32, u32), quads: &[Quad], target_size: (u32, u32)) {
            let (vw, vh) = (viewport.0.max(1) as f32, viewport.1.max(1) as f32);
            let ndc = |x: i32, y: i32| (x as f32 / vw * 2.0 - 1.0, 1.0 - y as f32 / vh * 2.0);
            let mut v: Vec<f32> = Vec::with_capacity(quads.len() * 6 * VERTEX);
            for q in quads {
                let (x0, y0) = ndc(q.dest.x0, q.dest.y0);
                let (x1, y1) = ndc(q.dest.x1, q.dest.y1);
                let m = q.mode.code();
                for (x, y, u, t) in [(x0, y0, 0.0, 0.0), (x1, y0, 1.0, 0.0), (x0, y1, 0.0, 1.0), (x0, y1, 0.0, 1.0), (x1, y0, 1.0, 0.0), (x1, y1, 1.0, 1.0)] {
                    v.extend_from_slice(&[x, y, u, t, m]);
                }
            }
            let bytes = (v.len() * 4) as u64;
            let mut vertices = self.vertices.borrow_mut();
            if vertices.as_ref().is_none_or(|(_, n)| *n < bytes.max(4)) {
                let size = bytes.max(4096).next_power_of_two();
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("compose quads"),
                    size,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                *vertices = Some((buffer, size));
            }
            let (buffer, _) = vertices.as_ref().unwrap();
            if bytes > 0 {
                // SAFETY: f32s viewed as their bytes.
                self.queue.write_buffer(buffer, 0, unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, bytes as usize) });
            }
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("compose") });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("compose"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(&self.pipeline);
                pass.set_vertex_buffer(0, buffer.slice(..));
                // The clip in the target's pixels.
                let (sx, sy) = (target_size.0 as f32 / vw, target_size.1 as f32 / vh);
                let whole = IRect::of_size(target_size);
                for (i, q) in quads.iter().enumerate() {
                    let c = q.clip.intersect(&q.dest);
                    let c = IRect::new(
                        (c.x0 as f32 * sx).floor() as i32,
                        (c.y0 as f32 * sy).floor() as i32,
                        (c.x1 as f32 * sx).ceil() as i32,
                        (c.y1 as f32 * sy).ceil() as i32,
                    )
                    .intersect(&whole);
                    if c.is_empty() {
                        continue;
                    }
                    pass.set_scissor_rect(c.x0 as u32, c.y0 as u32, c.width() as u32, c.height() as u32);
                    pass.set_bind_group(0, &q.tex.unwrap_or(&self.blank).bind, &[]);
                    let first = (i * 6) as u32;
                    pass.draw(first..first + 6, 0..1);
                }
            }
            self.queue.submit([encoder.finish()]);
        }

        /// Draws `quads` into the offscreen frame and waits for the GPU.
        pub fn draw_offscreen(&self, viewport: (u32, u32), quads: &[Quad]) -> Result<(), String> {
            let mut target = self.target.borrow_mut();
            if target.as_ref().is_none_or(|(_, s)| *s != viewport) {
                let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("compose frame"),
                    size: wgpu::Extent3d { width: viewport.0.max(1), height: viewport.1.max(1), depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                *target = Some((texture, viewport));
            }
            let view = target.as_ref().unwrap().0.create_view(&wgpu::TextureViewDescriptor::default());
            drop(target);
            self.draw(&view, viewport, quads, viewport);
            self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            Ok(())
        }

        /// The offscreen frame read back: XRGB, rows top to bottom.
        pub fn read_frame(&self) -> Result<Vec<u32>, String> {
            let target = self.target.borrow();
            let Some((texture, (w, h))) = &*target else { return Ok(Vec::new()) };
            let (w, h) = (*w, *h);
            let padded = (w * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("compose readback"),
                size: (padded * h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            encoder.copy_texture_to_buffer(
                texture.as_image_copy(),
                wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: None } },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            self.queue.submit([encoder.finish()]);
            let slice = buffer.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| {});
            self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            let data = slice.get_mapped_range().map_err(|e| e.to_string())?;
            let bgra = self.format == wgpu::TextureFormat::Bgra8Unorm;
            let mut out = Vec::with_capacity((w * h) as usize);
            for row in data.chunks(padded as usize).take(h as usize) {
                for p in row[..(w * 4) as usize].chunks_exact(4) {
                    let (r, g, b) = if bgra { (p[2], p[1], p[0]) } else { (p[0], p[1], p[2]) };
                    out.push((r as u32) << 16 | (g as u32) << 8 | b as u32);
                }
            }
            Ok(out)
        }
    }

    fn make_texture(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, near: &wgpu::Sampler, lin: &wgpu::Sampler, size: (u32, u32)) -> Tex {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("compose layer"),
            size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("compose layer"),
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(near) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(lin) },
            ],
        });
        Tex { texture, bind, size }
    }
}
