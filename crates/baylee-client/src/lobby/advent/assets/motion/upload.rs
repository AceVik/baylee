//! Move each batch to the render thread without extracting an Image clone.
//! The GPU texture and its bindings stay in place until the handle expires.

// PLATFORM(browser): a page starts no process that decodes, and its browser hands
// over pictures instead of pixels.
#[cfg_attr(target_arch = "wasm32", path = "upload/page.rs")]
mod way;
pub(super) use way::{Frame, MAX_STREAMS, Stream};

use super::{Clip, FRAME_PIXELS};
use bevy::{
    prelude::*,
    render::{
        ExtractSchedule, GpuResourceAppExt, MainWorld, RenderApp,
        render_resource::{TextureDescriptor, TextureDimension, TextureFormat},
        renderer::{RenderGraph, RenderGraphSystems},
    },
};
use std::sync::{Arc, atomic::AtomicBool};

#[cfg(feature = "dev-control")]
use super::probe::Probe;

#[derive(Clone)]
pub(super) struct Target {
    pub(super) id: AssetId<Image>,
    size: UVec2,
    #[cfg(feature = "dev-control")]
    probe: Option<Probe>,
}

impl Target {
    pub(super) fn new(clip: &Clip) -> Self {
        Self {
            id: clip.id,
            size: UVec2::new(clip.meta.width.into(), clip.meta.height.into()),
            #[cfg(feature = "dev-control")]
            probe: clip.probe.as_ref().map(Probe::start),
        }
    }

    fn matches(&self, texture: &TextureDescriptor<'_>) -> bool {
        texture.size.width == self.size.x
            && texture.size.height == self.size.y
            && texture.size.depth_or_array_layers == 1
            && texture.dimension == TextureDimension::D2
            && texture.sample_count == 1
            && texture.mip_level_count == 1
            && texture.format == TextureFormat::Rgba8UnormSrgb
            && texture.usage.contains(way::USAGE)
    }

    pub(super) fn restore(&self, images: &mut Assets<Image>) {
        if let Some(poster) = images.get_mut(self.id) {
            // AssetMut::into_inner marks the original poster modified once.
            // Bevy re-uploads it before drawing even when motion was disabled
            // while a previous render was still in flight.
            let _ = poster.into_inner();
        }
        #[cfg(feature = "dev-control")]
        if let Some(probe) = &self.probe {
            probe.stop();
        }
    }
}

struct Upload {
    target: Target,
    frame: Frame,
}

/// One batch per world, both bounded by the same per-render pixel budget.
/// The frame's owner recycles its storage on drop, including skipped uploads.
#[derive(Resource, Default)]
pub(super) struct Uploads {
    jobs: Vec<Upload>,
    pixels: u32,
    pub(super) gpu: Arc<AtomicBool>,
}

impl Uploads {
    pub(super) fn room_for(&self, pixels: u32) -> bool {
        self.jobs.len() < MAX_STREAMS && pixels <= FRAME_PIXELS - self.pixels
    }

    pub(super) fn push(&mut self, images: &Assets<Image>, target: &Target, frame: Frame) -> bool {
        let Some(poster) = images.get(target.id) else {
            return false;
        };
        // Sizes come from a verified, bounded poster, never from the child.
        let pixels = target.size.x * target.size.y;
        if !self.room_for(pixels)
            || !frame.is_of(target.size)
            || !target.matches(&poster.texture_descriptor)
            || poster
                .data
                .as_ref()
                .is_none_or(|data| data.len() != pixels as usize * 4)
            || self.jobs.iter().any(|job| job.target.id == target.id)
        {
            return false;
        }
        self.pixels += pixels;
        self.jobs.push(Upload {
            target: target.clone(),
            frame,
        });
        true
    }

    pub(super) fn clear(&mut self) {
        self.jobs.clear();
        self.pixels = 0;
    }
}

fn extract(mut main: ResMut<MainWorld>, mut ready: ResMut<Uploads>) {
    // At most the current batch survives a renderer pause or device reset.
    // Swap the vectors, preserving both capacities without copying pixels.
    ready.clear();
    let mut pending = main.resource_mut::<Uploads>();
    std::mem::swap(&mut *ready, &mut *pending);
}

pub(super) fn install(app: &mut App) -> bool {
    let Some(render) = app.get_sub_app_mut(RenderApp) else {
        // Headless clients have no reason to open a decoder.
        return false;
    };
    let uploads = Uploads::default();
    render
        .insert_resource(Uploads {
            gpu: uploads.gpu.clone(),
            ..default()
        })
        .init_gpu_resource::<way::Accelerator>()
        .add_systems(ExtractSchedule, extract)
        .add_systems(RenderGraph, way::write.in_set(RenderGraphSystems::Begin));
    app.insert_resource(uploads);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{ecs::system::RunSystemOnce, render::render_resource::TextureUsages};
    use std::time::Duration;

    fn pixel(id: AssetId<Image>) -> Target {
        Target {
            id,
            size: UVec2::ONE,
            #[cfg(feature = "dev-control")]
            probe: None,
        }
    }

    #[test]
    fn extraction_moves_the_same_allocation_and_never_replays_a_stale_batch() {
        let mut images = Assets::<Image>::default();
        let handle = images.add(Image::default());
        let frame = Frame::synthetic(vec![123; 4], Duration::ZERO);
        let address = frame.data.as_ptr();
        let mut pending = Uploads::default();
        assert!(pending.push(&images, &pixel(handle.id()), frame));
        let mut main = MainWorld::default();
        main.insert_resource(pending);
        let mut render = World::new();
        render.insert_resource(main);
        render.init_resource::<Uploads>();
        render.run_system_once(extract).unwrap();
        let ready = render.resource::<Uploads>();
        assert_eq!(ready.jobs.len(), 1);
        assert_eq!(ready.jobs[0].frame.data.as_ptr(), address);
        assert_eq!(ready.pixels, 1);
        let main = render.resource::<MainWorld>();
        assert!(main.resource::<Uploads>().jobs.is_empty());
        assert_eq!(main.resource::<Uploads>().pixels, 0);

        // Simulate skipping render submission after a device reset.
        render.run_system_once(extract).unwrap();
        assert!(render.resource::<Uploads>().jobs.is_empty());
        assert!(
            render
                .resource::<MainWorld>()
                .resource::<Uploads>()
                .jobs
                .is_empty()
        );
    }

    #[test]
    fn packed_uploads_match_the_original_dimensions_and_native_length() {
        let mut images = Assets::<Image>::default();
        let mut uploads = Uploads::default();
        let handle = images.add(Image::default());
        let target = pixel(handle.id());
        let packed = |width| {
            Frame::for_gpu(&baylee_avif::Frame {
                width,
                height: 1,
                y: vec![180; width as usize],
                u: vec![128],
                v: vec![128],
                ..default()
            })
        };
        // A 2x1 YUV image can also be four bytes, as long as a 1x1 RGBA image.
        // The layout is mandatory even when the byte counts happen to match.
        assert!(!uploads.push(&images, &target, packed(2)));
        let mut extra = packed(1);
        extra.data.push(255);
        assert!(!uploads.push(&images, &target, extra));
        assert!(uploads.push(&images, &target, packed(1)));
        assert_eq!(uploads.jobs[0].frame.data.len(), 3);
    }

    #[test]
    fn uploads_refuse_invalid_texture_targets_and_excess_jobs() {
        let mut images = Assets::<Image>::default();
        let mut uploads = Uploads::default();
        let frame = || Frame::synthetic(vec![123; 4], Duration::ZERO);
        let handle = images.add(Image::default());
        let target = pixel(handle.id());
        let mut desc = Image::default().texture_descriptor;
        assert!(target.matches(&desc));
        desc.size.width = 2;
        assert!(!target.matches(&desc));
        desc.size.width = 1;
        desc.format = TextureFormat::Bgra8UnormSrgb;
        assert!(!target.matches(&desc));
        desc.format = TextureFormat::Rgba8UnormSrgb;
        desc.usage.remove(TextureUsages::COPY_DST);
        assert!(!target.matches(&desc));
        images.remove(handle.id());
        assert!(!uploads.push(&images, &target, frame()));
        for _ in 0..MAX_STREAMS {
            let handle = images.add(Image::default());
            assert!(uploads.push(&images, &pixel(handle.id()), frame()));
        }
        let extra = images.add(Image::default());
        assert!(!uploads.push(&images, &pixel(extra.id()), frame()));
        uploads.clear();
        assert!(uploads.push(&images, &pixel(extra.id()), frame()));
    }
}
