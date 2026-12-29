//! The account's program in a page: a worker of its own (`web/start.js`), with
//! memory the game cannot read. It holds the master key and the session, asks
//! Central, and answers the game's questions one after another, as the
//! desktop's `central-account` thread does (`docs/central-login.md` §"The
//! account in another program").
#![forbid(unsafe_code)]

mod store;

use baylee_account::{
    Endpoint,
    clerk::far::{Message, Served},
};
use js_sys::{Array, Uint8Array};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast as _, prelude::*};
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};
use zeroize::Zeroizing;

/// How often it looks at the time (`Served::tick`).
const LOOK_EVERY_MS: i32 = 1000;

/// Waits at the live Central's door for a sign-in and serves the account.
///
/// # Errors
/// Outside a worker.
#[wasm_bindgen]
pub fn serve() -> Result<(), JsValue> {
    serve_from(Endpoint::live())
}

fn serve_from(central: Endpoint) -> Result<(), JsValue> {
    let scope: DedicatedWorkerGlobalScope = js_sys::global().dyn_into()?;
    let served = Rc::new(RefCell::new(Served::at_the_door(central)));

    let hear = Closure::<dyn FnMut(MessageEvent)>::new({
        let (scope, served) = (scope.clone(), Rc::clone(&served));
        move |event: MessageEvent| {
            let message = Zeroizing::new(Uint8Array::new(&event.data()).to_vec());
            let answer = served.borrow_mut().hear(&message);
            say(&scope, answer, &served);
        }
    });
    scope.set_onmessage(Some(hear.as_ref().unchecked_ref()));
    let look = Closure::<dyn FnMut()>::new({
        let scope = scope.clone();
        move || {
            let word = served.borrow_mut().tick(web_time::Instant::now());
            say(&scope, word, &served);
        }
    });
    scope.set_interval_with_callback_and_timeout_and_arguments_0(
        look.as_ref().unchecked_ref(),
        LOOK_EVERY_MS,
    )?;
    // Both live as long as the worker.
    hear.forget();
    look.forget();
    // A message sent before this one would have found nobody listening.
    scope.post_message(&JsValue::from_str("ready"))
}

/// Hands a message to the game. After the last one the worker ends itself, and
/// its memory with it.
fn say(scope: &DedicatedWorkerGlobalScope, message: Option<Message>, served: &RefCell<Served>) {
    if let Some(message) = message {
        let bytes = Uint8Array::from(message.as_slice());
        let _ = scope.post_message_with_transfer(&bytes, &Array::of1(&bytes.buffer()));
    }
    if !served.borrow().lives() {
        scope.close();
    }
}

#[cfg(feature = "trial")]
mod trial {
    use super::{Endpoint, serve_from, store};
    use wasm_bindgen::prelude::*;

    /// [`super::serve`] with a stand-in Central on this machine.
    #[wasm_bindgen]
    pub fn serve_at(central: &str) -> Result<(), JsValue> {
        let central =
            Endpoint::development(central).map_err(|e| JsValue::from_str(&e.to_string()))?;
        serve_from(central)
    }

    #[wasm_bindgen]
    pub async fn store_keep(plain: Vec<u8>, bound: String) -> Result<(), JsValue> {
        store::keep(&plain.into(), bound.as_bytes()).await
    }

    #[wasm_bindgen]
    pub async fn store_take(bound: String) -> Option<Vec<u8>> {
        store::take(bound.as_bytes())
            .await
            .map(|plain| plain.to_vec())
    }

    #[wasm_bindgen]
    pub async fn store_forget() -> Result<(), JsValue> {
        store::forget().await
    }
}
