//! The browser's own decoder (`WebCodecs`): it decodes off the
//! page's main thread, in hardware where the machine has it, and its pictures
//! stay with the GPU. Nothing of the film is decoded inside the wasm.
//!
//! It is handed a film the caller has already approved; as everywhere in this
//! crate its container is read by safe Rust first ([`Packets::read`]).
//!
//! `web-sys` has these types only behind its unstable switch, which a crate
//! cannot set for its dependants, so the few calls needed are bound here.

#![allow(unsafe_code)] // `wasm_bindgen`'s generated glue

pub mod paint;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

use wasm_bindgen::prelude::*;
use web_sys::VideoFrame;
use web_sys::js_sys::{Object, Promise, Reflect, Uint8Array};

use crate::{Backend, Bounds, Error, Packets};

#[wasm_bindgen]
extern "C" {
    type VideoDecoder;
    #[wasm_bindgen(constructor, catch)]
    fn new(init: &Object) -> Result<VideoDecoder, JsValue>;
    #[wasm_bindgen(static_method_of = VideoDecoder, js_name = isConfigSupported, catch)]
    fn is_config_supported(config: &Object) -> Result<Promise, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn configure(this: &VideoDecoder, config: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn decode(this: &VideoDecoder, chunk: &EncodedVideoChunk) -> Result<(), JsValue>;
    #[wasm_bindgen(method, catch)]
    fn close(this: &VideoDecoder) -> Result<(), JsValue>;

    /// `web-sys` makes a frame of pixels only behind its unstable switch.
    #[wasm_bindgen(js_name = VideoFrame)]
    type NewFrame;
    #[wasm_bindgen(constructor, js_class = "VideoFrame", catch)]
    fn new(pixels: &Uint8Array, told: &Object) -> Result<NewFrame, JsValue>;

    type EncodedVideoChunk;
    #[wasm_bindgen(constructor, catch)]
    fn new(init: &Object) -> Result<EncodedVideoChunk, JsValue>;
}

/// Pictures kept ready, each a whole one in the GPU's memory.
const READY: usize = 4;
/// Packets a decoder may hold before its first picture comes out.
const UNDERWAY: usize = 8;

/// A decoded picture. The browser takes its memory back when it is dropped,
/// and stops decoding when too many are not.
pub struct Picture(VideoFrame);

impl Picture {
    /// The browser's own handle, for copying to a texture.
    #[must_use]
    pub fn frame(&self) -> &VideoFrame {
        &self.0
    }

    /// When it is due on the film's endless clock, in nanoseconds.
    #[must_use]
    pub fn due_ns(&self) -> u64 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let microseconds = self.0.timestamp().max(0.0) as u64;
        microseconds.saturating_mul(1_000)
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// What the decoder's callbacks leave for the client's next frame.
#[derive(Default)]
struct Outbox {
    pictures: RefCell<VecDeque<Picture>>,
    /// Packets handed over whose pictures have not come out.
    underway: Cell<usize>,
    refused: Cell<bool>,
}

/// A film being decoded, over and over.
pub struct Decoder {
    theirs: VideoDecoder,
    outbox: Rc<Outbox>,
    film: Packets,
    bytes: Arc<[u8]>,
    /// The next packet, and the ticks of the passes before it.
    next: usize,
    passed: u64,
    _output: Closure<dyn FnMut(VideoFrame)>,
    _error: Closure<dyn FnMut(JsValue)>,
}

/// A plain object of these fields, which is how a browser takes its options.
#[must_use]
pub fn object(fields: &[(&str, JsValue)]) -> Object {
    let object = Object::new();
    for (name, value) in fields {
        // Setting a field of a plain object cannot fail.
        let _ = Reflect::set(&object, &(*name).into(), value);
    }
    object
}

fn hardware(wanted: bool) -> JsValue {
    if wanted {
        "prefer-hardware".into()
    } else {
        "no-preference".into()
    }
}

/// A picture of `side` by `side` empty pixels that no film held, to try on a
/// browser what it does with pictures.
///
/// # Errors
///
/// The browser makes no pictures, so it has no decoder either.
pub fn blank(side: u32) -> Result<Picture, JsValue> {
    let pixels = Uint8Array::new_with_length(side * side * 4);
    let told = object(&[
        ("format", "RGBA".into()),
        ("codedWidth", side.into()),
        ("codedHeight", side.into()),
        ("timestamp", 0.into()),
    ]);
    Ok(Picture(NewFrame::new(&pixels, &told)?.unchecked_into()))
}

/// Whether this browser decodes `codec` at this size, in hardware when that
/// is asked for. `false` where it has no such decoder at all.
pub async fn decodes(codec: &str, size: (u32, u32), in_hardware: bool) -> bool {
    let config = object(&[
        ("codec", codec.into()),
        ("codedWidth", size.0.into()),
        ("codedHeight", size.1.into()),
        ("hardwareAcceleration", hardware(in_hardware)),
    ]);
    let Ok(asked) = VideoDecoder::is_config_supported(&config) else {
        return false;
    };
    let Ok(answer) = wasm_bindgen_futures::JsFuture::from(asked).await else {
        return false;
    };
    Reflect::get(&answer, &"supported".into()).is_ok_and(|yes| yes.is_truthy())
}

impl Decoder {
    /// Opens a decoder for an approved film.
    ///
    /// # Errors
    ///
    /// The film is not one this crate plays, or the browser refuses it.
    pub fn open(bytes: Arc<[u8]>, backend: Backend, bounds: &Bounds) -> Result<Self, Error> {
        let film = Packets::read(&bytes, backend, bounds)?;
        let outbox = Rc::new(Outbox::default());
        let theirs = Rc::clone(&outbox);
        let output = Closure::<dyn FnMut(VideoFrame)>::new(move |frame| {
            theirs.underway.set(theirs.underway.get().saturating_sub(1));
            theirs.pictures.borrow_mut().push_back(Picture(frame));
        });
        let theirs = Rc::clone(&outbox);
        let error = Closure::<dyn FnMut(JsValue)>::new(move |_| theirs.refused.set(true));
        let decoder = VideoDecoder::new(&object(&[
            ("output", output.as_ref().clone()),
            ("error", error.as_ref().clone()),
        ]))
        .map_err(|_| Error::Decode("this browser has no video decoder"))?;
        let mut config = vec![
            ("codec", film.codec.as_str().into()),
            ("codedWidth", film.track.width.into()),
            ("codedHeight", film.track.height.into()),
            (
                "hardwareAcceleration",
                hardware(backend != Backend::SoftwareAv1),
            ),
            ("optimizeForLatency", true.into()),
        ];
        if !film.description.is_empty() {
            let record = Uint8Array::from(film.description.as_slice());
            config.push(("description", record.into()));
        }
        let opened = Self {
            theirs: decoder,
            outbox,
            film,
            bytes,
            next: 0,
            passed: 0,
            _output: output,
            _error: error,
        };
        opened
            .theirs
            .configure(&object(&config))
            .map_err(|_| Error::Decode("the browser refused the film"))?;
        Ok(opened)
    }

    /// Where the next packet stands on the film's endless clock, in ticks.
    #[must_use]
    pub fn position(&self) -> u64 {
        self.passed + self.film.track.samples[self.next].start_ticks
    }

    /// Moves everything not yet handed over on by whole passes.
    pub fn skip(&mut self, ticks: u64) {
        let pass = self.film.track.total_ticks.max(1);
        self.passed += ticks / pass * pass;
    }

    /// Hands the browser packets until enough pictures are on their way.
    ///
    /// # Errors
    ///
    /// The browser gave up on the film, now or since the last call. It also
    /// does so when it wants its decoder back from a page long in the
    /// background: another [`Decoder::open`] then plays on.
    pub fn feed(&mut self) -> Result<(), Error> {
        const GONE: Error = Error::Decode("the browser gave its decoder up");
        while !self.outbox.refused.get()
            && self.outbox.underway.get() < UNDERWAY
            && self.outbox.pictures.borrow().len() < READY
        {
            let packet = self
                .film
                .packet(&self.bytes, self.next)
                .ok_or(Error::Truncated("a packet"))?;
            #[allow(clippy::cast_precision_loss)] // Whole microseconds for centuries.
            let due = self.microseconds(self.passed + self.film.due[self.next]) as f64;
            // A film opens on its only key frame; a pass begins again there.
            let kind = if self.next == 0 { "key" } else { "delta" };
            let chunk = EncodedVideoChunk::new(&object(&[
                ("type", kind.into()),
                ("timestamp", due.into()),
                ("data", Uint8Array::from(packet).into()),
            ]))
            .map_err(|_| Error::Decode("a packet was refused"))?;
            self.theirs.decode(&chunk).map_err(|_| GONE)?;
            self.outbox.underway.set(self.outbox.underway.get() + 1);
            self.next += 1;
            if self.next == self.film.track.samples.len() {
                self.next = 0;
                self.passed += self.film.track.total_ticks;
            }
        }
        if self.outbox.refused.get() {
            return Err(GONE);
        }
        Ok(())
    }

    /// Whether no picture lies ready. So it is for a moment after
    /// [`Decoder::open`]; a decoder of which it stays so after
    /// [`Decoder::feed`] is silent, and says nothing of it itself.
    #[must_use]
    pub fn is_waiting(&self) -> bool {
        self.outbox.pictures.borrow().is_empty()
    }

    /// The film's oldest picture still waiting: its first, right after
    /// [`Decoder::open`].
    #[must_use]
    pub fn oldest(&mut self) -> Option<Picture> {
        self.outbox.pictures.borrow_mut().pop_front()
    }

    /// The first picture due at `ns` or later; those before it are let go.
    #[must_use]
    pub fn from(&mut self, ns: u64) -> Option<Picture> {
        let mut pictures = self.outbox.pictures.borrow_mut();
        while pictures.front().is_some_and(|next| next.due_ns() < ns) {
            pictures.pop_front();
        }
        pictures.pop_front()
    }

    /// The newest picture due at `playhead_ns`; those before it are let go.
    #[must_use]
    pub fn due(&mut self, playhead_ns: u64) -> Option<Picture> {
        #[allow(clippy::cast_precision_loss)]
        let now = (playhead_ns / 1_000) as f64;
        let mut pictures = self.outbox.pictures.borrow_mut();
        let mut chosen = None;
        while pictures
            .front()
            .is_some_and(|next| next.0.timestamp() <= now)
        {
            chosen = pictures.pop_front();
        }
        chosen
    }

    fn microseconds(&self, ticks: u64) -> u64 {
        let clock = u128::from(self.film.track.timescale.get());
        u64::try_from(u128::from(ticks) * 1_000_000 / clock).unwrap_or(u64::MAX)
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // Pictures still in the outbox close with it. Closing a decoder the
        // browser already closed is an error of no consequence.
        let _ = self.theirs.close();
    }
}
