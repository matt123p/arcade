use crate::solitaire::{
    art::{self, Fonts},
    theme::Theme,
};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Vec2, Vec3, vec2, vec3};
use wgpu::{self as gpu, util::DeviceExt};

pub const WIDTH: f32 = 124.;
pub const HEIGHT: f32 = 168.;
const TILT: f32 = 0.405;
pub const THICK: f32 = 1.7;
const SAMPLE_COUNT: u32 = 4;

#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub xy: Vec2,
    pub z: f32,
    pub angle: f32,
    pub roll: f32,
}

impl Pose {
    pub fn center(self) -> Vec2 {
        self.xy - vec2(0., self.z * TILT.sin())
    }
    pub fn mix(self, b: Self, t: f32) -> Self {
        Self {
            xy: self.xy.lerp(b.xy, t),
            z: self.z + (b.z - self.z) * t,
            angle: self.angle + (b.angle - self.angle) * t,
            roll: self.roll + (b.roll - self.roll) * t,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
    tint: [f32; 4],
    kind: i32,
}

const VERTEX_BUFFER_BYTES: u64 = 12_000_000;

#[derive(Default)]
pub struct Layers {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    pub golf: Option<crate::golf::world::World>,
    pub has_relief: bool,
    pub pinball: Option<usize>,
    pub transition: [f32; 2],
    // Draw ranges are contiguous in submission order.
    overlay: Option<usize>,
    pub popup: Option<[f32; 4]>,
    pub ascent: Option<usize>,
    pub hide_home: bool,
    pub about: bool,
}

pub struct Scene {
    pub layers: Layers,
    vertices: Vec<Vertex>,
    level_depth: bool,
    playfield_lights: Vec<[Vertex; 4]>,
    extent: Vec2,
    theme: Theme,
    back_time: Option<f32>,
}

pub fn extent(w: u32, h: u32) -> Vec2 {
    let size = vec2(w as f32, h as f32);
    size / (size.x / 1200.).min(size.y / 800.)
}

impl Scene {
    pub fn new(w: u32, h: u32, theme: Theme, back_time: Option<f32>) -> Self {
        let sky = theme.palette().sky;
        let channel = |shift: u32| ((sky >> shift) & 255) as f32 / 255.;
        let mut s = Self {
            layers: Default::default(),
            vertices: Vec::with_capacity(32000),
            level_depth: false,
            playfield_lights: vec![],
            extent: extent(w, h),
            theme,
            back_time,
        };
        s.flat(
            vec2(600., 400.),
            s.extent,
            -200.,
            Vec2::ZERO,
            Vec2::ONE,
            [
                channel(16),
                channel(8),
                channel(0),
                if theme == Theme::Night { 0. } else { 0.65 },
            ],
            -2,
        );
        if let Some(t) = back_time {
            s.forest_lights(t);
        }
        s
    }

    fn vertex(&self, pos: Vec3, uv: Vec2, tint: [f32; 4], kind: i32) -> Vertex {
        // Orthographic camera looking down and toward the far edge of the table.
        let (sin, cos) = TILT.sin_cos();
        let screen = vec2(pos.x - 600., (pos.y - 400. / cos) * cos - pos.z * sin);
        let ndc = screen * vec2(2., -2.) / self.extent;
        let depth = 0.5 - ((pos.y - 400. / cos) * sin + pos.z * cos) / 3000.;
        Vertex {
            position: [ndc.x, ndc.y, depth],
            uv: uv.into(),
            tint,
            kind,
        }
    }

    fn quad(&mut self, [a, b, c, d]: [Vertex; 4]) {
        // The shared pipeline writes depth even in the transparent
        // corners of a glow. Draw playfield lights after the solid parts
        // so a flashing sling or shield cannot cut holes in a flipper.
        if self.level_depth && self.layers.overlay.is_none() && matches!(a.kind, -9 | -32) {
            self.playfield_lights.push([a, b, c, d]);
        } else {
            self.vertices.extend([a, b, c, a, c, d]);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn flat(
        &mut self,
        xy: Vec2,
        size: Vec2,
        z: f32,
        uv0: Vec2,
        uv1: Vec2,
        color: [f32; 4],
        kind: i32,
    ) {
        let vs = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|f| {
            let v = xy + size * (f - 0.5);
            let pos = vec3(v.x, (v.y + z * TILT.sin()) / TILT.cos(), z);
            let mut vertex = self.vertex(pos, uv0 + f * (uv1 - uv0), color, kind);
            // On a level playfield, decals and lamps must use the same
            // depth convention as the solid meshes, even at the apron.
            if self.level_depth {
                vertex.position[2] = 0.5 - z / 3000.;
            }
            vertex
        });
        self.quad(vs);
    }

    pub fn arcade(w: u32, h: u32, circuit: bool) -> Self {
        Self::arcade_scene(w, h, circuit, false)
    }
    pub fn pinball(w: u32, h: u32) -> Self {
        Self::arcade_scene(w, h, true, true)
    }
    fn arcade_scene(w: u32, h: u32, circuit: bool, level_depth: bool) -> Self {
        let mut s = Self {
            layers: Default::default(),
            vertices: Vec::with_capacity(64000),
            level_depth,
            playfield_lights: vec![],
            extent: extent(w, h),
            theme: Theme::Night,
            back_time: None,
        };
        s.flat(
            vec2(600., 400.),
            s.extent,
            -300.,
            Vec2::ZERO,
            Vec2::ONE,
            [0.046, 0.07, 0.13, 1.],
            -1,
        );
        if circuit {
            s.flat(
                vec2(600., 400.),
                vec2(1200., 800.),
                -100.,
                Vec2::ZERO,
                Vec2::ONE,
                [1.; 4],
                -7,
            );
        } else {
            s.controls(false);
        }
        s
    }

    pub fn about(w: u32, h: u32) -> Self {
        let mut scene = Self::arcade(w, h, false);
        // The about page is a single, opaque control texture.
        scene.layers.about = true;
        scene
    }

    pub fn flat_arcade(w: u32, h: u32) -> Self {
        let mut s = Self::arcade(w, h, true);
        // Screen-space layers behind the playfield, independent of table tilt.
        for v in &mut s.vertices {
            v.position[2] = 0.8;
        }
        s
    }

    pub fn neon(w: u32, h: u32, min: Vec2, max: Vec2, index: u32, palette: u32, time: f32) -> Self {
        let mut s = Self::flat_arcade(w, h);
        s.quad([Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|uv| {
            let p = min + (max - min) * uv;
            let ndc = (p - vec2(600., 400.)) * vec2(2., -2.) / s.extent;
            Vertex {
                position: [ndc.x, ndc.y, 0.65],
                uv: uv.into(),
                tint: [time, palette as f32, 0., 0.],
                kind: -11 - index as i32,
            }
        }));
        s
    }

    #[cfg(test)]
    pub fn fits_vertex_buffer(&self) -> bool {
        std::mem::size_of_val(self.vertices.as_slice()) as u64 <= VERTEX_BUFFER_BYTES
    }

    // Orthographic mesh vertices. XY is in screen units, Z is distance toward the camera.
    pub fn triangle(&mut self, points: [Vec3; 3], rgba: [f32; 4]) {
        self.relief_triangle(points, [rgba; 3], [0.; 3]);
    }

    // Solid triangles use the spare UV channel for height above the board.
    pub fn relief_triangle(&mut self, points: [Vec3; 3], colors: [[f32; 4]; 3], heights: [f32; 3]) {
        self.layers.has_relief |= heights.iter().any(|&h| h > 0.);
        let verts = [0, 1, 2].map(|i| {
            let v = points[i];
            let p = (v.truncate() - vec2(600., 400.)) * vec2(2., -2.) / self.extent;
            Vertex {
                position: [p.x, p.y, 0.5 - v.z / 3000.],
                uv: [heights[i], 0.],
                tint: colors[i],
                kind: -35,
            }
        });
        self.vertices.extend(verts);
    }

    // A luminous vector segment. In local coordinates the core has radius
    // one, with room around both round caps for the phosphor glow.
    pub fn beam(&mut self, a: Vec2, b: Vec2, width: f32, z: f32, rgb: u32) {
        let radius = width * 0.5;
        let half = a.distance(b) * 0.5 / radius;
        let axis = (b - a).try_normalize().unwrap_or(Vec2::X);
        let center = (a + b) * 0.5;
        let mut tint = crate::model::color(rgb, 1.);
        tint[3] = half;
        self.quad([(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, y)| {
            let uv = vec2(x * (half + 8.), y * 8.);
            let p = center + axis.rotate(uv) * radius;
            let ndc = (p - vec2(600., 400.)) * vec2(2., -2.) / self.extent;
            Vertex {
                position: [ndc.x, ndc.y, 0.5 - z / 3000.],
                uv: uv.into(),
                tint,
                kind: -32,
            }
        }));
    }

    // Reposition launcher thumbnails authored on the same logical baseline.
    pub fn thumbnail(&mut self, center: Vec2, scale: f32, draw: impl FnOnce(&mut Self)) {
        let first = self.vertices.len();
        draw(self);
        let shift = vec2(2., -2.) / self.extent;
        let origin = (vec2(center.x, 380.) - vec2(600., 400.)) * shift;
        let dest = (center - vec2(600., 400.)) * shift;
        for v in &mut self.vertices[first..] {
            if v.kind == -35 {
                v.uv[0] *= scale;
            }
            v.position[0] = dest.x + (v.position[0] - origin.x) * scale;
            v.position[1] = dest.y + (v.position[1] - origin.y) * scale;
        }
    }

    // Hide objects entering or leaving the 1200-unit playfield on wide screens.
    pub fn mask_sides(&mut self) {
        let width = (self.extent.x - 1200.) / 2.;
        if width > 0. {
            for x in [-width / 2., 1200. + width / 2.] {
                self.flat(
                    vec2(x, 400.),
                    vec2(width, 800.),
                    600.,
                    Vec2::ZERO,
                    Vec2::ONE,
                    [0.046, 0.07, 0.13, 1.],
                    -1,
                );
            }
        }
    }

    pub fn circuit_piece(&mut self, center: Vec2, size: Vec2) {
        let canvas = vec2(1200., 800.);
        self.flat(
            center,
            size,
            -99.,
            (center - size * 0.5) / canvas,
            (center + size * 0.5) / canvas,
            [1.; 4],
            -7,
        );
    }

    pub fn demo_banner(&mut self) {
        let size = vec2(crate::demo::WIDTH as f32, crate::demo::HEIGHT as f32);
        self.badge(vec2(600., 800. - size.y * 0.5), size, -34);
    }
    pub fn fps(&mut self) {
        let size = vec2(crate::fps::WIDTH as f32, crate::fps::HEIGHT as f32);
        let corner = vec2(600., 400.) + self.extent * 0.5 - Vec2::splat(12.);
        self.badge(corner - size * 0.5, size, -33);
    }
    fn badge(&mut self, center: Vec2, size: Vec2, kind: i32) {
        let first = self.vertices.len();
        self.flat(center, size, 0., Vec2::ZERO, Vec2::ONE, [1.; 4], kind);
        for v in &mut self.vertices[first..] {
            v.position[2] = 0.;
        }
    }

    pub fn controls(&mut self, front: bool) {
        if front {
            self.playfield_lights
                .sort_by(|a, b| b[0].position[2].total_cmp(&a[0].position[2]));
            for [a, b, c, d] in self.playfield_lights.drain(..) {
                self.vertices.extend([a, b, c, a, c, d]);
            }
            self.layers.overlay = Some(self.vertices.len());
        }
        self.flat(
            vec2(600., 400.),
            vec2(1200., 800.),
            if front { 400. } else { -100. },
            Vec2::ZERO,
            Vec2::ONE,
            [1.; 4],
            -3,
        );
    }

    // Animate pieces of a cached HUD independently in screen coordinates.
    pub fn overlay_piece(&mut self, rect: [f32; 4], shift: Vec2, scale: f32, alpha: f32) {
        if alpha <= 0. || scale <= 0. {
            return;
        }
        let [x, y, w, h] = rect;
        let center = vec2(x + w * 0.5, y + h * 0.5);
        self.quad(
            [
                vec2(x, y),
                vec2(x + w, y),
                vec2(x + w, y + h),
                vec2(x, y + h),
            ]
            .map(|p| {
                let xy = center + (p - center) * scale + shift - vec2(600., 400.);
                Vertex {
                    position: [
                        (2. * xy.x) / self.extent.x,
                        (-2. * xy.y) / self.extent.y,
                        0.26,
                    ],
                    uv: (p / vec2(1200., 800.)).into(),
                    tint: [alpha; 4],
                    kind: -3,
                }
            }),
        );
    }

    // Shared shader inputs for the printed deck and the selected thumbnail.
    fn back_params(theme: Theme, light: f32, time: f32) -> [f32; 4] {
        [light, theme.index() as f32, 0., time]
    }

    pub fn preview_back(&mut self, theme: Theme, time: f32) {
        use crate::solitaire::ui::{THUMB_ANGLE, THUMB_OFFSET, THUMB_SCALE, tile_center};
        let center = tile_center(theme) + THUMB_OFFSET;
        let rotation = glam::Mat2::from_angle(THUMB_ANGLE.to_radians());
        let params = Self::back_params(theme, 1., time);
        let z = 401.;
        let points = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|uv| {
            let xy = center + rotation * ((uv - 0.5) * vec2(300., 420.) * THUMB_SCALE);
            let pos = vec3(xy.x, (xy.y + z * TILT.sin()) / TILT.cos(), z);
            self.vertex(pos, uv, params, -6)
        });
        self.quad(points);
    }

    // These lights share the plane of the painted background. Later layers
    // (cards, cars and controls) occlude them normally.
    pub fn light(&mut self, p: Vec2, radius: f32, z: f32, rgb: u32, strength: f32) {
        self.flat(
            p,
            Vec2::splat(2. * radius),
            z,
            -Vec2::ONE,
            Vec2::ONE,
            crate::model::color(rgb, strength),
            -9,
        );
    }

    fn forest_lights(&mut self, t: f32) {
        let mut rng = fastrand::Rng::with_seed(151);
        for i in 0..54 {
            let u = i as f32;
            let phase = u * 2.4 + t * (1. + (i % 3) as f32);
            let glow = (0.5 + 0.5 * phase.cos()).powi(3);
            let mut uv = vec2(rng.f32(), 0.15 + rng.f32() * 0.61);
            let low = uv.y > 0.49;
            if low {
                uv += vec2((t + u).sin(), (t - u).cos()) * 0.009;
            }
            let p = vec2(600., 400.) + (uv - 0.5) * self.extent;
            let hue = if low { 0xffec93 } else { 0xd4faff };
            self.light(p, 9., -155., hue, 0.11 * glow);
            self.light(p, 2.4, -154., hue, 0.44 * glow);
        }
    }

    pub fn glow(&mut self, xy: Vec2, z: f32, color: [f32; 4]) {
        let size = vec2(WIDTH, HEIGHT) + 16.;
        self.flat(xy, size, z, -size * 0.5, size * 0.5, color, -5);
    }

    pub fn shadow(&mut self, pose: Pose, lift: f32) {
        let size = vec2(WIDTH, HEIGHT) + 90.;
        let blur = 5. + lift * 0.28;
        let xy = pose.center() + vec2(1.5 + lift * 0.13, 3. + lift * 0.47);
        self.flat(
            xy,
            size,
            pose.z - lift - THICK * 0.51,
            -size * 0.5,
            size * 0.5,
            [blur, 0., 0., 0.47 / (1. + lift * 0.018)],
            -4,
        );
    }

    pub fn card(&mut self, pose: Pose, id: u8, index_scale: f32) {
        let rotation = Mat3::from_rotation_z(pose.roll) * Mat3::from_rotation_y(pose.angle);
        let center = vec3(pose.xy.x, pose.xy.y / TILT.cos(), pose.z);
        let half = vec2(WIDTH, HEIGHT / TILT.cos()) * 0.5;
        let normal = rotation * Vec3::Z;
        let sign = if normal.dot(vec3(0., TILT.sin(), TILT.cos())) > 0. {
            1.
        } else {
            -1.
        };
        let light = vec3(-0.35, -0.3, 0.89);
        let diffuse = 0.66 + 0.39 * (normal * sign).dot(light).max(0.);
        let face = if sign > 0. { id as i32 } else { 52 };
        // Offset the lighting by table position, never by the identity of a hidden card.
        let tint = if face == 52 {
            let phase = self
                .back_time
                .map_or(-1., |time| time + pose.xy.x * 0.013 + pose.xy.y * 0.048);
            Self::back_params(self.theme, diffuse, phase)
        } else {
            [diffuse, diffuse, diffuse, index_scale]
        };
        let top = |v: Vec2| {
            self.vertex(
                center + rotation * v.extend(THICK * 0.5 * sign),
                v * vec2(sign, 1.) / (2. * half) + 0.5,
                tint,
                face,
            )
        };
        let mid = top(Vec2::ZERO);
        let radius = 8.;
        let mut rim = Vec::with_capacity(32);
        for quarter in 0..4 {
            let a = quarter as f32 * std::f32::consts::FRAC_PI_2;
            let corner =
                (half - radius) * Vec2::from_angle(a + std::f32::consts::FRAC_PI_4).signum();
            for step in 0..=6 {
                let n = Vec2::from_angle(a + step as f32 * std::f32::consts::FRAC_PI_2 / 6.);
                let v = corner + radius * n;
                let edge = (rotation * n.extend(0.)).dot(light) * 0.35 + 0.64;
                let side = |z| {
                    self.vertex(
                        center + rotation * v.extend(z),
                        Vec2::ZERO,
                        [edge, edge * 0.935, edge * 0.80, 1.],
                        -1,
                    )
                };
                rim.push((top(v), side(-THICK * 0.5), side(THICK * 0.5)));
            }
        }
        for i in 0..rim.len() {
            let (a, b, c) = rim[i];
            let (d, e, f) = rim[(i + 1) % rim.len()];
            self.vertices.extend([mid, a, d]);
            self.quad([b, c, f, e]);
        }
    }
}

pub struct Gpu {
    pub device: gpu::Device,
    pub queue: gpu::Queue,
    pipe: gpu::RenderPipeline,
    relief: gpu::Buffer,
    bindings: gpu::BindGroup,
    controls: gpu::Texture,
    circuit: gpu::Texture,
    demo: gpu::Texture,
    fps: gpu::Texture,
    atlas: gpu::Texture,
    loaded: Option<Theme>,
    buffer: gpu::Buffer,
    color: gpu::TextureView,
    depth: gpu::TextureView,
    pub format: gpu::TextureFormat,
    pub fonts: Fonts,
    pub prompts: crate::prompts::Prompts,
}

pub(crate) fn texture(
    size: [u32; 3],
    format: gpu::TextureFormat,
    usage: gpu::TextureUsages,
) -> gpu::TextureDescriptor<'static> {
    gpu::TextureDescriptor {
        label: None,
        size: gpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: size[2],
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: gpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    }
}

fn targets(
    device: &gpu::Device,
    w: u32,
    h: u32,
    format: gpu::TextureFormat,
) -> (gpu::TextureView, gpu::TextureView) {
    let make = |fmt| {
        let mut desc = texture([w, h, 1], fmt, gpu::TextureUsages::RENDER_ATTACHMENT);
        desc.sample_count = SAMPLE_COUNT;
        device
            .create_texture(&desc)
            .create_view(&Default::default())
    };
    (make(format), make(gpu::TextureFormat::Depth32Float))
}

impl Gpu {
    pub async fn new(
        instance: &gpu::Instance,
        surface: Option<&gpu::Surface<'_>>,
        w: u32,
        h: u32,
    ) -> Self {
        use gpu::*;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .expect("No compatible 3D graphics adapter");
        let limits = if adapter.get_info().backend == Backend::Gl {
            Limits {
                max_color_attachments: 1,
                ..Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())
            }
        } else {
            Limits::default()
        };
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    required_limits: limits,
                    ..Default::default()
                },
                None,
            )
            .await
            .expect("Could not open GPU");
        Self::from_device(adapter, device, queue, surface, w, h)
    }

    pub fn from_device(
        adapter: gpu::Adapter,
        device: gpu::Device,
        queue: gpu::Queue,
        surface: Option<&gpu::Surface<'_>>,
        w: u32,
        h: u32,
    ) -> Self {
        use gpu::*;
        let format = surface
            .map(|s| {
                s.get_capabilities(&adapter)
                    .formats
                    .into_iter()
                    .find(|f| !f.is_srgb())
                    .unwrap()
            })
            .unwrap_or(TextureFormat::Rgba8Unorm);
        let fonts = Fonts::new();
        let upload = |size, bytes: &[u8]| {
            device
                .create_texture_with_data(
                    &queue,
                    &texture(
                        size,
                        TextureFormat::Rgba8Unorm,
                        TextureUsages::TEXTURE_BINDING,
                    ),
                    util::TextureDataOrder::LayerMajor,
                    bytes,
                )
                .create_view(&Default::default())
        };
        let sky = upload([2800, 1600, 1], art::landscape().data());
        let mut desc = texture(
            [300, 420, 52 + 2 * Theme::ALL.len() as u32],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        desc.mip_level_count = 3;
        let atlas = device.create_texture(&desc);
        let controls = device.create_texture(&texture(
            [2400, 1600, 1],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        ));
        let circuit = device.create_texture(&texture(
            [2400, 1600, 1],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        ));
        let demo = device.create_texture(&texture(
            [crate::demo::WIDTH * 2, crate::demo::HEIGHT * 2, 1],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        ));
        let fps = device.create_texture(&texture(
            [crate::fps::WIDTH * 2, crate::fps::HEIGHT * 2, 1],
            TextureFormat::Rgba8Unorm,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        ));
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        // Generate shader IDs from the same order as the texture pairs.
        let mut code = String::new();
        for (i, theme) in Theme::ALL.into_iter().enumerate() {
            code.push_str(&format!(
                "const {}: i32 = {i};\n",
                theme.name().to_ascii_uppercase()
            ));
        }
        code.push_str(include_str!("solitaire/table.wgsl"));
        code.push_str(include_str!("neon.wgsl"));
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Table"),
            source: ShaderSource::Wgsl(code.into()),
        });
        let pipe=device.create_render_pipeline(&RenderPipelineDescriptor {
            label:None, layout:None,
            vertex:VertexState {module:&shader,entry_point:Some("vs"),compilation_options:Default::default(),
                buffers:&[VertexBufferLayout {array_stride:std::mem::size_of::<Vertex>() as u64,
                    step_mode:VertexStepMode::Vertex,attributes:&vertex_attr_array![0=>Float32x3,1=>Float32x2,2=>Float32x4,3=>Sint32]},
                ]},
            fragment:Some(FragmentState {module:&shader,entry_point:Some("fs"),compilation_options:Default::default(),
                targets:&[Some(ColorTargetState {format,blend:Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),write_mask:ColorWrites::ALL})]}),
            primitive:Default::default(),
            depth_stencil:Some(DepthStencilState { format:TextureFormat::Depth32Float,
                depth_write_enabled:true,depth_compare:CompareFunction::LessEqual,stencil:Default::default(),bias:Default::default() }),
            multisample:MultisampleState {count:SAMPLE_COUNT,..Default::default()},
            multiview:None,cache:None,
        });
        let relief = device.create_buffer_init(&util::BufferInitDescriptor {
            label: Some("Board relief"),
            contents: &[0; 16],
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 7,
                    resource: relief.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&atlas.create_view(&Default::default())),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(&sky),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::TextureView(
                        &controls.create_view(&Default::default()),
                    ),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: BindingResource::TextureView(
                        &circuit.create_view(&Default::default()),
                    ),
                },
                BindGroupEntry {
                    binding: 6,
                    resource: BindingResource::TextureView(&demo.create_view(&Default::default())),
                },
                BindGroupEntry {
                    binding: 5,
                    resource: BindingResource::TextureView(&fps.create_view(&Default::default())),
                },
            ],
        });
        let buffer = device.create_buffer(&BufferDescriptor {
            label: None,
            size: VERTEX_BUFFER_BYTES,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (color, depth) = targets(&device, w, h, format);
        Self {
            device,
            queue,
            pipe,
            relief,
            bindings,
            controls,
            circuit,
            demo,
            fps,
            atlas,
            loaded: None,
            buffer,
            color,
            depth,
            format,
            fonts,
            prompts: Default::default(),
        }
    }

    pub fn configure(&mut self, surface: &gpu::Surface, w: u32, h: u32, vr: bool) {
        surface.configure(
            &self.device,
            &gpu::SurfaceConfiguration {
                usage: gpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.format,
                width: w,
                height: h,
                present_mode: if vr {
                    gpu::PresentMode::AutoNoVsync
                } else {
                    gpu::PresentMode::Fifo
                },
                desired_maximum_frame_latency: 2,
                alpha_mode: gpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        );
        if !vr {
            self.resize_targets(w, h);
        }
    }
    pub fn resize_targets(&mut self, w: u32, h: u32) {
        (self.color, self.depth) = targets(&self.device, w, h, self.format);
    }

    // Back pairs stay resident so a gallery selection can animate immediately.
    fn load_deck(&mut self, theme: Theme) {
        let faces = (0..52).map(|id| art::card_art(&self.fonts, id, theme));
        let backs = Theme::ALL
            .into_iter()
            .filter(|_| self.loaded.is_none())
            .flat_map(Theme::layers);
        for (layer, full) in faces.chain(backs).enumerate() {
            for level in 0..3 {
                let scale = 1 << level;
                let (width, height) = (300 / scale, 420 / scale);
                let mut dst = self.atlas.as_image_copy();
                dst.mip_level = level;
                dst.origin.z = layer as u32;
                let mut mip;
                let img = if scale == 1 {
                    &full
                } else {
                    mip = tiny_skia::Pixmap::new(width, height).unwrap();
                    let filter = tiny_skia::PixmapPaint {
                        quality: tiny_skia::FilterQuality::Bilinear,
                        ..Default::default()
                    };
                    let s = 1. / scale as f32;
                    mip.draw_pixmap(
                        0,
                        0,
                        full.as_ref(),
                        &filter,
                        tiny_skia::Transform::from_scale(s, s),
                        None,
                    );
                    &mip
                };
                self.queue.write_texture(
                    dst,
                    img.data(),
                    gpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(width * 4),
                        rows_per_image: None,
                    },
                    gpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        self.loaded = Some(theme);
    }

    pub fn ui(&mut self, img: &tiny_skia::Pixmap, theme: Theme) {
        if self.loaded != Some(theme) {
            self.load_deck(theme);
        }
        self.overlay(img);
    }

    pub fn overlay(&self, img: &tiny_skia::Pixmap) {
        self.upload(&self.controls, img);
    }
    pub fn circuit(&self, img: &tiny_skia::Pixmap) {
        self.upload(&self.circuit, img);
    }
    pub fn demo_banner(&self, img: &tiny_skia::Pixmap) {
        self.upload(&self.demo, img);
    }
    pub fn fps(&self, img: &tiny_skia::Pixmap) {
        self.upload(&self.fps, img);
    }
    pub(crate) fn upload(&self, target: &gpu::Texture, img: &tiny_skia::Pixmap) {
        self.queue.write_texture(
            target.as_image_copy(),
            img.data(),
            gpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(img.width() * 4),
                rows_per_image: None,
            },
            gpu::Extent3d {
                width: img.width(),
                height: img.height(),
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn render(&self, scene: &mut Scene, view: &gpu::TextureView) {
        let count = scene.vertices.len();
        let [_, black] = scene.layers.transition;
        if black > 0. {
            scene.quad([Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|f| Vertex {
                position: [f.x * 2. - 1., 1. - f.y * 2., 0.],
                uv: [0.; 2],
                tint: [0., 0., 0., black],
                kind: -1,
            }));
        }
        self.upload_vertices(scene);
        self.draw_range(view, 0..scene.vertices.len() as u32, gpu::Color::BLACK);
        scene.vertices.truncate(count);
    }

    fn upload_vertices(&self, scene: &Scene) {
        self.queue.write_buffer(&self.relief, 0, &[0; 16]);
        self.queue
            .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&scene.vertices));
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub fn vr_layers(&self, scene: &Scene, board: &gpu::TextureView, overlay: &gpu::TextureView) {
        self.upload_vertices(scene);
        let end = scene.vertices.len() as u32;
        let split = scene.layers.overlay.map_or(end, |v| v as u32);
        self.draw_range(overlay, split..end, gpu::Color::TRANSPARENT);
        self.draw_range(board, 0..split, gpu::Color::BLACK);
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    pub fn vr_relief(&self, scene: &Scene, board: &gpu::TextureView, view: [f32; 4]) {
        self.queue
            .write_buffer(&self.relief, 0, bytemuck::cast_slice(&view));
        let end = scene.layers.overlay.unwrap_or(scene.vertices.len());
        self.draw_range(board, 0..end as u32, gpu::Color::BLACK);
    }

    fn draw_range(&self, view: &gpu::TextureView, range: std::ops::Range<u32>, clear: gpu::Color) {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: &self.color,
                    resolve_target: Some(view),
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(clear),
                        store: gpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(gpu::Operations {
                        load: gpu::LoadOp::Clear(1.),
                        store: gpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(range, 0..1);
        }
        self.queue.submit([encoder.finish()]);
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn screenshot(&self, mut scene: Scene, w: u32, h: u32) -> tiny_skia::Pixmap {
        use gpu::*;
        let tex = self.device.create_texture(&texture(
            [w, h, 1],
            self.format,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        ));
        self.render(&mut scene, &tex.create_view(&Default::default()));
        self.read_pixels(&tex)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_pixels(&self, tex: &gpu::Texture) -> tiny_skia::Pixmap {
        use gpu::*;
        let (w, h) = (tex.width(), tex.height());
        let stride = (w * 4).next_multiple_of(256);
        let dst = self.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (stride * h) as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            tex.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &dst,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            tex.size(),
        );
        self.queue.submit([encoder.finish()]);
        let slice = dst.slice(..);
        slice.map_async(MapMode::Read, |r| r.unwrap());
        self.device.poll(Maintain::Wait);
        let mut img = tiny_skia::Pixmap::new(w, h).unwrap();
        for (row, out) in slice
            .get_mapped_range()
            .chunks(stride as usize)
            .zip(img.data_mut().chunks_mut(w as usize * 4))
        {
            out.copy_from_slice(&row[..w as usize * 4]);
        }
        img
    }
}

impl Scene {
    pub fn celebrate(&mut self, time: f32) {
        let mut rng = fastrand::Rng::with_seed(223);
        for i in 0..170 {
            let t = time - rng.f32() * 1.5;
            let side = if i % 2 == 0 { 1. } else { -1. };
            let x = 600. + side * (-540. + t * (50. + rng.f32() * 420.));
            let y = 700. - t * (620. + rng.f32() * 380.) + 275. * t * t;
            let angle = t * (5. + rng.f32() * 8.);
            if t < 0. || y > 850. {
                continue;
            }
            let rot = Mat3::from_rotation_z(angle) * Mat3::from_rotation_x(angle * 1.3);
            let color = [
                [1., 0.79, 0.42, 1.],
                [0.21, 0.94, 0.78, 1.],
                [1., 0.42, 0.36, 1.],
                [1.; 4],
            ][i % 4];
            self.quad([(-4., -8.), (4., -8.), (4., 8.), (-4., 8.)].map(|(a, b)| {
                let center = vec3(x, (y + TILT.sin() * 450.) / TILT.cos(), 450.);
                self.vertex(center + rot * vec3(a, b, 0.), Vec2::ZERO, color, -1)
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solitaire::game::Pile::{Column, Stock};
    use crate::solitaire::play::{FIRST, Play, slot};

    #[test]
    fn rounded_character_and_acorn_caps_stay_closed_as_they_rotate() {
        for (size, bevel) in [
            ([36., 29., 26.], 12.), // rabbit
            ([58., 42., 38.], 17.), // squirrel
            ([36., 34., 30.], 15.), // chick
            ([30., 29., 28.], 13.), // acorn
            ([37., 14., 36.], 6.),  // acorn cap
        ] {
            for angle in 0..16 {
                let mut s = Scene::arcade(1200, 800, true);
                s.vertices.clear();
                crate::model::Model {
                    scene: &mut s,
                    origin: vec3(600., 400., 150.),
                    matrix: Mat3::from_rotation_z(angle as f32 * 0.4) * Mat3::from_rotation_y(0.24),
                }
                .body([0.; 3], size, bevel, 0xffffff);
                // The projected body centre must be inside an opaque triangle.
                let covered = s.vertices.as_chunks::<3>().0.iter().any(|tri| {
                    let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(tri[i].position).truncate());
                    tri[0].tint[3] == 1.
                        && a.perp_dot(b) <= 0.
                        && b.perp_dot(c) <= 0.
                        && c.perp_dot(a) <= 0.
                });
                assert!(covered, "hole in {size:?} at rotation {angle}");
            }
        }
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn vector_lines_have_luminous_caps_and_hollow_interiors() {
        let gpu =
            futures_lite::future::block_on(Gpu::new(&gpu::Instance::default(), None, 1200, 800));
        let mut scene = Scene::arcade(1200, 800, false);
        let center = vec2(600.5, 400.5);
        let points = [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y, Vec2::X].map(|p| center + p * 40.);
        for edge in points.windows(2) {
            scene.beam(edge[0], edge[1], 2., 80., 0x54ffcc);
        }
        let beacon = center + vec2(0., 80.);
        scene.beam(beacon, beacon, 3., 81., 0x54ffcc);
        let frame = gpu.screenshot(scene, 1200, 800);
        let green = |x, y| frame.pixel(x, y).unwrap().green();
        assert!(green(620, 420) > 220);
        assert!(green(640, 400) > 220);
        assert!(green(600, 480) > 220);
        assert!(green(642, 400) > green(600, 400));
        assert_eq!(green(600, 400), green(700, 400));
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn neon_scenes_are_distinct_and_animated() {
        let gpu =
            futures_lite::future::block_on(Gpu::new(&gpu::Instance::default(), None, 360, 240));
        let mut frames = Vec::new();
        for id in 0..20 {
            let frame = |time, palette| {
                let scene = Scene::neon(360, 240, Vec2::ZERO, vec2(1200., 800.), id, palette, time);
                gpu.screenshot(scene, 360, 240)
            };
            let still = frame(1., 0);
            let changed = |other: &tiny_skia::Pixmap| {
                still
                    .pixels()
                    .iter()
                    .zip(other.pixels())
                    .filter(|(a, b)| a != b)
                    .count()
            };
            assert!(changed(&frame(2., 0)) > 1000, "static scene {id}");
            for palette in 1..crate::neon::PALETTES {
                assert!(
                    changed(&frame(1., palette)) > 10000,
                    "unchanged scene {id}, palette {palette}"
                );
            }
            assert!(
                frames.iter().all(|prior| changed(prior) > 10000),
                "duplicate scene {id}"
            );
            frames.push(still);
        }
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn neon_controls_change_only_the_lights_and_pause_freezes_them() {
        use winit::keyboard::KeyCode::{KeyB, KeyP};
        let gpu =
            futures_lite::future::block_on(Gpu::new(&gpu::Instance::default(), None, 1200, 800));
        let layer = |s: &Scene| {
            let v = s.vertices.iter().find(|v| v.kind <= -11).unwrap();
            (v.kind, v.tint)
        };
        let outside = |mut s: Scene| {
            s.vertices.retain(|v| v.kind > -11);
            s.vertices
        };
        let check = |before: Scene, after: Scene, paused: Scene, later: Scene| {
            assert_eq!(layer(&before).0 - 1, layer(&after).0);
            let a = outside(before);
            let b = outside(after);
            assert!(bytemuck::cast_slice::<_, u8>(&a) == bytemuck::cast_slice::<_, u8>(&b));
            assert_eq!(layer(&paused), layer(&later));
        };
        let mut patrol = crate::shooter::Patrol::preview("battle", 1, None);
        let before = patrol.render(&gpu, 1200, 800);
        patrol.key(KeyB, true);
        patrol.key(KeyB, false);
        let after = patrol.render(&gpu, 1200, 800);
        patrol.key(KeyP, true);
        let paused = patrol.render(&gpu, 1200, 800);
        patrol.tick(0.5, None);
        check(before, after, paused, patrol.render(&gpu, 1200, 800));

        let mut prism = crate::prism::Prism::preview(true, 1, Some(3.));
        let before = prism.render(&gpu, 1200, 800);
        prism.key(KeyB, true);
        prism.key(KeyB, false);
        let after = prism.render(&gpu, 1200, 800);
        prism.key(KeyP, true);
        let paused = prism.render(&gpu, 1200, 800);
        prism.tick(0.5, None);
        check(before, after, paused, prism.render(&gpu, 1200, 800));
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn only_card_backs_shimmer() {
        let mut gpu =
            futures_lite::future::block_on(Gpu::new(&gpu::Instance::default(), None, 1200, 800));
        let bounds = |center: Vec2, pt: Vec2| (pt - center).abs().cmple(vec2(63., 85.)).all();
        for mode in Theme::ALL {
            let mut p = Play::new(FIRST);
            p.tick(2.);
            p.look.theme = mode;
            gpu.ui(
                &crate::solitaire::ui::draw(&p, &gpu.fonts, gpu.prompts),
                mode,
            );
            // Check that the forest moves, then isolate the card layer for
            // the strict pixel bounds below.
            let shot = |p: &Play, lights: bool| {
                let mut scene = p.scene(1200, 800);
                if !lights {
                    scene.vertices.retain(|v| v.kind != -9);
                }
                gpu.screenshot(scene, 1200, 800)
            };
            let first = shot(&p, false);
            let forest = shot(&p, true);
            p.tick(std::f32::consts::FRAC_PI_2);
            let second = shot(&p, false);
            let later = shot(&p, true);
            let sky_changes = (96..735)
                .flat_map(|y| {
                    [0..60, 1140..1200]
                        .into_iter()
                        .flatten()
                        .map(move |x| y * 1200 + x)
                })
                .filter(|&i: &usize| forest.pixels()[i] != later.pixels()[i])
                .count();
            assert!(sky_changes > 0, "no motion in the forest");
            let mut count = 0;
            let mut stock = 0;
            let mut visible = 0;
            for (i, (a, b)) in first.pixels().iter().zip(second.pixels()).enumerate() {
                if a == b {
                    continue;
                }
                count += 1;
                let pt = vec2((i % 1200) as f32, (i / 1200) as f32);
                if bounds(slot(Stock) - vec2(0., 9.), pt) {
                    stock += 1;
                    if a.red()
                        .abs_diff(b.red())
                        .max(a.green().abs_diff(b.green()))
                        .max(a.blue().abs_diff(b.blue()))
                        >= 32
                    {
                        visible += 1;
                    }
                } else {
                    assert!(
                        (1..7).any(|col| {
                            let xy = slot(Column(col));
                            (pt.x - xy.x).abs() <= 63.
                                && pt.y >= 328.
                                && pt.y <= 331. + col as f32 * 28.
                        }),
                        "{mode:?}: unexpected change at {pt}"
                    );
                }
            }
            println!(
                "{mode:?}: {visible} high-contrast changes out of {stock} on stock and {count} on the table"
            );
            assert!(visible >= 12, "{mode:?} effect too faint");
            // Waves can change a few shades across the water. Limit the area
            // of high-contrast motion to ten percent of a 124 x 168 card.
            assert!(visible < 2084, "{mode:?} effect too broad");
            p.look.animate = false;
            let still = shot(&p, true);
            p.tick(1.75);
            assert!(still.data() == shot(&p, true).data());
            p.look.animate = true;
            p.command(crate::solitaire::play::Button::Modes);
            assert!(p.animating_table());
            gpu.ui(
                &crate::solitaire::ui::draw(&p, &gpu.fonts, gpu.prompts),
                mode,
            );
            let shot = |p: &Play| gpu.screenshot(p.scene(1200, 800), 1200, 800);
            let start = shot(&p);
            // Sample the loop boundary too, catching the short Easter blink.
            assert!(p.tick(std::f32::consts::TAU - 2. - std::f32::consts::FRAC_PI_2));
            let end = shot(&p);
            let center =
                crate::solitaire::ui::tile_center(mode) + crate::solitaire::ui::THUMB_OFFSET;
            let mut changes = 0;
            for (i, (a, b)) in start.pixels().iter().zip(end.pixels()).enumerate() {
                if a == b {
                    continue;
                }
                let pixel = vec2((i % 1200) as f32, (i / 1200) as f32);
                assert!((pixel - center).abs().cmple(vec2(37., 48.)).all());
                changes += 1;
            }
            assert!(changes > 0);
            p.command(crate::solitaire::play::Button::Motion);
            assert!(!p.animating_table());
            p.command(crate::solitaire::play::Button::Cancel);
        }
    }
}
