//! Seated OpenXR presentation. The simulation and UI run once per frame.
mod backend;
mod golf;
mod input;
mod layout;
mod scores;
use crate::{
    Screen,
    audio::Audio,
    cabinets::Kind,
    render::{Gpu, Scene, texture},
};
pub use backend::{Detection, start};
use glam::{Quat, Vec2, Vec3};
pub(crate) use input::Hands;
use layout::Layout;
use openxr as xr;
use wgpu::{self as g, util::DeviceExt};
const STEREO: xr::ViewConfigurationType = xr::ViewConfigurationType::PRIMARY_STEREO;
pub const BOARD: [u32; 2] = [1536, 1024];

#[derive(Clone, Copy)]
#[repr(u8)]
enum Room {
    Nova,
    Volt,
    Prism,
    Quarry,
    Ember,
    Desk,
    Reef,
    Garden,
}
fn room(screen: Screen) -> Room {
    match screen {
        Screen::Pinball | Screen::Shooter | Screen::Launcher => Room::Nova,
        Screen::Cabinet(Kind::Volt) => Room::Volt,
        Screen::Prism => Room::Prism,
        Screen::Cabinet(Kind::Quarry) => Room::Quarry,
        Screen::Cabinet(Kind::Ferry) => Room::Ember,
        Screen::Solitaire => Room::Desk,
        Screen::Golf => Room::Garden,
        Screen::Reef => Room::Reef,
        Screen::Climb | Screen::Cabinet(Kind::Coil) | Screen::Crossing => Room::Garden,
    }
}

// Keep the playfield level even when recentering while looking down.
struct Seat {
    center: Vec3,
    inverse_yaw: Quat,
}
fn position(p: xr::Posef) -> Vec3 {
    Vec3::new(p.position.x, p.position.y, p.position.z)
}
impl Seat {
    fn new(left: xr::Posef, right: xr::Posef) -> Self {
        let forward = rotation(left) * Vec3::NEG_Z + rotation(right) * Vec3::NEG_Z;
        Self {
            center: (position(left) + position(right)) * 0.5,
            inverse_yaw: Quat::from_rotation_y(forward.x.atan2(-forward.z)),
        }
    }
}

pub struct Vr {
    wall: scores::Wall,
    actions: Option<input::Actions>,
    pub hands: Hands,
    focused: bool,
    seat: Option<Seat>,
    device: g::Device,
    images: Vec<[g::TextureView; 2]>,
    chain: xr::Swapchain<xr::Vulkan>,
    session: xr::Session<xr::Vulkan>,
    wait: xr::FrameWaiter,
    stream: xr::FrameStream<xr::Vulkan>,
    space: xr::Space,
    instance: xr::Instance,
    renderer: Renderer,
    running: bool,
    start: std::time::Instant,
    rect: xr::Rect2Di,
}
impl Drop for Vr {
    fn drop(&mut self) {
        // Release pending framebuffer references before OpenXR frees its images.
        self.images.clear();
        self.device.poll(g::Maintain::Wait);
    }
}
impl Vr {
    pub fn recenter(&mut self) {
        self.seat = None;
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        mirror: &g::Texture,
        screen: Screen,
        audio: Option<&Audio>,
        mouse: Vec2,
    ) -> xr::Result<bool> {
        let layout = Layout::new(screen, &scene.layers, mouse);
        self.renderer.layers(gpu, scene);
        let mut events = xr::EventDataBuffer::new();
        while let Some(event) = self.instance.poll_event(&mut events)? {
            match event {
                xr::Event::SessionStateChanged(e) => {
                    self.focused = e.state() == xr::SessionState::FOCUSED;
                    if !self.focused {
                        self.wall.cancel_input();
                    }
                    match e.state() {
                        xr::SessionState::READY => {
                            self.session.begin(STEREO)?;
                            self.running = true;
                        }
                        xr::SessionState::STOPPING => {
                            self.session.end()?;
                            self.running = false;
                        }
                        xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => {
                            return Ok(false);
                        }
                        _ => {}
                    }
                }
                xr::Event::InstanceLossPending(_) => return Ok(false),
                _ => {}
            }
        }
        let extent = crate::render::extent(mirror.width(), mirror.height());
        self.renderer.draw(
            gpu,
            &mirror.create_view(&Default::default()),
            Camera {
                layout,
                params: [-1., extent.x / 1200., extent.y / 800., 0.],
                ..Default::default()
            },
            true,
        );
        let previous = std::mem::take(&mut self.hands);
        if !self.running {
            return Ok(true);
        }
        let frame = self.wait.wait()?;
        self.stream.begin()?;
        let time = frame.predicted_display_time;
        let blend = xr::EnvironmentBlendMode::OPAQUE;
        let (state, views) = self.session.locate_views(STEREO, time, &self.space)?;
        if !frame.should_render
            || views.len() != 2
            || !state.contains(
                xr::ViewStateFlags::ORIENTATION_VALID | xr::ViewStateFlags::POSITION_VALID,
            )
        {
            self.wall.cancel_input();
            self.stream.end(time, blend, &[])?;
            return Ok(true);
        }
        let index = self.chain.acquire_image()? as usize;
        self.chain.wait_image(xr::Duration::INFINITE)?;
        let elapsed = self.start.elapsed().as_secs_f32();
        self.wall.advance(elapsed);
        let seat = self
            .seat
            .get_or_insert_with(|| Seat::new(views[0].pose, views[1].pose));
        if self.focused
            && let Some(actions) = &mut self.actions
        {
            match actions.sample(
                &self.session,
                &self.space,
                time,
                seat,
                layout,
                screen == Screen::Launcher,
                &mut self.wall,
            ) {
                Ok(hands) => self.hands = hands,
                Err(e) => {
                    eprintln!("OpenXR input disabled: {e}");
                    self.actions = None;
                }
            }
            if self.hands.recenter && !previous.recenter {
                *seat = Seat::new(views[0].pose, views[1].pose);
                self.hands.pointer = None;
            }
        }
        let level = audio.map_or(0., |a| {
            a.music
                .spatialize(seat.inverse_yaw * rotation(views[0].pose) * Vec3::X)
        });
        for (i, &view) in views.iter().enumerate() {
            let p = seat.inverse_yaw * (position(view.pose) - seat.center);
            let f = view.fov;
            if scene.layers.has_relief && screen != Screen::Launcher {
                gpu.vr_relief(scene, &self.renderer.board, layout.relief(p));
            }
            let camera = Camera {
                layout,
                rotation: (seat.inverse_yaw * rotation(view.pose)).to_array(),
                eye: [p.x, p.y, p.z, 0.],
                slopes: [
                    f.angle_left.tan(),
                    f.angle_right.tan(),
                    f.angle_up.tan(),
                    f.angle_down.tan(),
                ],
                scores: self.wall.display(),
                params: [room(screen) as u8 as f32, elapsed, level, 1.],
            };
            self.renderer.eye(
                gpu,
                &self.images[index][i],
                camera,
                scene.layers.golf.as_ref(),
                [
                    self.rect.extent.width as u32,
                    self.rect.extent.height as u32,
                ],
                i == 0,
            );
        }
        self.chain.release_image()?;
        let layers = [0, 1].map(|i| {
            let view = views[i];
            xr::CompositionLayerProjectionView::new()
                .pose(view.pose)
                .fov(view.fov)
                .sub_image(
                    xr::SwapchainSubImage::new()
                        .swapchain(&self.chain)
                        .image_array_index(i as _)
                        .image_rect(self.rect),
                )
        });
        self.stream.end(
            time,
            blend,
            &[&xr::CompositionLayerProjection::new()
                .space(&self.space)
                .views(&layers)],
        )?;
        Ok(true)
    }
}
fn rotation(p: xr::Posef) -> Quat {
    let q = p.orientation;
    Quat::from_xyzw(q.x, q.y, q.z, q.w)
}
#[repr(C)]
#[derive(Default, Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct Camera {
    rotation: [f32; 4],
    eye: [f32; 4],
    slopes: [f32; 4],
    params: [f32; 4],
    layout: Layout,
    scores: scores::Display,
}
struct Renderer {
    golf: std::cell::OnceCell<golf::CourseRenderer>,
    eye_format: g::TextureFormat,
    scores: g::Texture,
    score_view: g::TextureView,
    backbox: std::cell::RefCell<Option<(usize, g::TextureView)>>,
    board: g::TextureView,
    overlay: g::TextureView,
    sampler: g::Sampler,
    eyes: g::RenderPipeline,
    mirror: g::RenderPipeline,
}
impl Renderer {
    fn new(gpu: &Gpu, format: g::TextureFormat) -> Self {
        let device = &gpu.device;
        let layer = || {
            device
                .create_texture(&texture(
                    [BOARD[0], BOARD[1], 1],
                    gpu.format,
                    g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::TEXTURE_BINDING,
                ))
                .create_view(&Default::default())
        };
        let shader = device.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("VR room"),
            source: g::ShaderSource::Wgsl(
                concat!(include_str!("../smoke.wgsl"), include_str!("room.wgsl")).into(),
            ),
        });
        let pipeline = |format: g::TextureFormat| {
            device.create_render_pipeline(&g::RenderPipelineDescriptor {
                label: Some("VR room"),
                layout: None,
                vertex: g::VertexState {
                    module: &shader,
                    entry_point: Some("vs"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(g::FragmentState {
                    module: &shader,
                    entry_point: Some("fs"),
                    targets: &[Some(format.into())],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
                cache: None,
            })
        };
        let sampler = device.create_sampler(&g::SamplerDescriptor {
            mag_filter: g::FilterMode::Linear,
            min_filter: g::FilterMode::Linear,
            ..Default::default()
        });
        let scores = device.create_texture(&texture(
            scores::SIZE,
            g::TextureFormat::Rgba8Unorm,
            g::TextureUsages::COPY_DST | g::TextureUsages::TEXTURE_BINDING,
        ));
        Self {
            golf: Default::default(),
            eye_format: format,
            score_view: scores.create_view(&Default::default()),
            backbox: Default::default(),
            scores,
            board: layer(),
            overlay: layer(),
            sampler,
            eyes: pipeline(format),
            mirror: pipeline(gpu.format),
        }
    }
    fn layers(&self, gpu: &Gpu, scene: &Scene) {
        gpu.vr_layers(scene, &self.board, &self.overlay);
        let Some(id) = scene.layers.pinball else {
            return;
        };
        let mut cached = self.backbox.borrow_mut();
        if cached.as_ref().is_some_and(|(table, _)| *table == id) {
            return;
        }
        let print = crate::pinball::backbox(&gpu.fonts, id);
        let glass = gpu.device.create_texture(&texture(
            [print.width(), print.height(), 1],
            g::TextureFormat::Rgba8Unorm,
            g::TextureUsages::COPY_DST | g::TextureUsages::TEXTURE_BINDING,
        ));
        gpu.upload(&glass, &print);
        *cached = Some((id, glass.create_view(&Default::default())));
    }
    fn draw(&self, gpu: &Gpu, target: &g::TextureView, camera: Camera, mirror: bool) {
        let pipeline = if mirror { &self.mirror } else { &self.eyes };
        let device = &gpu.device;
        let buffer = device.create_buffer_init(&g::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&camera),
            usage: g::BufferUsages::UNIFORM,
        });
        let cached = self.backbox.borrow();
        let glass = cached.as_ref().map_or(&self.board, |(_, view)| view);
        let bind = device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::TextureView(&self.board),
                },
                g::BindGroupEntry {
                    binding: 5,
                    resource: g::BindingResource::TextureView(glass),
                },
                g::BindGroupEntry {
                    binding: 4,
                    resource: g::BindingResource::TextureView(&self.score_view),
                },
                g::BindGroupEntry {
                    binding: 3,
                    resource: g::BindingResource::TextureView(&self.overlay),
                },
                g::BindGroupEntry {
                    binding: 2,
                    resource: g::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&g::RenderPassDescriptor {
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color::BLACK),
                        store: g::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}

pub fn preview(gpu: &Gpu, scene: Scene, game: &str, eye: f32) -> tiny_skia::Pixmap {
    let screen = match game {
        "pinball" => Screen::Pinball,
        "volt" => Screen::Cabinet(Kind::Volt),
        "quarry" => Screen::Cabinet(Kind::Quarry),
        "ferry" => Screen::Cabinet(Kind::Ferry),
        "prism" | "breakout" | "shield" => Screen::Prism,
        "golf" => Screen::Golf,
        "reef" => Screen::Reef,
        "climb" | "ascent" => Screen::Climb,
        "coil" | "cargo" => Screen::Cabinet(Kind::Coil),
        "crossing" | "puddle" => Screen::Crossing,
        "launcher" | "about" => Screen::Launcher,
        "patrol" | "battle" | "initials" | "patrol-scores" => Screen::Shooter,
        _ => Screen::Solitaire,
    };
    let pitch = if scene.layers.pinball.is_some() {
        -0.425
    } else if scene.layers.golf.is_some() {
        -0.35
    } else if matches!(screen, Screen::Solitaire | Screen::Reef) {
        -0.56
    } else {
        -0.08
    };
    Preview::new(gpu, 1200, 800).frame(
        gpu,
        scene,
        screen,
        View {
            eye: Vec3::X * eye,
            rotation: Quat::from_rotation_x(pitch),
            half_height: 0.78,
            time: 4.,
            level: 0.4,
        },
    )
}

// A reusable single-eye view of the same scene and room as the headset.
pub(crate) struct Preview {
    renderer: Renderer,
    target: g::Texture,
}
pub(crate) struct View {
    pub eye: Vec3,
    pub rotation: Quat,
    pub half_height: f32,
    pub time: f32,
    pub level: f32,
}
impl Preview {
    pub fn new(gpu: &Gpu, w: u32, h: u32) -> Self {
        Self {
            renderer: Renderer::new(gpu, gpu.format),
            target: gpu.device.create_texture(&texture(
                [w, h, 1],
                gpu.format,
                g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
            )),
        }
    }
    pub fn frame(&self, gpu: &Gpu, scene: Scene, screen: Screen, view: View) -> tiny_skia::Pixmap {
        let layout = Layout::new(screen, &scene.layers, Vec2::splat(-500.));
        self.renderer.layers(gpu, &scene);
        if scene.layers.has_relief && screen != Screen::Launcher {
            gpu.vr_relief(&scene, &self.renderer.board, layout.relief(view.eye));
        }
        let h = view.half_height;
        let w = h * self.target.width() as f32 / self.target.height() as f32;
        self.renderer.eye(
            gpu,
            &self.target.create_view(&Default::default()),
            Camera {
                layout,
                rotation: view.rotation.to_array(),
                eye: view.eye.extend(0.).to_array(),
                slopes: [-w, w, h, -h],
                scores: Default::default(),
                params: [room(screen) as u8 as f32, view.time, view.level, 0.],
            },
            scene.layers.golf.as_ref(),
            [self.target.width(), self.target.height()],
            true,
        );
        gpu.read_pixels(&self.target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recenter_preserves_eye_separation_and_pitch() {
        let yaw = Quat::from_rotation_y(1.1);
        let q = yaw * Quat::from_rotation_x(-0.42);
        let center = Vec3::new(0.5, 1.4, -1.);
        let pose = |offset| {
            let p = center + yaw * Vec3::new(offset, 0., 0.);
            xr::Posef {
                orientation: xr::Quaternionf {
                    x: q.x,
                    y: q.y,
                    z: q.z,
                    w: q.w,
                },
                position: xr::Vector3f {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                },
            }
        };
        let left = pose(-0.032);
        let right = pose(0.032);
        let seat = Seat::new(left, right);
        assert!(seat.center.abs_diff_eq(center, 1e-5));
        assert!(
            (seat.inverse_yaw * rotation(left)).abs_diff_eq(Quat::from_rotation_x(-0.42), 1e-5)
        );
        assert!(
            (seat.inverse_yaw * (position(right) - position(left)))
                .abs_diff_eq(Vec3::X * 0.064, 1e-5)
        );
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn pinball_cabinet_from_both_eyes_and_an_oblique_seat() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let preview = Preview::new(&gpu, 1200, 800);
        let mut game = crate::pinball::Pinball::preview(4, 2.6);
        let mut frames = vec![];
        for (x, yaw, name) in [
            (-0.032, 0., "left"),
            (0.032, 0., "right"),
            (0.42, 0.41, "side"),
        ] {
            let scene = game.render(&gpu, 1200, 800);
            assert!(
                scene.layers.has_relief
                    && scene.layers.pinball == Some(3)
                    && scene.fits_vertex_buffer()
            );
            let frame = preview.frame(
                &gpu,
                scene,
                Screen::Pinball,
                View {
                    eye: Vec3::X * x,
                    rotation: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.425),
                    half_height: 0.78,
                    time: 4.,
                    level: 0.4,
                },
            );
            frame.save_png(format!("target/pin-vr-{name}.png")).unwrap();
            frames.push(frame);
        }
        for two in frames.windows(2) {
            assert!(two[0].data() != two[1].data());
        }
    }
    #[test]
    #[ignore = "needs a graphics adapter"]
    fn only_local_height_changes_stereo_disparity() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let mut scene = Scene::arcade(BOARD[0], BOARD[1], false);
        for (y, z, height) in [(200., 0., 0.), (400., 180., 0.), (600., 0., 15.)] {
            scene.relief_triangle(
                [
                    Vec3::new(550., y - 50., z),
                    Vec3::new(650., y - 50., z),
                    Vec3::new(550., y + 50., z),
                ],
                [[1., 0., 0., 1.]; 3],
                [height; 3],
            );
        }
        let layout = Layout::new(Screen::Shooter, &scene.layers, Vec2::ZERO);
        let target = gpu.device.create_texture(&texture(
            [BOARD[0], BOARD[1], 1],
            gpu.format,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
        ));
        let view = target.create_view(&Default::default());
        let renderer = Renderer::new(&gpu, gpu.format);
        gpu.vr_layers(&scene, &view, &renderer.overlay);
        // Exaggerate the eye separation so even shallow relief spans several pixels.
        let [left, right] = [-0.24, 0.24].map(|x| {
            gpu.vr_relief(&scene, &view, layout.relief(Vec3::X * x));
            let img = gpu.read_pixels(&target);
            [256, 512, 768].map(|y| {
                (650..770)
                    .find(|&u| img.pixel(u, y).unwrap().red() > 150)
                    .unwrap()
            })
        });
        assert_eq!(left[..2], right[..2]);
        assert_eq!(left[0], left[1]);
        assert!(left[2] > right[2]);
    }

    #[test]
    #[ignore = "needs a graphics adapter"]
    fn stereo_rooms_render_distinct_views() {
        let gpu = futures_lite::future::block_on(Gpu::new(
            &g::Instance::default(),
            None,
            BOARD[0],
            BOARD[1],
        ));
        let format = g::TextureFormat::Rgba8UnormSrgb;
        let renderer = Renderer::new(&gpu, format);
        let mut scene = Scene::arcade(BOARD[0], BOARD[1], false);
        for (y, z) in [(250., 0.), (550., 100.)] {
            scene.triangle(
                [
                    Vec3::new(540., y - 60., z),
                    Vec3::new(660., y - 60., z),
                    Vec3::new(600., y + 60., z),
                ],
                [1., 0., 0., 1.],
            );
        }
        let layout = Layout::new(Screen::Climb, &scene.layers, Vec2::splat(-500.));
        gpu.vr_layers(&scene, &renderer.board, &renderer.overlay);
        let target = gpu.device.create_texture(&texture(
            [224, 160, 1],
            format,
            g::TextureUsages::RENDER_ATTACHMENT | g::TextureUsages::COPY_SRC,
        ));
        let render_eye = |id: u8, x: f32, seconds: f32, pitch: f32| {
            let layout = if id == Room::Desk as u8 || id == Room::Reef as u8 {
                Layout::new(Screen::Reef, &scene.layers, Vec2::splat(-500.))
            } else {
                layout
            };
            renderer.draw(
                &gpu,
                &target.create_view(&Default::default()),
                Camera {
                    rotation: Quat::from_rotation_x(pitch).to_array(),
                    eye: [x, 0., 0., 0.],
                    slopes: [-1.1, 1.1, 0.8, -0.8],
                    layout,
                    scores: Default::default(),
                    params: [id as f32, seconds, 0.4, 1.],
                },
                false,
            );
            gpu.read_pixels(&target)
        };
        for id in 0..=Room::Garden as u8 {
            let eyes = [-0.032, 0.032].map(|x| render_eye(id, x, 4., -0.25));
            assert_ne!(eyes[0].data(), eyes[1].data(), "room {id}");
        }
        // Different draw depths must have identical horizontal disparity.
        for x in [-0.032, 0.032] {
            let eye = render_eye(Room::Nova as u8, x, 4., 0.);
            let edges = [73, 102].map(|y| {
                (92..132)
                    .find(|&u| eye.pixel(u, y).unwrap().red() > 150)
                    .unwrap()
            });
            assert!(edges[0].abs_diff(edges[1]) <= 1);
        }
        let [clear, later, rain] =
            [4., 12., 1170.].map(|t| render_eye(Room::Desk as u8, 0., t, 0.));
        assert_ne!(rows(&clear, 85, 94), rows(&later, 85, 94), "lake ripples");
        assert_ne!(rows(&clear, 48, 70), rows(&rain, 48, 70), "shower");

        // With the same board and head pose, only the surroundings move.
        let [early, late] = [4., 12.].map(|t| render_eye(Room::Garden as u8, 0., t, 0.));
        fn rows(img: &tiny_skia::Pixmap, start: usize, end: usize) -> &[u8] {
            &img.data()[start * 224 * 4..end * 224 * 4]
        }
        assert_ne!(rows(&early, 0, 32), rows(&late, 0, 32), "sky");
        assert_ne!(rows(&early, 134, 160), rows(&late, 134, 160), "meadow");
        for y in 57..120 {
            let offset = (y * 224 + 60) * 4;
            assert_eq!(
                &early.data()[offset..offset + 104 * 4],
                &late.data()[offset..offset + 104 * 4]
            );
        }
    }
}
