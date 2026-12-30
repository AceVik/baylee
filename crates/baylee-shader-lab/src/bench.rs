//! Drawing a [`Scene`] and timing it, straight on the graphics card.
//!
//! The clock is the card's own (timestamps at a render pass's two ends), read
//! over so many repetitions that a pass lasts milliseconds, with a constant
//! load drawn before each so that the card does not idle down between two
//! readings. What the load itself takes is reported beside the scene: two
//! numbers compare only where it took the same.

use anyhow::{Context as _, Result, anyhow};
use image::RgbaImage;

use crate::scenes::Scene;

mod bind;
mod geometry;

use bind::descriptor;
pub use geometry::Corner;

/// The renderer's own target.
const TARGET: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// The card, opened.
pub struct Card {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Its name and the driver's.
    pub name: String,
    /// Nanoseconds a timestamp's step is.
    step: f32,
    load: wgpu::RenderPipeline,
}

/// A scene ready to draw at one size.
pub struct Stand {
    pipeline: wgpu::RenderPipeline,
    groups: Vec<(u32, wgpu::BindGroup)>,
    vertices: wgpu::Buffer,
    corners: u32,
    /// Pixels it covers, as near as its shape says.
    pub pixels: f64,
}

/// One reading.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// Milliseconds one drawing of the scene took.
    pub scene: f64,
    /// Milliseconds the constant load took.
    pub load: f64,
}

/// What a scene is drawn at.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// The screen, in pixels.
    pub screen: [u32; 2],
    /// The shader's clock, if not the scene's own.
    pub time: Option<f32>,
}

impl View {
    /// The size `scene` stands at on this screen.
    #[must_use]
    pub fn size(&self, scene: &Scene) -> [u32; 2] {
        if scene.fills {
            return self.screen;
        }
        let scale = f64::from(self.screen[1]) / 2160.0;
        scene
            .size
            .map(|side| ((f64::from(side) * scale).round() as u32).max(1))
    }
}

const LOAD: &str = "
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn fragment(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    var x = at.xyxy * 0.001;
    for (var i = 0; i < 160; i += 1) { x = fract(x.yzwx * 1.37 + x * 0.61 + 0.13); }
    return x * 0.01;
}";

impl Card {
    /// Opens the card whose name holds `wanted`.
    ///
    /// # Errors
    /// If there is none that can time its own work.
    pub fn open(wanted: &str) -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::PRIMARY));
        let names: Vec<String> = adapters.iter().map(|a| a.get_info().name).collect();
        let adapter = adapters
            .into_iter()
            .find(|adapter| {
                let info = adapter.get_info();
                info.name.to_lowercase().contains(&wanted.to_lowercase())
            })
            .ok_or_else(|| anyhow!("no card {wanted:?} among {names:?}"))?;
        let info = adapter.get_info();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_features: wgpu::Features::TIMESTAMP_QUERY,
                required_limits: adapter.limits(),
                ..Default::default()
            }))?;
        // Said and gone on from: one scene that does not fit its shader must
        // not end a run over all of them.
        device.on_uncaptured_error(std::sync::Arc::new(|error| eprintln!("{error}")));
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("load"),
            source: wgpu::ShaderSource::Wgsl(LOAD.into()),
        });
        let load = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("load"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(TARGET.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        Ok(Self {
            step: queue.get_timestamp_period(),
            device,
            queue,
            name: format!("{} ({}, {})", info.name, info.backend, info.driver_info),
            load,
        })
    }

    fn target(&self, size: [u32; 2]) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            ..descriptor(size, 1, TARGET)
        })
    }

    /// Draws a scene once, over `behind`, and reads the picture back.
    ///
    /// # Errors
    /// If the card gives nothing back.
    pub fn picture(&self, stand: &Stand, size: [u32; 2], behind: [f64; 4]) -> Result<RgbaImage> {
        self.layers(&[stand], size, behind)
    }

    /// Draws scenes over each other, the first one lowest, over `behind`,
    /// and reads the picture back.
    ///
    /// # Errors
    /// If the card gives nothing back.
    pub fn layers(&self, stands: &[&Stand], size: [u32; 2], behind: [f64; 4]) -> Result<RgbaImage> {
        let target = self.target(size);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: behind[0],
                            g: behind[1],
                            b: behind[2],
                            a: behind[3],
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            for stand in stands {
                stand.draw(&mut pass, 1);
            }
        }
        let row = (size[0] * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row) * u64::from(size[1]),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            target.size(),
        );
        self.queue.submit([encoder.finish()]);
        let bytes = self.read(&buffer)?;
        let pixels = bytes
            .chunks(row as usize)
            .flat_map(|line| line[..size[0] as usize * 4].to_vec())
            .collect();
        RgbaImage::from_raw(size[0], size[1], pixels).context("a whole picture")
    }

    fn read(&self, buffer: &wgpu::Buffer) -> Result<Vec<u8>> {
        buffer.map_async(wgpu::MapMode::Read, .., |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        let bytes = buffer.get_mapped_range(..)?.to_vec();
        buffer.unmap();
        Ok(bytes)
    }

    /// Times `stands`, one after the other in each of `rounds` rounds, on a
    /// target of `size`. Each is drawn often enough to take about `lasting`
    /// milliseconds. The readings come back by stand.
    ///
    /// # Errors
    /// If the card gives no times.
    ///
    /// # Panics
    /// If it gives fewer than were asked for.
    pub fn time(
        &self,
        stands: &[&Stand],
        size: [u32; 2],
        rounds: usize,
        lasting: f64,
    ) -> Result<Vec<Vec<Reading>>> {
        let target = self.target(size);
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let queries = self.device.create_query_set(&wgpu::QuerySetDescriptor {
            label: None,
            ty: wgpu::QueryType::Timestamp,
            count: 4,
        });
        let resolved = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 32,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let back = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 32,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        // The same work whatever the target's size, so that the card's clock
        // stands as high for a small scene as for a large one.
        let area = f64::from(size[0]) * f64::from(size[1]);
        let load = (4.0 * 3840.0 * 2160.0 / area).round().clamp(1.0, 20_000.0) as u32;
        let once = |stand: &Stand, times: u32| -> Result<Reading> {
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            for (first, what) in [(0, None), (2, Some(stand))] {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    timestamp_writes: Some(wgpu::RenderPassTimestampWrites {
                        query_set: &queries,
                        beginning_of_pass_write_index: Some(first),
                        end_of_pass_write_index: Some(first + 1),
                    }),
                    ..Default::default()
                });
                if let Some(stand) = what {
                    stand.draw(&mut pass, times);
                } else {
                    pass.set_pipeline(&self.load);
                    pass.draw(0..3, 0..load);
                }
            }
            encoder.resolve_query_set(&queries, 0..4, &resolved, 0);
            encoder.copy_buffer_to_buffer(&resolved, 0, &back, 0, 32);
            self.queue.submit([encoder.finish()]);
            let bytes = self.read(&back)?;
            let ticks: Vec<u64> = bytes
                .chunks(8)
                .map(|eight| u64::from_le_bytes(eight.try_into().expect("eight")))
                .collect();
            let between = |a: usize, b: usize| {
                ticks[b].saturating_sub(ticks[a]) as f64 * f64::from(self.step) / 1e6
            };
            Ok(Reading {
                scene: between(2, 3) / f64::from(times),
                load: between(0, 1),
            })
        };
        // The card wakes, and each scene shows how often it has to be drawn.
        let mut times = Vec::new();
        for stand in stands {
            for _ in 0..6 {
                once(stand, 1)?;
            }
            let one = once(stand, 4)?.scene;
            times.push((lasting / one.max(1e-4)).ceil().clamp(1.0, 4000.0) as u32);
        }
        let mut readings = vec![Vec::new(); stands.len()];
        for round in 0..=rounds {
            for (number, stand) in stands.iter().enumerate() {
                let reading = once(stand, times[number])?;
                if round > 0 {
                    readings[number].push(reading);
                }
            }
        }
        Ok(readings)
    }
}

impl Stand {
    fn draw(&self, pass: &mut wgpu::RenderPass, times: u32) {
        pass.set_pipeline(&self.pipeline);
        for (at, group) in &self.groups {
            pass.set_bind_group(*at, group, &[]);
        }
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.corners, 0..times);
    }
}
