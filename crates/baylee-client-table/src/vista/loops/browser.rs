//! The reel of a page: the browser's own decoder, and its pictures copied to
//! a texture by the browser, on the GPU.
//!
// PLATFORM(browser): a page has no thread to decode on and no planes to
// upload. The browser decodes in its own process and hands over whole
// pictures, so nothing of a film passes through the page's main thread but
// the packets, about a hundred thousand bytes each.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use baylee_avif::browser::{Decoder, Picture, decodes};
use baylee_avif::{Backend, Bounds};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    Extent3d, Origin3d, TextureAspect, TextureFormat, TextureUsages,
};
use bevy::render::renderer::RenderQueue;
use bevy::render::texture::GpuImage;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;

use super::download::Rendition;
use super::{Film, Loop, Loops, Planes, Still};

/// The shader is handed RGB, not luma and chroma.
pub(super) const WHOLE: bool = true;

/// The cover never waits for a film: the page shows its still at once, and
/// the film comes in over it once it has crossed the network.
pub(super) const COVERS: bool = false;

/// How often in a row a browser may take a decoder away before the still is
/// left standing. It does so on a page long in the background.
const TRIES: u8 = 3;

/// This platform's part of a [`Loop`]. The wasm has one thread, and the
/// browser's objects belong to it.
pub(super) struct Reel(SendWrapper<RefCell<State>>);

#[derive(Default)]
struct State {
    film: Option<Film>,
    keep: Duration,
    decoder: Option<Decoder>,
    unseen_since: Option<Instant>,
    lost: u8,
}

impl Default for Reel {
    fn default() -> Self {
        Self(SendWrapper::new(RefCell::default()))
    }
}

impl Reel {
    #[allow(clippy::unnecessary_wraps)] // the desktop's may have no thread for it
    pub(super) fn run(lp: &Arc<Loop>, film: Film, keep: Duration) -> Option<()> {
        let mut state = lp.reel.0.borrow_mut();
        state.film = Some(film);
        state.keep = keep;
        Some(())
    }

    /// Nothing to wake: [`copy`] looks at every frame.
    #[allow(clippy::unused_self)]
    pub(super) fn wake(&self) {}
}

impl State {
    /// The picture to show now, if there is a newer one than on screen.
    fn turn(&mut self, lp: &Loop) -> Option<Picture> {
        let film = self.film.as_ref()?;
        let decoder = match &mut self.decoder {
            Some(decoder) => decoder,
            none => {
                match Decoder::open(Arc::clone(&film.bytes), film.backend, &Bounds::SHIPPED_LOOP) {
                    Ok(opened) => none.insert(opened),
                    Err(error) => {
                        lp.fail(&error);
                        return None;
                    }
                }
            }
        };
        let playhead = lp.playhead_for(lp.generation.load(Ordering::Acquire));
        let at = decoder.position();
        decoder.skip(lp.caught_up(at, playhead) - at);
        if let Err(error) = decoder.feed() {
            self.lost += 1;
            if self.lost >= TRIES {
                lp.fail(&error);
            }
            self.rest(lp);
            return None;
        }
        // Frame zero goes into both textures, however late it comes.
        if lp.showing() {
            decoder.due(playhead)
        } else {
            decoder.oldest()
        }
    }

    /// Gives the decoder and its pictures back to the browser.
    fn rest(&mut self, lp: &Loop) {
        if self.decoder.take().is_some() {
            lp.showing.store(false, Ordering::Release);
            lp.generation.fetch_add(1, Ordering::AcqRel);
        }
    }
}

/// Two whole pictures for a loop of `size`: the running frame, and the first.
pub(super) fn planes(images: &mut Assets<Image>, size: UVec2) -> Planes {
    let [now, first] = [(); 2].map(|()| {
        let handle = super::blank(images, size, TextureFormat::Rgba8UnormSrgb);
        if let Some(mut image) = images.get_mut(&handle) {
            // What the browser's copy into a texture asks of it.
            image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
                | TextureUsages::COPY_DST
                | TextureUsages::RENDER_ATTACHMENT;
        }
        handle
    });
    [
        now.clone(),
        now.clone(),
        now,
        first.clone(),
        first.clone(),
        first,
    ]
}

/// Render-world system: puts each loop's due picture into its texture.
pub(super) fn copy(
    loops: Option<Res<Loops>>,
    images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
) {
    let Some(loops) = loops else {
        return;
    };
    for lp in loops.iter() {
        let mut state = lp.reel.0.borrow_mut();
        let needed = lp.active.load(Ordering::Acquire) || lp.warm.load(Ordering::Acquire);
        if !needed || lp.failed.load(Ordering::Acquire) {
            let since = *state.unseen_since.get_or_insert_with(Instant::now);
            if since.elapsed() >= state.keep {
                state.rest(lp);
            }
            continue;
        }
        state.unseen_since = None;
        let Some([now, _, _, first, ..]) = lp.planes() else {
            continue;
        };
        let ready = |handle: &Handle<Image>| images.get(handle.id()).is_some();
        if lp.paused.load(Ordering::Acquire) || !(ready(&now) && ready(&first)) {
            continue;
        }
        let Some(picture) = state.turn(lp) else {
            continue;
        };
        let targets = if lp.showing() {
            &[now][..]
        } else {
            &[now, first][..]
        };
        let shown = targets
            .iter()
            .filter_map(|handle| images.get(handle.id()))
            .all(|gpu| put(&queue, &picture, gpu, lp.size));
        if shown {
            state.lost = 0;
            lp.showing.store(true, Ordering::Release);
        } else {
            lp.fail(&"a picture is not of the track's size");
        }
    }
}

/// Copies one picture, which the browser converts to sRGB on the way.
fn put(queue: &RenderQueue, picture: &Picture, target: &GpuImage, size: UVec2) -> bool {
    let frame = picture.frame();
    // A picture the browser took back has no size, and copying it would throw.
    if (frame.display_width(), frame.display_height()) != (size.x, size.y) {
        return false;
    }
    queue.copy_external_image_to_texture(
        &wgpu::CopyExternalImageSourceInfo {
            source: wgpu::ExternalImageSource::VideoFrame(
                // The handle, not the browser's `clone()`: that is a second
                // frame, which somebody would have to close as well.
                <web_sys::VideoFrame as Clone>::clone(frame),
            ),
            origin: wgpu::Origin2d::ZERO,
            flip_y: false,
        },
        wgpu::CopyExternalImageDestInfo {
            texture: &*target.texture,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
            color_space: wgpu::PredefinedColorSpace::Srgb,
            premultiplied_alpha: false,
        },
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
    );
    true
}

/// The two sizes a film comes in.
const FULL: (u32, u32) = (3840, 2160);
const SMALL: (u32, u32) = (1280, 720);

/// The films this browser plays. Hardware takes the full picture, as on the
/// desktop. Without it the browser's software decoder does, off the main
/// thread, where the machine has the cores the desktop's asks for, and the
/// small AV1 track otherwise. A phone always takes the small ones, and so does
/// a machine with little memory: the full picture takes some 150 MB of it.
///
/// None of them is fetched against what the visitor asked of their browser:
/// a pair is some 33 MB.
pub(super) async fn rendition() -> Result<Rendition, Still> {
    if let Some(still) = asked_not_to() {
        return Err(still);
    }
    let modest = handheld() || little_memory();
    let size = if modest { SMALL } else { FULL };
    for (backend, codec) in [
        (Backend::HardwareAv1, "av01.0.13M.08"),
        (Backend::HardwareHevc, "hvc1.1.6.L153.B0"),
    ] {
        if decodes(codec, size, true).await {
            return Ok(Rendition {
                backend,
                small: modest,
            });
        }
    }
    let cores = web_sys::window().map_or(1.0, |w| w.navigator().hardware_concurrency());
    if !decodes("av01.0.13M.08", SMALL, false).await {
        return Err(Still::NoDecoder);
    }
    Ok(Rendition {
        backend: Backend::SoftwareAv1,
        small: modest || cores < 8.0,
    })
}

#[wasm_bindgen]
extern "C" {
    /// `navigator.connection`, which Safari and Firefox do not have.
    type Connection;
    #[wasm_bindgen(method, getter, js_name = saveData)]
    fn save_data(this: &Connection) -> Option<bool>;
    #[wasm_bindgen(method, getter, js_name = type)]
    fn kind(this: &Connection) -> Option<String>;
}

/// What the visitor's browser or system says against a film.
fn asked_not_to() -> Option<Still> {
    if matches_media("(prefers-reduced-motion: reduce)") {
        return Some(Still::LessMotion);
    }
    let navigator = web_sys::window()?.navigator();
    let connection = Reflect::get(&navigator, &"connection".into())
        .ok()
        .filter(JsValue::is_object)
        .map(JsCast::unchecked_into::<Connection>);
    let saving = connection.is_some_and(|connection| {
        // No page is told whether a network is metered; a mobile one mostly is.
        connection.save_data() == Some(true) || connection.kind().as_deref() == Some("cellular")
    });
    (saving || matches_media("(prefers-reduced-data: reduce)")).then_some(Still::SavingData)
}

fn matches_media(query: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.match_media(query).ok().flatten())
        .is_some_and(|query| query.matches())
}

/// Whether the machine has 4 GB or less, as far as the browser tells: Chrome
/// and its kin round it down to a power of two, the others say nothing.
fn little_memory() -> bool {
    let gigabytes = web_sys::window()
        .and_then(|window| Reflect::get(&window.navigator(), &"deviceMemory".into()).ok())
        .and_then(|gigabytes| gigabytes.as_f64());
    gigabytes.is_some_and(|gigabytes| gigabytes <= 4.0)
}

/// A telephone's screen: fingers, and a short side no window needs.
fn handheld() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let coarse = matches_media("(pointer: coarse) and (any-pointer: coarse) and (hover: none)");
    let side = window
        .screen()
        .ok()
        .and_then(|screen| Some(screen.width().ok()?.min(screen.height().ok()?)));
    coarse && side.is_some_and(|side| side < 700)
}

/// Runs `work` beside the client's frames. It mostly waits for the browser.
#[allow(clippy::unnecessary_wraps)] // the desktop's may have no thread for it
pub(super) fn background<F: Future<Output = ()> + 'static>(
    work: impl FnOnce() -> F,
) -> std::io::Result<()> {
    wasm_bindgen_futures::spawn_local(work());
    Ok(())
}
