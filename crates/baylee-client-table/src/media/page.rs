//! Artwork fetched by a page: bounded bytes from its own origin, and their
//! SHA-256 from the browser, which works it out off the main thread.

use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Array, Promise, Reflect, Uint8Array};
use web_sys::{ReadableStreamDefaultReader, RequestInit, Response};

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
