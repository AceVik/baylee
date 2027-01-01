//! Artwork fetched by a page: bounded bytes from its own origin or from the one
//! host newer artwork is published on, and their SHA-256 from the browser, which
//! works it out off the main thread. What is newer than the page is kept in the
//! browser's store beside the signed catalog that approves it, under the rules
//! of a computer's cache: the signature is checked again at every start, and an
//! older revision never takes a newer one's place.

use std::sync::atomic::{AtomicBool, Ordering};

use baylee_media::{Catalog, MAX_SIGNED_BYTES, PLANE_PATH, Rendition, Scene, baseline, catalog};

use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Array, Promise, Reflect, Uint8Array};
use web_sys::{ReadableStreamDefaultReader, RequestInit, Response};

use super::{CURRENT, ORIGIN, PRIOR};
use crate::files::Shelf;

/// How long a server may say nothing, in milliseconds. It bounds the pause
/// between two parts of a file and not the file: a slow line takes minutes
/// for a film and is not silent.
const SILENCE: i32 = 30_000;

/// How often a file is asked for whose server fell silent.
const TRIES: usize = 3;

/// The server fell silent.
struct Silent;

/// What `asked` comes to; nothing when it is refused.
async fn heard(asked: Promise) -> Result<Option<JsValue>, Silent> {
    let Some(window) = web_sys::window() else {
        return Ok(None);
    };
    let mut timer = None;
    let silence = Promise::new(&mut |done, _| {
        timer = window
            .set_timeout_with_callback_and_timeout_and_arguments_0(&done, SILENCE)
            .ok();
    });
    let first = JsFuture::from(Promise::race(&Array::of2(&asked, &silence))).await;
    if let Some(timer) = timer {
        window.clear_timeout_with_handle(timer);
    }
    match first {
        // The timer's word: an answer and a part of one are objects.
        Ok(word) if word.is_undefined() => Err(Silent),
        word => Ok(word.ok()),
    }
}

/// The file at `url`, or nothing when it is longer than `limit`: the reading
/// stops at the first byte too many, whatever length was announced. A server
/// that falls silent is asked again, a few times.
pub(crate) async fn fetch(url: &str, limit: usize) -> Option<Vec<u8>> {
    for _ in 0..TRIES {
        if let Ok(file) = ask(url, limit).await {
            return file;
        }
    }
    bevy::log::warn!("The server fell silent over {url}");
    None
}

/// [`fetch`], asked once.
async fn ask(url: &str, limit: usize) -> Result<Option<Vec<u8>>, Silent> {
    let asked = RequestInit::new();
    // Behind the pictures and the fonts the page itself waits for.
    let _ = Reflect::set(&asked, &"priority".into(), &"low".into());
    // A file is where it is said to be, or it is not there.
    let _ = Reflect::set(&asked, &"redirect".into(), &"error".into());
    let Some(window) = web_sys::window() else {
        return Ok(None);
    };
    let answer = heard(window.fetch_with_str_and_init(url, &asked)).await?;
    let reader = answer
        .and_then(|answer| answer.dyn_into::<Response>().ok())
        .filter(Response::ok)
        .and_then(|answer| answer.body())
        .and_then(|body| {
            let reader = body.get_reader().dyn_into::<ReadableStreamDefaultReader>();
            reader.ok()
        });
    let Some(reader) = reader else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    if bytes.try_reserve_exact(limit).is_err() {
        return Ok(None);
    }
    loop {
        let part = match heard(reader.read()).await {
            Ok(Some(part)) => part,
            Ok(None) => return Ok(None),
            Err(silent) => {
                let _ = reader.cancel();
                return Err(silent);
            }
        };
        let field = |name: &str| Reflect::get(&part, &name.into()).unwrap_or(JsValue::UNDEFINED);
        if field("done").is_truthy() {
            return Ok(Some(bytes));
        }
        let Ok(part) = field("value").dyn_into::<Uint8Array>() else {
            return Ok(None);
        };
        let from = bytes.len();
        let to = from.saturating_add(part.length() as usize);
        if to > limit {
            let _ = reader.cancel();
            return Ok(None);
        }
        bytes.resize(to, 0);
        part.copy_to(&mut bytes[from..]);
    }
}

/// The SHA-256 of `bytes`; nothing on a page without a secure origin, which
/// has no such function and therefore plays nothing.
pub(crate) async fn digest(bytes: &[u8]) -> Option<[u8; 32]> {
    let subtle = web_sys::window()?.crypto().ok()?.subtle();
    if subtle.is_undefined() {
        return None;
    }
    let bytes = Uint8Array::from(bytes);
    let digest = subtle
        .digest_with_str_and_buffer_source("SHA-256", &bytes)
        .ok()?;
    let digest = Uint8Array::new(&JsFuture::from(digest).await.ok()?);
    digest.to_vec().try_into().ok()
}

/// The folder of the browser's store the films and their catalog lie in.
const FOLDER: &str = "vista";

/// The catalog kept here, adopted once; the page's own without one.
pub(super) async fn kept() -> &'static Catalog {
    static READ: AtomicBool = AtomicBool::new(false);
    if let Some(shelf) = Shelf::beside_settings(FOLDER)
        && !READ.swap(true, Ordering::Relaxed)
    {
        let kept = match shelf.read(CURRENT, MAX_SIGNED_BYTES).await {
            Some(bytes) => bytes,
            None => {
                let Some(bytes) = shelf
                    .read(baylee_media::PLANE_CATALOG, MAX_SIGNED_BYTES)
                    .await
                else {
                    return catalog();
                };
                bytes
            }
        };
        let prior = shelf.read(PRIOR, MAX_SIGNED_BYTES).await;
        // Of the page's own revision or below: the page has been replaced since.
        if baylee_media::install_cached(&kept, prior.as_deref()).is_err() {
            bevy::log::debug!("The kept media catalog is not newer than the page");
        }
    }
    catalog()
}

/// Asks once a visit whether there is a newer signed catalog.
pub(super) async fn refreshed() {
    static ASKED: AtomicBool = AtomicBool::new(false);
    kept().await;
    let Some(shelf) = Shelf::beside_settings(FOLDER) else {
        return;
    };
    if !baylee_media::configured() || ASKED.swap(true, Ordering::Relaxed) {
        return;
    }
    let url = format!("{ORIGIN}/{CURRENT}");
    let data = match ask(&url, MAX_SIGNED_BYTES).await {
        Ok(None) if catalog().stickers.is_empty() => {
            let old = format!("{ORIGIN}/{}", baylee_media::PLANE_CATALOG);
            ask(&old, MAX_SIGNED_BYTES).await
        }
        data => data,
    };
    let Ok(Some(bytes)) = data else {
        bevy::log::debug!("Media catalog unavailable, using verified local content");
        return;
    };
    match baylee_media::install_live(&bytes) {
        Err(error) => bevy::log::warn!("Media catalog rejected: {error}"),
        Ok(false) => {}
        Ok(true) => persist(&shelf, &bytes).await,
    }
}

/// Keeps the catalog just adopted, and the one it replaces for its films. A
/// newer one in the store stays: this page may have failed to read it before.
async fn persist(shelf: &Shelf, bytes: &[u8]) {
    if let Some(kept) = shelf.read(CURRENT, MAX_SIGNED_BYTES).await
        && let Ok(old) = baylee_media::verify_release(&kept)
        && (super::stands(&old, catalog()) || shelf.write(PRIOR, &kept).await.is_err())
    {
        return;
    }
    if let Err(refused) = shelf.write(CURRENT, bytes).await {
        bevy::log::warn!("Cannot save media catalog ({refused:?})");
    }
}

/// The film `name` of `limit` bytes at most, as the store holds it. Nobody has
/// checked it yet.
pub(crate) async fn kept_film(name: &str, limit: usize) -> Option<Vec<u8>> {
    Shelf::beside_settings(FOLDER)?.read(name, limit).await
}

/// Keeps a checked film, and no film that neither the catalog in force nor
/// the one before it names: a browser gives a site only so much room.
pub(crate) async fn keep_film(name: &str, bytes: &[u8]) {
    let Some(shelf) = Shelf::beside_settings(FOLDER) else {
        return;
    };
    let named = |file: &str| {
        let digest = file.split('.').next().unwrap_or_default();
        let holds = |scene: &Scene| baylee_media::hex(&scene.digest) == digest;
        [Some(catalog()), baylee_media::previous()]
            .into_iter()
            .flatten()
            .any(|of| of.scenes.iter().any(holds))
    };
    for file in shelf.list().await {
        if ![CURRENT, PRIOR].contains(&file.name.as_str()) && !named(&file.name) {
            shelf.remove(&file.name).await;
        }
    }
    if let Err(refused) = shelf.write(name, bytes).await {
        bevy::log::warn!("Cannot keep a film ({refused:?})");
    }
}

/// Whether `scene` was published with the page.
pub(crate) fn is_published(scene: &Scene) -> bool {
    baseline().scenes.contains(scene)
}

/// Where the film `name` of `scene` is fetched.
pub(crate) fn scene_url(scene: &Scene, name: &str) -> String {
    let file = super::file_name(scene, name);
    if is_published(scene) {
        format!("assets/loops/{file}")
    } else {
        format!("{ORIGIN}/{file}")
    }
}

pub(super) async fn plane_file(file: Scene, slot: Rendition, limit: usize) -> Option<Vec<u8>> {
    let name = slot.file_name(file);
    let shelf = Shelf::beside_settings("planes");
    if let Some(shelf) = &shelf
        && let Some(bytes) = shelf.read(&name, limit).await
        && bytes.len() == limit
        && digest(&bytes).await == Some(file.digest)
    {
        return Some(bytes);
    }
    let bytes = fetch(&format!("{PLANE_PATH}/{name}"), limit).await?;
    if bytes.len() != limit || digest(&bytes).await != Some(file.digest) {
        return None;
    }
    if let Some(shelf) = shelf
        && shelf.write(&name, &bytes).await.is_ok()
    {
        let mut files = shelf.list().await;
        files.sort_by_key(|file| file.since_ms);
        let mut total = files
            .iter()
            .fold(0_u64, |sum, f| sum.saturating_add(f.bytes));
        for file in files {
            if total <= 200 * 1024 * 1024 {
                break;
            }
            shelf.remove(&file.name).await;
            total = total.saturating_sub(file.bytes);
        }
    }
    Some(bytes)
}

/// Use the browser's AVIF image decoder for transparency. It is optional in
/// WebCodecs. A browser without it can still paint the primary image.
pub(super) async fn decode_sticker(
    bytes: Vec<u8>,
    n: u8,
    still: bool,
    stop: &AtomicBool,
) -> Option<Vec<bevy::prelude::Image>> {
    use web_sys::js_sys::{Function, Object};
    use web_sys::{Blob, ImageBitmap, OffscreenCanvas, OffscreenCanvasRenderingContext2d};
    let data = Uint8Array::from(bytes.as_slice());
    let canvas = OffscreenCanvas::new(512, 512).ok()?;
    let cx: OffscreenCanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let pixels = || super::tile(cx.get_image_data(0., 0., 512., 512.).ok()?.data().0);
    let field = |v: &JsValue, k: &str| Reflect::get(v, &JsValue::from_str(k)).ok();
    let method = |v: &JsValue, k: &str| field(v, k)?.dyn_into::<Function>().ok();
    let decoder = || {
        let ctor = method(&web_sys::js_sys::global(), "ImageDecoder")?;
        let options = Object::new();
        Reflect::set(&options, &"type".into(), &"image/avif".into()).ok()?;
        Reflect::set(&options, &"data".into(), &data).ok()?;
        Reflect::set(&options, &"preferAnimation".into(), &JsValue::TRUE).ok()?;
        Reflect::construct(&ctor, &Array::of1(&options)).ok()
    };
    if !still
        && n > 1
        && let Some(reader) = decoder()
    {
        let decode = method(&reader, "decode")?;
        let draw = method(&cx, "drawImage")?;
        let mut frames = Vec::new();
        for i in 0..n {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            let options = Object::new();
            Reflect::set(&options, &"frameIndex".into(), &JsValue::from(i)).ok()?;
            let promise = decode
                .call1(&reader, &options)
                .ok()?
                .dyn_into::<Promise>()
                .ok()?;
            let Ok(result) = JsFuture::from(promise).await else {
                break;
            };
            let frame = field(&result, "image")?;
            let correct = ["displayWidth", "displayHeight"]
                .iter()
                .all(|k| field(&frame, k).and_then(|v| v.as_f64()) == Some(512.));
            cx.clear_rect(0., 0., 512., 512.);
            let painted = correct && draw.call3(&cx, &frame, &0.into(), &0.into()).is_ok();
            method(&frame, "close")?.call0(&frame).ok()?;
            if !painted {
                break;
            }
            frames.push(pixels()?);
        }
        method(&reader, "close")?.call0(&reader).ok()?;
        if frames.len() == usize::from(n) {
            return Some(frames);
        }
    }
    if stop.load(Ordering::Relaxed) {
        return None;
    }
    let blob = Blob::new_with_u8_array_sequence(&Array::of1(&data)).ok()?;
    let bitmap: ImageBitmap = JsFuture::from(
        web_sys::window()?
            .create_image_bitmap_with_blob(&blob)
            .ok()?,
    )
    .await
    .ok()?
    .dyn_into()
    .ok()?;
    cx.clear_rect(0., 0., 512., 512.);
    let painted = bitmap.width() == 512
        && bitmap.height() == 512
        && cx.draw_image_with_image_bitmap(&bitmap, 0., 0.).is_ok();
    bitmap.close();
    if !painted {
        return None;
    }
    Some(vec![pixels()?])
}

/// The page's AVIF decoder reads the same verified first frame as the app.
pub(crate) async fn plane_still(bytes: Vec<u8>, slot: Rendition) -> Option<bevy::prelude::Image> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::{Array, Uint8Array};
    use web_sys::{Blob, ImageBitmap, OffscreenCanvas, OffscreenCanvasRenderingContext2d};
    let (width, height) = slot.dimensions();
    baylee_avif::poster_sample(&bytes, &super::bounds(slot), width, height).ok()?;
    let blob =
        Blob::new_with_u8_array_sequence(&Array::of1(&Uint8Array::from(bytes.as_slice()))).ok()?;
    let bitmap: ImageBitmap = JsFuture::from(
        web_sys::window()?
            .create_image_bitmap_with_blob(&blob)
            .ok()?,
    )
    .await
    .ok()?
    .dyn_into()
    .ok()?;
    if (bitmap.width(), bitmap.height()) != (width, height) {
        bitmap.close();
        return None;
    }
    let canvas = OffscreenCanvas::new(width, height).ok()?;
    let context: OffscreenCanvasRenderingContext2d =
        canvas.get_context("2d").ok()??.dyn_into().ok()?;
    context
        .draw_image_with_image_bitmap(&bitmap, 0.0, 0.0)
        .ok()?;
    bitmap.close();
    let pixels = context
        .get_image_data(0., 0., width.into(), height.into())
        .ok()?
        .data()
        .0;
    pixels
        .chunks_exact(4)
        .all(|p| p[3] == 255)
        .then(|| super::poster(slot, pixels))
}
