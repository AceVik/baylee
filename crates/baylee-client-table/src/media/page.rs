//! Artwork fetched by a page: bounded bytes from its own origin, and their
//! SHA-256 from the browser, which works it out off the main thread.

use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys::{Reflect, Uint8Array};
use web_sys::{ReadableStreamDefaultReader, RequestInit, Response};

/// The file at `url`, or nothing when it is longer than `limit`: the reading
/// stops at the first byte too many, whatever length was announced.
pub(crate) async fn fetch(url: &str, limit: usize) -> Option<Vec<u8>> {
    let asked = RequestInit::new();
    // Behind the pictures and the fonts the page itself waits for.
    let _ = Reflect::set(&asked, &"priority".into(), &"low".into());
    let answer = JsFuture::from(web_sys::window()?.fetch_with_str_and_init(url, &asked))
        .await
        .ok()?;
    let answer: Response = answer.dyn_into().ok()?;
    if !answer.ok() {
        return None;
    }
    let reader: ReadableStreamDefaultReader = answer.body()?.get_reader().dyn_into().ok()?;
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(limit).ok()?;
    loop {
        let part = JsFuture::from(reader.read()).await.ok()?;
        let field = |name: &str| Reflect::get(&part, &name.into()).unwrap_or(JsValue::UNDEFINED);
        if field("done").is_truthy() {
            return Some(bytes);
        }
        let part: Uint8Array = field("value").dyn_into().ok()?;
        let from = bytes.len();
        let to = from.checked_add(part.length() as usize)?;
        if to > limit {
            let _ = reader.cancel();
            return None;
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
