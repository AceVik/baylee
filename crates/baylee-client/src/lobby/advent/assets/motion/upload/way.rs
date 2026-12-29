//! The desktop's frames: planes from the process that decodes them, turned into the
//! poster's texture by a compute shader, or RGBA written over it.

mod compute;

use super::Uploads;
pub(in super::super) use crate::cosmetic_frames::{Frame, Stream};
use bevy::{
    prelude::*,
    render::{
        render_asset::RenderAssets,
        render_resource::{TexelCopyBufferLayout, TextureUsages},
        renderer::{RenderAdapter, RenderAdapterInfo, RenderContext, RenderDevice, RenderQueue},
        texture::GpuImage,
    },
};
use std::sync::atomic::Ordering;

/// Allow a distinct sleeve and mat for each of the eight seats. Keep the
/// per-render upload budget independent of how many tracks are playing.
pub(in super::super) const MAX_STREAMS: usize = 16;

/// What the poster's texture must allow.
pub(super) const USAGE: TextureUsages = TextureUsages::COPY_DST;

impl Frame {
    pub(super) fn is_of(&self, size: UVec2) -> bool {
        self.packed.map_or_else(
            || self.data.len() == size.element_product() as usize * 4,
            |planes| planes.matches(size.x, size.y, self.data.len()),
        )
    }
}

/// Bevy re-initialises this resource after device loss. The shared flag only
/// selects a wire representation. No GPU objects cross the thread boundary.
#[derive(Resource)]
pub(super) struct Accelerator(Option<compute::Kernel>);

impl FromWorld for Accelerator {
    fn from_world(world: &mut World) -> Self {
        let available = !crate::gpu::is_software(world.resource::<RenderAdapterInfo>().device_type)
            && world
                .resource::<RenderAdapter>()
                .get_downlevel_capabilities()
                .flags
                .contains(wgpu::DownlevelFlags::COMPUTE_SHADERS);
        let kernel = if available {
            compute::Kernel::new(world.resource::<RenderDevice>().wgpu_device())
        } else {
            None
        };
        world
            .resource::<Uploads>()
            .gpu
            .store(kernel.is_some(), Ordering::Relaxed);
        Self(kernel)
    }
}

pub(super) fn write(
    mut ready: ResMut<Uploads>,
    images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
    device: Res<RenderDevice>,
    mut context: RenderContext,
    mut accelerator: ResMut<Accelerator>,
) {
    let mut batch = compute::Batch::default();
    for job in &ready.jobs {
        let target = &job.target;
        let Some(gpu) = images.get(target.id) else {
            // The texture may still be waiting for Bevy's asset budget.
            // The next due frame will try it again without building a queue.
            continue;
        };
        if !target.matches(&gpu.texture_descriptor) {
            continue;
        }
        if let Some(planes) = job.frame.packed {
            batch.push(&gpu.texture, planes, &job.frame.data);
            continue;
        }
        // Queue writes accept tight row pitches even for odd-width posters.
        // wgpu copies the data before returning, so it is safe to recycle.
        queue.write_texture(
            gpu.texture.as_image_copy(),
            &job.frame.data,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(target.size.x * 4),
                rows_per_image: Some(target.size.y),
            },
            gpu.texture_descriptor.size,
        );
        #[cfg(feature = "dev-control")]
        if let Some(probe) = &target.probe {
            probe.record(&job.frame.data);
        }
    }
    if let Some(kernel) = &mut accelerator.0 {
        if batch.is_empty() {
            kernel.idle();
        } else if kernel
            .convert(
                device.wgpu_device(),
                &queue,
                context.command_encoder(),
                &batch,
            )
            .is_none()
        {
            // Drop this batch and any packed frame in flight. All workers
            // resume as RGBA on the same timeline, without blocking render.
            ready.gpu.store(false, Ordering::Relaxed);
            accelerator.0 = None;
            warn!("Cosmetic compute disabled. Continuing with worker conversion.");
        } else {
            #[cfg(feature = "dev-control")]
            for job in &ready.jobs {
                if job.frame.packed.is_some()
                    && let Some(probe) = &job.target.probe
                    && images
                        .get(job.target.id)
                        .is_some_and(|gpu| job.target.matches(&gpu.texture_descriptor))
                {
                    probe.record(&job.frame.data);
                }
            }
        }
    }
    ready.clear();
}
