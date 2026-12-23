//! What a page has to find out for itself.
//!
// PLATFORM(browser): a browser hands the canvas no monitor and WebGPU no
// graphics card's name, and winit cannot see the page around its canvas.

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};

use bevy::prelude::Entity;
use bevy::render::renderer::RenderAdapterInfo;
use wasm_bindgen::prelude::*;

/// Whether the client stands in a page.
pub(super) const WEB: bool = true;

/// Whether the player is at this page, in whichever of its elements.
pub(super) fn has_focus() -> Option<bool> {
    web_sys::window()?.document()?.has_focus().ok()
}

/// The graphics card's name as WebGL gives it, empty where it is kept back.
/// It is compared here and goes nowhere.
pub(super) fn gpu_name(_kept_back: &RenderAdapterInfo) -> Cow<'static, str> {
    thread_local!(static NAME: OnceCell<String> = const { OnceCell::new() });
    NAME.with(|name| Cow::Owned(name.get_or_init(|| read_name().unwrap_or_default()).clone()))
}

/// A page put away is not drawn at all, so nobody has to ask.
pub(super) const fn minimised(_canvas: Entity) -> bool {
    false
}

fn read_name() -> Option<String> {
    use web_sys::{HtmlCanvasElement, WebGlRenderingContext as Gl};
    /// `UNMASKED_RENDERER_WEBGL`, of the extension asked for below.
    const UNMASKED: u32 = 0x9246;
    let page = web_sys::window()?.document()?;
    let canvas: HtmlCanvasElement = page.create_element("canvas").ok()?.dyn_into().ok()?;
    let gl: Gl = canvas.get_context("webgl").ok()??.dyn_into().ok()?;
    let mut name = gl.get_parameter(Gl::RENDERER).ok()?.as_string()?;
    // Some browsers say it at once; the others only name themselves here.
    if name.starts_with("WebKit")
        && gl
            .get_extension("WEBGL_debug_renderer_info")
            .is_ok_and(|known| known.is_some())
    {
        name = gl.get_parameter(UNMASKED).ok()?.as_string()?;
    }
    // A page may hold only a few contexts; this one is done.
    if let Ok(Some(lose)) = gl.get_extension("WEBGL_lose_context") {
        let lose: web_sys::js_sys::Function =
            web_sys::js_sys::Reflect::get(&lose, &"loseContext".into())
                .ok()?
                .dyn_into()
                .ok()?;
        let _ = lose.call0(&lose);
    }
    Some(name)
}

/// Whether multisampling costs its number of samples here.
///
// PLATFORM(browser): WebKit computes every pixel of a multisampled picture
// once per sample, over the whole picture and not at its edges alone: four
// samples took 58 ms where one took 15, and 17 against 16 in Chrome on the
// same graphics card (23.12.2026). The table ran at 5 pictures a second with
// them and at 60 with FXAA. WebKit is Safari and every browser on an iPhone or
// iPad, and says so only by its vendor.
pub(super) fn shades_every_sample() -> bool {
    thread_local!(static DEAR: OnceCell<bool> = const { OnceCell::new() });
    // `web-sys` leaves this field out.
    let vendor = || {
        let of = web_sys::window()?.navigator();
        web_sys::js_sys::Reflect::get(&of, &"vendor".into())
            .ok()?
            .as_string()
    };
    DEAR.with(|dear| *dear.get_or_init(|| vendor().is_some_and(|name| name.starts_with("Apple"))))
}

/// Refreshes watched for one measurement, a fifth of a second at 120 Hz.
const BEATS: usize = 24;

/// Seconds between two measurements: a window can move to another monitor.
const AGAIN: f64 = 30.0;

#[derive(Default)]
struct Beat {
    seen: Vec<f64>,
    watching: bool,
    next: f64,
    mhz: Option<u32>,
}

thread_local! {
    static BEAT: RefCell<Beat> = RefCell::default();
    static ON_BEAT: Closure<dyn FnMut(f64)> = Closure::new(on_beat);
}

fn ask() {
    ON_BEAT.with(|heard| {
        if let Some(page) = web_sys::window() {
            let _ = page.request_animation_frame(heard.as_ref().unchecked_ref());
        }
    });
}

fn on_beat(at: f64) {
    let more = BEAT.with_borrow_mut(|beat| {
        beat.seen.push(at);
        if beat.seen.len() <= BEATS {
            return true;
        }
        beat.mhz = super::refresh_of(&beat.seen).or(beat.mhz);
        beat.seen.clear();
        beat.watching = false;
        false
    });
    if more {
        ask();
    }
}

/// The display's refresh rate in millihertz, once `now` (in seconds) has
/// seen a measurement end.
pub(super) fn refresh_mhz(now: f64) -> Option<u32> {
    let (begin, mhz) = BEAT.with_borrow_mut(|beat| {
        let begin = !beat.watching && now >= beat.next;
        if begin {
            beat.watching = true;
            beat.next = now + AGAIN;
        }
        (begin, beat.mhz)
    });
    if begin {
        ask();
    }
    mhz
}
