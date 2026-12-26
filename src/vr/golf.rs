// A depth-tested world pass replaces the arcade board only during a round.
// Upload one mesh per predicted frame and reuse it for both eye projections.
use super::*;
use crate::golf::world::{Vertex, World};
pub(super) struct CourseRenderer {
    pipeline: g::RenderPipeline,
    depth: g::TextureView,
    vertices: g::Buffer,
}
impl CourseRenderer {
    pub fn new(gpu: &Gpu, format: g::TextureFormat, size: [u32; 2]) -> Self {
        let d = &gpu.device;
        let shader = d.create_shader_module(g::ShaderModuleDescriptor {
            label: Some("Golf course"),
            source: g::ShaderSource::Wgsl(include_str!("golf.wgsl").into()),
        });
        let depth_format = g::TextureFormat::Depth32Float;
        let depth = d
            .create_texture(&texture(
                [size[0], size[1], 1],
                depth_format,
                g::TextureUsages::RENDER_ATTACHMENT,
            ))
            .create_view(&Default::default());
        let vertices = d.create_buffer(&g::BufferDescriptor {
            label: Some("Golf geometry"),
            size: 8 * 1024 * 1024,
            usage: g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipeline = d.create_render_pipeline(&g::RenderPipelineDescriptor {
            label: Some("Golf"),
            layout: None,
            vertex: g::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[g::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: g::VertexStepMode::Vertex,
                    attributes: &g::vertex_attr_array![0=>Float32x3,1=>Float32x3],
                }],
            },
            fragment: Some(g::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: Some(g::DepthStencilState {
                format: depth_format,
                depth_write_enabled: true,
                depth_compare: g::CompareFunction::LessEqual,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        Self {
            pipeline,
            depth,
            vertices,
        }
    }
    fn draw(
        &self,
        gpu: &Gpu,
        target: &g::TextureView,
        camera: Camera,
        world: &World,
        board: &g::TextureView,
        upload: bool,
    ) {
        if upload {
            gpu.queue
                .write_buffer(&self.vertices, 0, bytemuck::cast_slice(&world.vertices))
        }
        let [x, y, z, _] = camera.eye;
        let fade = 1. - camera.layout.transition[1];
        let [r, g, b] = world
            .sky
            .map(|v| (v * fade).powf(if camera.params[3] > 0. { 2.2 } else { 1. }) as f64);
        let data = [
            camera.rotation,
            [
                world.eye.x + x,
                1.48 + world.eye_height + y,
                -world.eye.y + z,
                fade,
            ],
            camera.slopes,
            [world.sky[0], world.sky[1], world.sky[2], camera.params[3]],
        ];
        let uniform = gpu
            .device
            .create_buffer_init(&g::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&data),
                usage: g::BufferUsages::UNIFORM,
            });
        let bind = gpu.device.create_bind_group(&g::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                g::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                g::BindGroupEntry {
                    binding: 1,
                    resource: g::BindingResource::TextureView(board),
                },
            ],
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&g::RenderPassDescriptor {
                color_attachments: &[Some(g::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: g::Operations {
                        load: g::LoadOp::Clear(g::Color { r, g, b, a: 1. }),
                        store: g::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(g::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(g::Operations {
                        load: g::LoadOp::Clear(1.),
                        store: g::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.draw(0..world.vertices.len() as u32, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
impl Renderer {
    pub(super) fn eye(
        &self,
        gpu: &Gpu,
        target: &g::TextureView,
        camera: Camera,
        world: Option<&World>,
        size: [u32; 2],
        upload: bool,
    ) {
        if let Some(world) = world {
            let renderer = self
                .golf
                .get_or_init(|| CourseRenderer::new(gpu, self.eye_format, size));
            renderer.draw(gpu, target, camera, world, &self.board, upload)
        } else {
            self.draw(gpu, target, camera, false)
        }
    }
}
