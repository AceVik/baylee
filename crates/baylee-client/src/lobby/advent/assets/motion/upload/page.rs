//! A page's frames: whole pictures from the browser's own decoder, drawn into the
//! poster's texture.
use super::Uploads;
use baylee_avif::{
    Backend, Bounds, CosmeticTracks,
    browser::{
        Decoder, Picture,
        paint::{Painter, caught, is_clean},
    },
};
use bevy::{
    prelude::*,
    render::{
        render_asset::RenderAssets, render_resource::TextureUsages, renderer::RenderDevice,
        texture::GpuImage,
    },
};
use send_wrapper::SendWrapper;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::TryRecvError,
    },
    time::Duration,
};
use wasm_bindgen::JsValue;

/// How many play at once: each is a decoder of the browser's with pictures of its own.
/// A sleeve and a mat for each of four seats. What is beyond takes turns.
pub(in super::super) const MAX_STREAMS: usize = 8;

/// What the poster's texture must allow.
pub(super) const USAGE: TextureUsages = TextureUsages::RENDER_ATTACHMENT;

/// How much of the film one picture stands for at least, a little below a thirtieth of
/// a second: of a faster film, some pictures are left out.
const STEP_NS: u64 = 30_000_000;

/// How often in a row a browser may take a decoder away before the poster is left
/// standing. It does so on a page long in the background.
const TRIES: u8 = 3;

/// A decoded picture, and how long the film had come since the one before.
pub(in super::super) struct Frame {
    picture: SendWrapper<Picture>,
    pub(in super::super) duration: Duration,
}

impl Frame {
    /// One the browser took back has no size, and drawing it would throw.
    pub(super) fn is_of(&self, size: UVec2) -> bool {
        let frame = self.picture.frame();
        (frame.display_width(), frame.display_height()) == (size.x, size.y)
    }
}

/// A film being decoded for one poster. The browser does it beside the page's thread.
pub(in super::super) struct Stream {
    film: Arc<[u8]>,
    decoder: SendWrapper<Decoder>,
    shown_ns: Option<u64>,
    lost: u8,
    drawn: Arc<AtomicBool>,
}

fn open(film: &Arc<[u8]>) -> Option<SendWrapper<Decoder>> {
    let film = Arc::clone(film);
    Decoder::open(film, Backend::SoftwareAv1, &Bounds::COSMETIC)
        .ok()
        .map(SendWrapper::new)
}

impl Stream {
    /// Opens the film in `webp`, a file already approved. `drawn` says whether the
    /// graphics device takes such pictures.
    pub(in super::super) fn start(
        webp: Arc<[u8]>,
        width: u16,
        height: u16,
        drawn: Arc<AtomicBool>,
    ) -> Option<Self> {
        // A page asks for the form that every device plays, never for HEVC.
        let CosmeticTracks::Avif { avif, .. } = baylee_avif::cosmetic_tracks(&webp)? else {
            return None;
        };
        let track = baylee_avif::cosmetic_sequence(&webp).ok()?.colour;
        if (track.width, track.height) != (width.into(), height.into()) {
            return None;
        }
        let film = Arc::from(avif);
        Some(Self {
            decoder: open(&film)?,
            film,
            shown_ns: None,
            lost: 0,
            drawn,
        })
    }

    /// The next picture, if it is there. Nothing waits for it.
    pub(in super::super) fn try_recv(&mut self) -> Result<Frame, TryRecvError> {
        if !self.drawn.load(Ordering::Relaxed) {
            return Err(TryRecvError::Disconnected);
        }
        if self.decoder.feed().is_err() {
            self.lost += 1;
            if self.lost >= TRIES {
                return Err(TryRecvError::Disconnected);
            }
            self.decoder = open(&self.film).ok_or(TryRecvError::Disconnected)?;
            self.shown_ns = None;
            return Err(TryRecvError::Empty);
        }
        let from = self.shown_ns.map_or(0, |shown| shown + STEP_NS);
        let picture = self.decoder.from(from).ok_or(TryRecvError::Empty)?;
        let due = picture.due_ns();
        let duration = self.shown_ns.map_or(0, |shown| due - shown);
        self.shown_ns = Some(due);
        self.lost = 0;
        Ok(Frame {
            picture: SendWrapper::new(picture),
            duration: Duration::from_nanos(duration),
        })
    }
}

/// The pipeline that draws the pictures, once there was one to draw. Bevy
/// re-initialises it after device loss.
#[derive(Resource)]
pub(super) struct Accelerator(Option<SendWrapper<Painter>>);

impl FromWorld for Accelerator {
    fn from_world(world: &mut World) -> Self {
        let drawn = &world.resource::<Uploads>().gpu;
        drawn.store(true, Ordering::Relaxed);
        Self(None)
    }
}

impl Accelerator {
    fn draw(
        &mut self,
        ready: &Uploads,
        images: &RenderAssets<GpuImage>,
        device: &RenderDevice,
    ) -> Result<(), JsValue> {
        let device = device.wgpu_device().as_webgpu();
        let device: &JsValue = device.ok_or("no WebGPU device")?;
        let ((), errors) = caught(device, || {
            let painter = match &mut self.0 {
                Some(painter) => painter,
                none => none.insert(SendWrapper::new(Painter::new(device)?)),
            };
            for job in &ready.jobs {
                // The texture may still be waiting for Bevy's asset budget.
                let Some(gpu) = images
                    .get(job.target.id)
                    .filter(|gpu| job.target.matches(&gpu.texture_descriptor))
                else {
                    continue;
                };
                let texture = gpu.texture.as_webgpu().ok_or("no WebGPU texture")?;
                painter.paint(job.frame.picture.frame(), &[texture])?;
            }
            Ok(())
        })?;
        let drawn = Arc::clone(&ready.gpu);
        wasm_bindgen_futures::spawn_local(async move {
            if !is_clean(errors).await {
                drawn.store(false, Ordering::Relaxed);
                warn!("The graphics device refuses moving artwork. The posters stay.");
            }
        });
        Ok(())
    }
}

/// Render-world system: draws each due picture before the frame that shows it.
pub(super) fn write(
    mut ready: ResMut<Uploads>,
    images: Res<RenderAssets<GpuImage>>,
    device: Res<RenderDevice>,
    mut accelerator: ResMut<Accelerator>,
) {
    if ready.jobs.is_empty() {
        return;
    }
    if let Err(error) = accelerator.draw(&ready, &images, &device) {
        ready.gpu.store(false, Ordering::Relaxed);
        warn!("Moving artwork cannot be drawn: {error:?}. The posters stay.");
    }
    ready.clear();
}
