//! The account's program in a page: a worker of its own (`web/start.js`), with
//! memory the game cannot read. It signs in, holds the master key and the
//! session, asks Central, and answers the game's questions one after another,
//! as the desktop's `central-account` thread does (`docs/central-login.md`
//! §"The account's worker in a page").
//!
//! The page tells it two kinds of things. A string is the fragment of the
//! page's address, which `web/boot.js` hands over before the game is even
//! loaded: only a worker that is told one signs anybody in. Bytes are the
//! game's messages (`clerk::far`). A second worker, which is told no fragment,
//! runs the game's errands.
#![forbid(unsafe_code)]

mod store;
#[cfg(feature = "trial")]
mod trial;

use baylee_account::{
    Account, Endpoint, Error,
    clerk::far::{Door, Message, Served},
};
use js_sys::{Array, Uint8Array};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
use store::Sealed;
use wasm_bindgen::{JsCast as _, prelude::*};
use wasm_bindgen_futures::spawn_local;
use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};
use zeroize::Zeroizing;

/// How often it looks at the time (`Served::tick`).
const LOOK_EVERY_MS: i32 = 1000;

/// Serves the account at the live Central. `early` is what arrived before the
/// module could hear it.
///
/// # Errors
/// Outside a worker.
#[wasm_bindgen]
pub fn serve(early: &Array) -> Result<(), JsValue> {
    serve_from(Endpoint::live(), NotYet, early)
}

/// Central's library has no sign-in for a page yet.
struct NotYet;

impl Door for NotYet {
    fn begin(&self, _: &Endpoint) -> Result<(String, Zeroizing<Vec<u8>>), Error> {
        Err(Error::Unavailable)
    }
    fn redeem(&self, _: &Endpoint, _: &[u8], _: &str) -> Result<Account, Error> {
        Err(Error::Unavailable)
    }
    fn put_away(&self, _: &Account) -> Result<Zeroizing<Vec<u8>>, Error> {
        Err(Error::Unavailable)
    }
    fn take_up(&self, _: &Endpoint, _: &[u8]) -> Result<Account, Error> {
        Err(Error::Rejected)
    }
}

/// What the worker has to do.
enum Due {
    Arrival(String),
    Message(Message),
    Look,
}

/// The program at its desk. It is taken from there for as long as it works,
/// because its store answers later and nothing may come in between.
struct Desk<D> {
    scope: DedicatedWorkerGlobalScope,
    free: Cell<Option<Box<Served<Sealed, D>>>>,
    due: RefCell<VecDeque<Due>>,
}

impl<D: Door + 'static> Desk<D> {
    fn hear(self: &Rc<Self>, said: &JsValue) {
        let due = match said.as_string() {
            Some(fragment) => Due::Arrival(fragment),
            None => Due::Message(Zeroizing::new(Uint8Array::new(said).to_vec())),
        };
        self.add(due);
    }

    fn add(self: &Rc<Self>, due: Due) {
        self.due.borrow_mut().push_back(due);
        if let Some(served) = self.free.take() {
            spawn_local(Rc::clone(self).work(served));
        }
    }

    fn look(self: &Rc<Self>) {
        if self.due.borrow().is_empty() {
            self.add(Due::Look);
        }
    }

    async fn work(self: Rc<Self>, mut served: Box<Served<Sealed, D>>) {
        while served.lives() {
            let next = self.due.borrow_mut().pop_front();
            let word = match next {
                Some(Due::Arrival(fragment)) => {
                    served.arrive(&fragment).await;
                    None
                }
                Some(Due::Message(message)) => served.hear(&message).await,
                Some(Due::Look) => served.tick(web_time::Instant::now()).await,
                None => {
                    self.free.set(Some(served));
                    return;
                }
            };
            if let Some(word) = word {
                let bytes = Uint8Array::from(word.as_slice());
                let _ = self
                    .scope
                    .post_message_with_transfer(&bytes, &Array::of1(&bytes.buffer()));
            }
        }
        // After its last word the worker ends, and its memory with it.
        self.scope.close();
    }
}

fn serve_from<D: Door + 'static>(central: Endpoint, door: D, early: &Array) -> Result<(), JsValue> {
    let scope: DedicatedWorkerGlobalScope = js_sys::global().dyn_into()?;
    let keeper = Sealed::for_central(&central);
    let desk = Rc::new(Desk {
        scope: scope.clone(),
        free: Cell::new(Some(Box::new(Served::at_the_door(central, keeper, door)))),
        due: RefCell::default(),
    });
    for said in early.iter() {
        desk.hear(&said);
    }
    let hear = Closure::<dyn FnMut(MessageEvent)>::new({
        let desk = Rc::clone(&desk);
        move |event: MessageEvent| desk.hear(&event.data())
    });
    scope.set_onmessage(Some(hear.as_ref().unchecked_ref()));
    let look = Closure::<dyn FnMut()>::new(move || desk.look());
    scope.set_interval_with_callback_and_timeout_and_arguments_0(
        look.as_ref().unchecked_ref(),
        LOOK_EVERY_MS,
    )?;
    // Both live as long as the worker.
    hear.forget();
    look.forget();
    Ok(())
}
