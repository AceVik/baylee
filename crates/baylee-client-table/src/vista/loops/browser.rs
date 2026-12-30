//! The reel of a page: the browser's own decoder, and its pictures drawn into
//! a texture on the GPU.
//!
// PLATFORM(browser): a page has no thread to decode on and no planes to
// upload. The browser decodes in its own process and hands over whole
// pictures, so nothing of a film passes through the page's main thread but
// the packets, about a hundred thousand bytes each.

mod still;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Duration;

use baylee_avif::browser::paint::{Painter, caught, is_clean};
use baylee_avif::browser::{Decoder, Picture, decodes, object};
use baylee_avif::{Backend, Bounds};
use baylee_client_core::graphics::{FilmSilence, FilmWindow};
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::renderer::RenderDevice;
use bevy::render::texture::GpuImage;
use send_wrapper::SendWrapper;
use wasm_bindgen::prelude::{Closure, wasm_bindgen};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Array, Object, Promise, Reflect};

pub(super) use self::still::install as stills;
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
    painter: Option<Painter>,
    unseen_since: Option<Instant>,
    lost: u8,
    told: Rc<Cell<Told>>,
    /// Whether the pictures come in time: how they came so far, when that was
    /// last looked at, and what the newest was due at.
    window: FilmWindow,
    looked: Option<Instant>,
    newest_ns: u64,
    /// Whether the decoder answers at all, and when that was last looked at.
    silence: FilmSilence,
    fed: Option<Instant>,
}

/// What the device said to this decoder's pictures. It answers a moment after
/// they are drawn, and until it took the first, the still stands.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Told {
    #[default]
    NothingYet,
    Asked,
    Taken,
    Refused,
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
        rest_when_hidden(Arc::downgrade(lp), keep);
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
                if film.hardware_only && film.backend == Backend::SoftwareAv1 {
                    return None;
                }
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
        let fed = decoder.feed().map_err(|error| error.to_string());
        let now = Instant::now();
        let before = self.fed.replace(now).unwrap_or(now);
        let silent = self
            .silence
            .observe((now - before).as_secs_f32(), decoder.is_waiting());
        let answers = fed.and_then(|()| {
            if silent {
                return Err("the browser's decoder fell silent".to_owned());
            }
            Ok(())
        });
        if let Err(error) = answers {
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

    /// Puts `picture` into each of `targets`.
    fn show(
        &mut self,
        picture: &Picture,
        size: UVec2,
        targets: &[&GpuImage],
        device: &RenderDevice,
    ) -> Result<(), String> {
        let frame = picture.frame();
        // One the browser took back has no size, and drawing it would throw.
        if (frame.display_width(), frame.display_height()) != (size.x, size.y) {
            return Err("a picture is not of the track's size".to_owned());
        }
        let targets: Vec<&JsValue> = targets
            .iter()
            .filter_map(|target| Some(target.texture.as_webgpu()?.as_ref()))
            .collect();
        let device = device.wgpu_device().as_webgpu();
        let device: &JsValue = device.ok_or("no WebGPU device")?;
        let ((), errors) = caught(device, || {
            let painter = match &mut self.painter {
                Some(painter) => painter,
                none => none.insert(Painter::new(device)?),
            };
            painter.paint(frame, &targets)
        })
        .map_err(|error| format!("a picture is refused: {error:?}"))?;
        if self.told.get() == Told::NothingYet {
            self.told.set(Told::Asked);
        }
        let told = Rc::clone(&self.told);
        wasm_bindgen_futures::spawn_local(async move {
            if !is_clean(errors).await {
                told.set(Told::Refused);
            } else if told.get() == Told::Asked {
                told.set(Told::Taken);
            }
        });
        self.newest_ns = picture.due_ns();
        Ok(())
    }

    /// Whether the pictures on screen are too late for most of a while.
    fn is_late(&mut self, playhead: u64) -> bool {
        let now = Instant::now();
        let Some(before) = self.looked.replace(now) else {
            return false;
        };
        let behind = Duration::from_nanos(playhead.saturating_sub(self.newest_ns));
        self.window
            .observe((now - before).as_secs_f32(), behind.as_secs_f32())
    }

    /// Gives the decoder and its pictures back to the browser.
    fn rest(&mut self, lp: &Loop) {
        self.told = Rc::default();
        self.window = FilmWindow::default();
        self.looked = None;
        self.newest_ns = 0;
        self.silence = FilmSilence::default();
        self.fed = None;
        if self.decoder.take().is_some() {
            lp.showing.store(false, Ordering::Release);
            lp.generation.fetch_add(1, Ordering::AcqRel);
        }
    }
}

/// Gives a film's decoder and pictures back when the tab has been hidden for
/// `keep`. A hidden tab draws no frames, so [`copy`] would never do it.
fn rest_when_hidden(lp: Weak<Loop>, keep: Duration) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let page = document.clone();
    let hidden = Closure::<dyn FnMut()>::new(move || {
        if !page.hidden() {
            return;
        }
        let (page, lp) = (page.clone(), Weak::clone(&lp));
        wasm_bindgen_futures::spawn_local(async move {
            crate::beside::after(keep).await;
            // Back again meanwhile, or only for a moment: nothing to do.
            if page.hidden()
                && let Some(lp) = lp.upgrade()
            {
                lp.reel.0.borrow_mut().rest(&lp);
            }
        });
    });
    // It listens for as long as the page is open, as its film is kept.
    if document
        .add_event_listener_with_callback("visibilitychange", hidden.as_ref().unchecked_ref())
        .is_ok()
    {
        hidden.forget();
    }
}

/// Two whole pictures for a loop of `size`: the running frame, and the first.
pub(super) fn planes(images: &mut Assets<Image>, size: UVec2) -> Planes {
    let [now, first] = [(); 2].map(|()| {
        let handle = super::blank(images, size, TextureFormat::Rgba8UnormSrgb);
        if let Some(mut image) = images.get_mut(&handle) {
            // The pictures are drawn into it.
            image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT;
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
    device: Res<RenderDevice>,
) {
    let Some(loops) = loops else {
        return;
    };
    let table = loops.table_film();
    for lp in loops.iter().chain(&table) {
        let mut state = lp.reel.0.borrow_mut();
        if lp.failed.load(Ordering::Acquire) {
            // For the session: nothing of it is wanted again.
            if state.film.take().is_some() {
                state.rest(lp);
            }
            continue;
        }
        let seen = lp.active.load(Ordering::Acquire);
        if !seen {
            state.looked = None;
        }
        if !(seen || lp.warm.load(Ordering::Acquire)) {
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
            state.looked = None;
            continue;
        }
        match state.told.get() {
            Told::Refused => {
                lp.fail(&"the graphics device refused its pictures");
                continue;
            }
            // The first picture is drawn and not yet answered for.
            Told::Asked => continue,
            Told::Taken => lp.showing.store(true, Ordering::Release),
            Told::NothingYet => {}
        }
        if seen && lp.showing() {
            let playhead = lp.playhead_for(lp.generation.load(Ordering::Acquire));
            if state.is_late(playhead) {
                lp.late.store(true, Ordering::Release);
                lp.fail(&"its pictures come too late");
                continue;
            }
        }
        let Some(picture) = state.turn(lp) else {
            continue;
        };
        let targets = if lp.showing() {
            &[now][..]
        } else {
            &[now, first][..]
        };
        let targets: Vec<&GpuImage> = targets
            .iter()
            .filter_map(|handle| images.get(handle.id()))
            .collect();
        match state.show(&picture, lp.size, &targets, &device) {
            Ok(()) => state.lost = 0,
            Err(error) => lp.fail(&error),
        }
    }
}

/// The two sizes a film comes in.
const FULL: (u32, u32) = (3840, 2160);
const SMALL: (u32, u32) = (1280, 720);

pub(super) fn small() -> bool {
    static SMALL_DEVICE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SMALL_DEVICE.get_or_init(|| handheld() || little_memory())
}

/// The films this browser plays. Hardware takes the full picture, as on the
/// desktop. Without it the browser's software decoder takes the small AV1
/// track: on a busy machine of 24 threads the full one took the page from 46
/// pictures a second to between 14 and 19 (Chrome on Linux, 23.12.2026). A
/// phone always takes the small ones, and so does a machine with little
/// memory: the full picture takes some 150 MB of it.
///
/// None of them is fetched against what the visitor asked of their browser:
/// a pair is some 33 MB.
pub(super) async fn rendition() -> Result<Rendition, Still> {
    let modest = small();
    let size = if modest { SMALL } else { FULL };
    if let Some(backend) = plane_decoder(size).await? {
        return Ok(Rendition {
            backend,
            small: modest,
        });
    }
    if !decodes("av01.0.13M.08", SMALL, false).await {
        return Err(Still::NoDecoder);
    }
    Ok(Rendition {
        backend: Backend::SoftwareAv1,
        small: true,
    })
}

/// Probe the actual movie size. A desktop plane can play even where a
/// full-size lobby loop exceeds the hardware decoder's limits.
pub(super) async fn plane_decoder(size: (u32, u32)) -> Result<Option<Backend>, Still> {
    if let Some(still) = asked_not_to() {
        return Err(still);
    }
    if !draws_pictures().await.unwrap_or(false) {
        return Err(Still::NoDecoder);
    }
    for (backend, codec) in [
        (Backend::HardwareAv1, "av01.0.13M.08"),
        (Backend::HardwareHevc, "hvc1.1.6.L153.B0"),
    ] {
        if decodes(codec, size, true).await {
            return Ok(Some(backend));
        }
    }
    Ok(None)
}

#[wasm_bindgen]
extern "C" {
    /// `navigator.connection`, which Safari and Firefox do not have.
    type Connection;
    #[wasm_bindgen(method, getter, js_name = saveData)]
    fn save_data(this: &Connection) -> Option<bool>;
    #[wasm_bindgen(method, getter, js_name = type)]
    fn kind(this: &Connection) -> Option<String>;

    /// `navigator.gpu` and what comes of it, for [`draws_pictures`].
    type Gpu;
    #[wasm_bindgen(method, catch, js_name = requestAdapter)]
    fn request_adapter(this: &Gpu) -> Result<Promise, JsValue>;
    type Adapter;
    #[wasm_bindgen(method, catch, js_name = requestDevice)]
    fn request_device(this: &Adapter) -> Result<Promise, JsValue>;
    type Device;
    #[wasm_bindgen(method, catch, js_name = createTexture)]
    fn create_texture(this: &Device, descriptor: &Object) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(method)]
    fn destroy(this: &Device);
}

/// Whether this browser draws a picture of the kind a decoder makes. Nothing
/// but a try tells, so it is tried once, with four pixels on a device of its
/// own, before some 33 MB of films are fetched. A decoded picture may still be
/// refused: [`State::show`] listens for that on the game's own device.
async fn draws_pictures() -> Result<bool, JsValue> {
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let gpu = Reflect::get(&window.navigator(), &"gpu".into())?;
    let adapter = JsFuture::from(gpu.unchecked_into::<Gpu>().request_adapter()?).await?;
    let device = JsFuture::from(adapter.unchecked_into::<Adapter>().request_device()?).await?;
    let device = device.unchecked_into::<Device>();
    let clean = match caught(&device, || draw_four_pixels(&device)) {
        Ok(((), told)) => is_clean(told).await,
        Err(_) => false,
    };
    device.destroy();
    Ok(clean)
}

fn draw_four_pixels(device: &Device) -> Result<(), JsValue> {
    let texture = device.create_texture(&object(&[
        ("size", Array::of2(&2.into(), &2.into()).into()),
        ("format", "rgba8unorm-srgb".into()),
        ("usage", TextureUsages::RENDER_ATTACHMENT.bits().into()),
    ]))?;
    let picture = baylee_avif::browser::blank(2)?;
    Painter::new(device)?.paint(picture.frame(), &[&texture])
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
