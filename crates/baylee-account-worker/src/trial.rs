//! What only the browser test starts (`examples/trial.rs` of
//! `baylee-account-page`).
use crate::{serve_from, store};
use baylee_account::{Account, Endpoint, Error, clerk::far::Door};
use js_sys::{Array, JSON, Object, Reflect, Uint8Array, WebAssembly};
use wasm_bindgen::{JsCast as _, prelude::*};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{BroadcastChannel, DedicatedWorkerGlobalScope, IdbTransactionMode, RequestInit};
use zeroize::Zeroizing;

fn scope() -> Result<DedicatedWorkerGlobalScope, JsValue> {
    Ok(js_sys::global().dyn_into()?)
}

/// [`crate::serve`] with the stand-in Central its own address names. Asked on
/// the channel `memory`, it hands the test's server this worker's memory.
#[wasm_bindgen]
pub fn serve_trial(early: &Array) -> Result<(), JsValue> {
    let shown = BroadcastChannel::new("memory")?;
    let show = Closure::<dyn FnMut()>::new({
        let shown = shown.clone();
        move || {
            let shown = shown.clone();
            spawn_local(async move {
                let _ = show_memory().await;
                let _ = shown.post_message(&"shown".into());
            });
        }
    });
    shown.set_onmessage(Some(show.as_ref().unchecked_ref()));
    show.forget();

    let address = scope()?.location().search();
    let central = address.trim_start_matches("?central=");
    let central = Endpoint::development(central).map_err(|error| error.to_string())?;
    serve_from(central, Link, early)
}

const CODE: &str = "#code=made-up";
const BEGUN: &[u8] = b"begun";
const KEPT: &[u8] = b"made-up-session";

/// The page's sign-in with a stand-in Central, whose one pairing link does the
/// website's part: the page is sent to itself.
struct Link;

fn claim(central: &Endpoint) -> Result<Account, Error> {
    Account::claim_pairing(central.clone(), &[7; 32], &[9; 32])?
        .redeem()?
        .accept()
}

impl Door for Link {
    fn begin(&self, _: &Endpoint) -> Result<(String, Zeroizing<Vec<u8>>), Error> {
        let page = scope().map_err(|_| Error::Unavailable)?.location();
        let address = format!("{}/{}{CODE}", page.origin(), page.search());
        Ok((address, Zeroizing::new(BEGUN.into())))
    }
    fn redeem(&self, central: &Endpoint, begun: &[u8], fragment: &str) -> Result<Account, Error> {
        if (begun, fragment) == (BEGUN, CODE) {
            claim(central)
        } else {
            Err(Error::Rejected)
        }
    }
    fn put_away(&self, _: &Account) -> Result<Zeroizing<Vec<u8>>, Error> {
        Ok(Zeroizing::new(KEPT.into()))
    }
    fn take_up(&self, central: &Endpoint, kept: &[u8]) -> Result<Account, Error> {
        if kept == KEPT {
            claim(central)
        } else {
            Err(Error::Rejected)
        }
    }
}

async fn show_memory() -> Result<(), JsValue> {
    let memory: WebAssembly::Memory = wasm_bindgen::memory().dyn_into()?;
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_body(&Uint8Array::new(&memory.buffer()));
    let sent = scope()?.fetch_with_str_and_init("/worker-memory", &request);
    JsFuture::from(sent).await.map(drop)
}

/// Keeps a made-up record and looks at it from outside, or, after the reload,
/// takes it back.
#[wasm_bindgen]
pub async fn store_trial() -> Result<(), JsValue> {
    let scope = scope()?;
    let seen = if scope.location().search() == "?keep" {
        keep().await
    } else {
        take().await
    };
    let word = match seen {
        Ok(seen) => JSON::stringify(&seen)?.into(),
        Err(why) => format!("{why:?}").into(),
    };
    scope.post_message(&word)
}

/// A record of its own, beside the account's.
const RECORD: &str = "trial";

fn made_up() -> Zeroizing<Vec<u8>> {
    Zeroizing::new((1..=96).collect())
}

async fn keep() -> Result<Object, JsValue> {
    store::keep(RECORD, &made_up(), b"one").await?;
    let table = store::table(IdbTransactionMode::Readonly).await?;
    let record = store::done(&table.get(&RECORD.into())?).await?;
    let sealed = Uint8Array::new(&Reflect::get(&record, &"sealed".into())?).to_vec();
    let key = Reflect::get(&record, &"key".into())?.dyn_into()?;
    let export = scope()?.crypto()?.subtle().export_key("raw", &key)?;
    let export = match JsFuture::from(export).await {
        Ok(_) => "exported".into(),
        Err(why) => Reflect::get(&why, &"name".into())?,
    };
    let plain = made_up();
    let bare = sealed.windows(8).any(|part| part == &plain[..8]);
    store::object(&[("plain_in_the_record", bare.into()), ("export", export)])
}

async fn take() -> Result<Object, JsValue> {
    let taken = async |bound: &[u8]| -> JsValue {
        store::take(RECORD, bound)
            .await
            .map_or(JsValue::NULL, |plain| {
                Array::from(&Uint8Array::from(plain.as_slice())).into()
            })
    };
    let own = taken(b"one").await;
    let others = taken(b"two").await;
    let own_after_that = taken(b"one").await;
    store::keep(RECORD, &made_up(), b"one").await?;
    store::forget(RECORD).await?;
    store::object(&[
        ("own", own),
        ("others", others),
        ("own_after_that", own_after_that),
        ("forgotten", taken(b"one").await),
    ])
}
