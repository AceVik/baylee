//! One native upload and one compute dispatch for all due images. The output
//! is copied into existing sRGB textures, so every Bevy consumer sees the
//! animation without a custom material or a second transfer function.

use super::MAX_STREAMS;
use crate::cosmetic_frames::Packed;
use wgpu::{Buffer, BufferSize, BufferUsages, Device, Queue};

const SHADER: &str = include_str!("convert.wgsl");
const LABEL: Option<&str> = Some("cosmetic YUV conversion");
const WORKGROUP: u32 = 64;
const TILE: u32 = WORKGROUP * 512;
const HEADER: usize = 12 * 4;
// At most 5.2M pixels, plus 16 * 2048 rows with <= 63 pixels
// of pitch padding per row. Both buffers are capped independently.
const LIMIT: u64 = 32 << 20;
const RELEASE_AFTER: u32 = 60;

// Keep a high-water mark with less than 64 KiB of slack per buffer. The
// common mat + sleeve crosses the 8 MiB boundary by only a few rows.
fn capacity(bytes: u64) -> Option<u64> {
    let rounded = bytes.checked_next_multiple_of(64 << 10)?;
    (1..=LIMIT).contains(&rounded).then_some(rounded)
}

#[derive(Clone, Copy)]
struct Picture<'a> {
    texture: &'a wgpu::Texture,
    data: &'a [u8],
    colour: Packed,
    offset: u32,
    pitch: u32,
}

#[derive(Default)]
pub(super) struct Batch<'a> {
    pictures: [Option<Picture<'a>>; MAX_STREAMS],
    count: usize,
    tiles: u32,
    payload: usize,
    output: u32,
}

impl<'a> Batch<'a> {
    pub(super) fn is_empty(&self) -> bool {
        self.count == 0
    }

    // All bounds are checked in Uploads::push. In particular, dimensions
    // are constrained by the poster and aggregate pixel budget.
    pub(super) fn push(&mut self, texture: &'a wgpu::Texture, colour: Packed, data: &'a [u8]) {
        let (width, height) = (texture.width(), texture.height());
        let pitch = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        self.pictures[self.count] = Some(Picture {
            texture,
            data,
            colour,
            offset: self.output,
            pitch,
        });
        self.count += 1;
        self.tiles += (width * height).div_ceil(TILE);
        self.payload += data.len();
        self.output += pitch * height;
    }

    fn input_bytes(&self) -> u64 {
        (self.tiles as usize * HEADER + self.payload).next_multiple_of(4) as u64
    }

    fn stage(&self, mut view: wgpu::QueueWriteBufferView) {
        let mut body = self.tiles as usize * HEADER;
        let mut head = 0;
        for pic in self.pictures.iter().flatten() {
            let width = pic.texture.width();
            let height = pic.texture.height();
            let [r, gu, gv, b] = pic.colour.matrix.coefficients().map(f32::to_bits);
            for first in (0..width * height).step_by(TILE as usize) {
                let header = [
                    width,
                    height,
                    first,
                    u32::try_from(body).expect("input under 32 MiB"),
                    pic.offset / 4,
                    pic.pitch / 4,
                    u32::from(pic.colour.alpha()),
                    u32::from(pic.colour.full_range),
                    r,
                    gu,
                    gv,
                    b,
                ]
                .map(u32::to_le_bytes);
                view.slice(head..head + HEADER)
                    .copy_from_slice(header.as_flattened());
                head += HEADER;
            }
            view.slice(body..body + pic.data.len())
                .copy_from_slice(pic.data);
            body += pic.data.len();
        }
        let padding = view.len() - body;
        if padding > 0 {
            view.slice(body..).copy_from_slice(&[0; 3][..padding]);
        }
    }

    fn copy(&self, encoder: &mut wgpu::CommandEncoder, buffer: &Buffer) {
        for pic in self.pictures.iter().flatten() {
            encoder.copy_buffer_to_texture(
                wgpu::TexelCopyBufferInfo {
                    buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: u64::from(pic.offset),
                        bytes_per_row: Some(pic.pitch),
                        rows_per_image: Some(pic.texture.height()),
                    },
                },
                pic.texture.as_image_copy(),
                pic.texture.size(),
            );
        }
    }
}

struct Scratch {
    input: Buffer,
    output: Buffer,
    binding: wgpu::BindGroup,
}

impl Scratch {
    fn new(device: &Device, pipeline: &wgpu::ComputePipeline, input: u64, output: u64) -> Self {
        let buffer = |size: u64, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: LABEL,
                size,
                usage: BufferUsages::STORAGE | usage,
                mapped_at_creation: false,
            })
        };
        let input = buffer(input, BufferUsages::COPY_DST);
        let output = buffer(output, BufferUsages::COPY_SRC);
        let binding = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: LABEL,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: input.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        Self {
            input,
            output,
            binding,
        }
    }
}

fn supported(limits: &wgpu::Limits) -> bool {
    cfg!(target_endian = "little")
        && limits.max_storage_buffers_per_shader_stage >= 2
        && limits.max_storage_buffer_binding_size >= LIMIT
        && limits.max_buffer_size >= LIMIT
        && limits.max_compute_invocations_per_workgroup >= WORKGROUP
        && limits.max_compute_workgroup_size_x >= WORKGROUP
        && limits.max_compute_workgroups_per_dimension >= TILE / WORKGROUP
}

// Only at device setup and when the batch outgrows its high-water mark.
// Native wgpu resolves these error scopes without waiting for submitted work.
fn checked<T>(device: &Device, make: impl FnOnce() -> T) -> Option<T> {
    let oom = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let invalid = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let result = make();
    for scope in [invalid, internal, oom] {
        if let Some(error) = bevy::tasks::block_on(scope.pop()) {
            bevy::log::warn!("Cosmetic compute unavailable: {error}");
            return None;
        }
    }
    Some(result)
}

pub(super) struct Kernel {
    pipeline: wgpu::ComputePipeline,
    scratch: Option<Scratch>,
    idle: u32,
}

impl Kernel {
    pub(super) fn new(device: &Device) -> Option<Self> {
        if !supported(&device.limits()) {
            return None;
        }
        let pipeline = checked(device, || {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: LABEL,
                source: wgpu::ShaderSource::Wgsl(SHADER.into()),
            });
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: LABEL,
                layout: None,
                module: &module,
                entry_point: Some("convert"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        })?;
        Some(Self {
            pipeline,
            scratch: None,
            idle: 0,
        })
    }

    pub(super) fn idle(&mut self) {
        self.idle = self.idle.saturating_add(1);
        if self.idle >= RELEASE_AFTER {
            self.scratch = None;
        }
    }

    fn reserve(
        &mut self,
        device: &Device,
        input: u64,
        output: u64,
    ) -> Option<(&Scratch, &wgpu::ComputePipeline)> {
        let input = capacity(input)?;
        let output = capacity(output)?;
        let (prev_in, prev_out) = self
            .scratch
            .as_ref()
            .map_or((0, 0), |s| (s.input.size(), s.output.size()));
        if input > prev_in || output > prev_out {
            self.scratch = checked(device, || {
                Scratch::new(
                    device,
                    &self.pipeline,
                    prev_in.max(input),
                    prev_out.max(output),
                )
            });
        }
        Some((self.scratch.as_ref()?, &self.pipeline))
    }

    pub(super) fn convert(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut wgpu::CommandEncoder,
        batch: &Batch<'_>,
    ) -> Option<()> {
        self.idle = 0;
        let size = batch.input_bytes();
        let (scratch, pipeline) = self.reserve(device, size, u64::from(batch.output))?;
        batch.stage(queue.write_buffer_with(&scratch.input, 0, BufferSize::new(size)?)?);
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: LABEL,
                timestamp_writes: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &scratch.binding, &[]);
            pass.dispatch_workgroups(TILE / WORKGROUP, batch.tiles, 1);
        }
        batch.copy(encoder, &scratch.output);
        Some(())
    }
}

#[cfg(test)]
mod tests;
