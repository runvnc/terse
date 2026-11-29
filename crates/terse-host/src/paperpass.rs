//! The paper looks on the GPU (`paper.rs`): the screens are drawn into a
//! texture of the window's size (the light), and one full-screen pass
//! inks it on paper into the target, pixel by pixel, with the arithmetic
//! the software renderer uses (`paper::Sheets::ink_row`).

/// Most screens whose polarity the pass tells apart (the shell's, over the
/// whole window, then the machines' pictures in drawing order).
pub const MAX_RECTS: usize = 32;

const SHADER: &str = r#"
struct Params {
    size: vec2<u32>,
    look: u32,           // 1 pencil, 2 engraving
    count: u32,          // rects in use
    srgb_in: u32,        // the light texture decodes sRGB (its values are linear)
    srgb_out: u32,       // the target is sRGB: write linear light
    direct: u32,         // bit i: rect i is direct
    unit: f32,
    rects: array<vec4<f32>, 32>,  // x0, y0, x1, y1 (pixels)
    levels: array<vec4<u32>, 8>,  // rect i's paper level (paper::level): levels[i / 4][i % 4]
}

@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var light: texture_2d<f32>;
// The text (paper.rs TextMask): for each window row its first span and
// count in `spans`; a span is x0 | x1 << 16.
@group(0) @binding(2) var<storage, read> text_rows: array<u32>;
@group(0) @binding(3) var<storage, read> spans: array<u32>;

fn is_text(x: u32, y: u32) -> bool {
    let r = text_rows[y];
    let first = r & 0xFFFFFu;
    let count = r >> 20u;
    for (var i = 0u; i < count; i = i + 1u) {
        let s = spans[first + i];
        if x >= (s & 0xFFFFu) && x < (s >> 16u) {
            return true;
        }
    }
    return false;
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let xy = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(xy * 2.0 - 1.0, 0.0, 1.0);
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// The light at pixel (x, y), clamped to the window, as bytes / 255.
fn at(x: i32, y: i32) -> vec3<f32> {
    let q = vec2<i32>(clamp(x, 0, i32(p.size.x) - 1), clamp(y, 0, i32(p.size.y) - 1));
    var c = textureLoad(light, q, 0).rgb;
    if p.srgb_in != 0u {
        c = to_srgb(c);
    }
    return floor(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0 + 0.5) / 255.0;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let x = u32(pos.x);
    let y = u32(pos.y);
    let centre = pos.xy;
    var direct = false;
    var level = 0u;
    for (var i = 0u; i < p.count; i = i + 1u) {
        let r = p.rects[i];
        if centre.x >= r.x && centre.y >= r.y && centre.x < r.z && centre.y < r.w {
            direct = ((p.direct >> i) & 1u) != 0u;
            level = p.levels[i / 4u][i % 4u];
        }
    }
    var c: vec3<f32>;
    let text = is_text(x, y);
    if p.look == 1u && !text {
        let w = paper_sheet_wobble(x, y, p.unit);
        let s = vec2<f32>(f32(x), f32(y)) + w;
        let f = floor(s);
        let t = s - f;
        let ix = i32(f.x);
        let iy = i32(f.y);
        let a = at(ix, iy);
        let b = at(ix + 1, iy);
        let cc = at(ix, iy + 1);
        let d = at(ix + 1, iy + 1);
        let top = a + (b - a) * t.x;
        let bottom = cc + (d - cc) * t.x;
        c = top + (bottom - top) * t.y;
    } else {
        c = at(i32(x), i32(y));
    }
    let paper = paper_sheet_colour(x, y, p.unit);
    var take = paper_sheet_take(p.look, x, y, p.unit);
    if text {
        take = 1.0;
    }
    var out = paper_ink(p.look, direct, level, c, paper, take);
    out = floor(clamp(out, vec3<f32>(0.0), vec3<f32>(1.0)) * 255.0 + 0.5) / 255.0;
    if p.srgb_out != 0u {
        out = to_linear(out);
    }
    return vec4<f32>(out, 1.0);
}
"#;

pub struct PaperPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    params: wgpu::Buffer,
    format: wgpu::TextureFormat,
    /// The light: its size, view and the bind group that reads it.
    light: Option<((u32, u32), wgpu::TextureView, wgpu::BindGroup)>,
    /// The text mask's rows and spans.
    text_rows: wgpu::Buffer,
    spans: wgpu::Buffer,
}

/// The tallest window and the most text spans the pass takes (more spans
/// are inked as drawing).
const MAX_ROWS: u64 = 8192;
const MAX_SPANS: usize = 1 << 18;

impl PaperPass {
    pub fn new(shaders: &crate::renderer::Shaders, format: wgpu::TextureFormat) -> Self {
        let device = shaders.device();
        let shader = shaders.module("paper", || format!("{}{SHADER}", crate::paper::wgsl()));
        let storage = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("paper"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                storage(2),
                storage(3),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("paper"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("paper"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let params = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("paper"),
            size: 32 + 16 * MAX_RECTS as u64 + 4 * MAX_RECTS as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let text_rows = buffer("paper text rows", 4 * MAX_ROWS);
        let spans = buffer("paper text spans", 4 * MAX_SPANS as u64);
        PaperPass { pipeline, layout, params, format, light: None, text_rows, spans }
    }

    /// The light texture for a window of `size` (made once per size): what
    /// the screens are drawn into.
    pub fn light(&mut self, device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
        if self.light.as_ref().is_none_or(|l| l.0 != size) {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("paper light"),
                size: wgpu::Extent3d { width: size.0.max(1), height: size.1.max(1), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("paper"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.params.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 2, resource: self.text_rows.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 3, resource: self.spans.as_entire_binding() },
                ],
            });
            self.light = Some((size, view, group));
        }
        self.light.as_ref().unwrap().1.clone()
    }

    /// Inks the light on paper into `target` (`size` pixels). `rects`: the
    /// screens' rectangles (pixels, x0 y0 x1 y1) in drawing order, each with
    /// whether it is direct; a later one wins where they overlap.
    pub fn draw(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        paper: crate::paper::Paper,
        rects: &[([f32; 4], (bool, u8))],
        text: &crate::paper::TextMask,
    ) {
        let Some((_, _, group)) = &self.light else { return };
        let mut b = Vec::with_capacity(32 + 16 * MAX_RECTS);
        let n = rects.len().min(MAX_RECTS);
        let direct = rects.iter().take(n).enumerate().fold(0u32, |m, (i, r)| m | (r.1.0 as u32) << i);
        let srgb = self.format.is_srgb() as u32;
        for v in [size.0, size.1, paper.code(), n as u32, srgb, srgb, direct] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&crate::paper::unit(size.0, size.1).to_le_bytes());
        for i in 0..MAX_RECTS {
            let r = rects.get(i).map_or([0.0; 4], |r| r.0);
            for v in r {
                b.extend_from_slice(&v.to_le_bytes());
            }
        }
        for i in 0..MAX_RECTS {
            let l = rects.get(i).map_or(0u32, |r| r.1.1 as u32);
            b.extend_from_slice(&l.to_le_bytes());
        }
        queue.write_buffer(&self.params, 0, &b);
        let (mut rows, mut spans) = (Vec::with_capacity(size.1 as usize * 4), Vec::new());
        for y in 0..(size.1 as usize).min(MAX_ROWS as usize) {
            let first = spans.len() / 4;
            let row = text.rows.get(y).map_or(&[][..], |r| &r[..]);
            let n = row.len().min(MAX_SPANS - first).min(0xFFF);
            for &(a, b) in &row[..n] {
                spans.extend_from_slice(&(a.min(0xFFFF) | b.min(0xFFFF) << 16).to_le_bytes());
            }
            rows.extend_from_slice(&((first as u32 & 0xFFFFF) | (n as u32) << 20).to_le_bytes());
        }
        queue.write_buffer(&self.text_rows, 0, &rows);
        if !spans.is_empty() {
            queue.write_buffer(&self.spans, 0, &spans);
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("paper"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
}
