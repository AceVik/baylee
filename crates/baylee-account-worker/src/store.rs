//! What the browser keeps while the page is gone: a sign-in that is on the
//! website, and the session with the master key. Each is one record, sealed.
//!
//! It is sealed with AES-256-GCM under a Web Crypto key made for that one record
//! and never extractable, bound to what the caller names, and both lie in
//! `IndexedDB`. This is how Central's website keeps the chat identity
//! (`central:docs/accounts/central-chat.md`), and it buys the same: the sealed
//! bytes alone are worth nothing, but whoever runs code in this origin, or reads
//! the browser's profile, where the key lies beside them, has everything.

use baylee_account::{
    Endpoint, Error,
    clerk::far::{Keeper, Kept},
};
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast as _, prelude::*};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Crypto, CryptoKey, IdbDatabase, IdbFactory, IdbObjectStore, IdbOpenDbRequest, IdbRequest,
    IdbTransactionMode, SubtleCrypto, WorkerGlobalScope,
};
use zeroize::Zeroizing;

const DATABASE: &str = "baylee-account";
const TABLE: &str = "kept";
const DOMAIN: &[u8] = b"baylee/kept-account/v1\0";
const NONCE: usize = 12;

/// The account's two records, for one Central: another one's do not open.
pub(crate) struct Sealed {
    central: Vec<u8>,
}

impl Sealed {
    pub(crate) fn for_central(central: &Endpoint) -> Self {
        Self {
            central: central.issuer().to_vec(),
        }
    }

    fn bound(&self, record: &str) -> Vec<u8> {
        [&self.central, record.as_bytes()].concat()
    }
}

const fn name(what: Kept) -> &'static str {
    match what {
        Kept::SignIn => "sign-in",
        Kept::Session => "session",
    }
}

impl Keeper for Sealed {
    async fn keep(&self, what: Kept, plain: &Zeroizing<Vec<u8>>) -> Result<(), Error> {
        let name = name(what);
        keep(name, plain, &self.bound(name))
            .await
            .map_err(|_| Error::Unavailable)
    }
    async fn take(&self, what: Kept) -> Option<Zeroizing<Vec<u8>>> {
        take(name(what), &self.bound(name(what))).await
    }
    async fn forget(&self, what: Kept) {
        let _ = forget(name(what)).await;
    }
}

/// Keeps `plain` as `record`, in place of whatever was kept so. It is given
/// back only for the same `bound`.
///
/// # Errors
/// The browser keeps nothing for this page.
pub(crate) async fn keep(
    record: &str,
    plain: &Zeroizing<Vec<u8>>,
    bound: &[u8],
) -> Result<(), JsValue> {
    let crypto = crypto()?;
    let subtle = crypto.subtle();
    let kind = object(&[("name", "AES-GCM".into()), ("length", 256.into())])?;
    let uses = Array::of2(&"encrypt".into(), &"decrypt".into());
    let key = JsFuture::from(subtle.generate_key_with_object(&kind, false, &uses)?).await?;
    let nonce = Uint8Array::new_with_length(u32::try_from(NONCE).unwrap_or(0));
    crypto.get_random_values_with_array_buffer_view(&nonce)?;
    let sealing = subtle.encrypt_with_object_and_u8_array(
        &method(&nonce, bound)?,
        key.unchecked_ref::<CryptoKey>(),
        plain,
    )?;
    let sealed = JsFuture::from(sealing).await?;
    let sealed = object(&[("key", key), ("nonce", nonce.into()), ("sealed", sealed)])?;
    let table = table(IdbTransactionMode::Readwrite).await?;
    done(&table.put_with_key(&sealed, &record.into())?).await?;
    Ok(())
}

/// What was kept as `record` for `bound`. A record for anything else, or one that does not
/// open, is deleted.
pub(crate) async fn take(record: &str, bound: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let table = table(IdbTransactionMode::Readonly).await.ok()?;
    let sealed = done(&table.get(&record.into()).ok()?).await.ok()?;
    if sealed.is_undefined() {
        return None;
    }
    if let Ok(plain) = open(&crypto().ok()?.subtle(), &sealed, bound).await {
        return Some(plain);
    }
    let _ = forget(record).await;
    None
}

/// Forgets it.
///
/// # Errors
/// The browser keeps nothing for this page.
pub(crate) async fn forget(record: &str) -> Result<(), JsValue> {
    let table = table(IdbTransactionMode::Readwrite).await?;
    done(&table.delete(&record.into())?).await?;
    Ok(())
}

async fn open(
    subtle: &SubtleCrypto,
    record: &JsValue,
    bound: &[u8],
) -> Result<Zeroizing<Vec<u8>>, JsValue> {
    let part = |name: &str| Reflect::get(record, &name.into());
    let key: CryptoKey = part("key")?.dyn_into()?;
    let nonce: Uint8Array = part("nonce")?.dyn_into()?;
    let sealed = Uint8Array::new(&part("sealed")?).to_vec();
    let opening =
        subtle.decrypt_with_object_and_u8_array(&method(&nonce, bound)?, &key, &sealed)?;
    let plain = Uint8Array::new(&JsFuture::from(opening).await?);
    let own = Zeroizing::new(plain.to_vec());
    plain.fill(0, 0, plain.length());
    Ok(own)
}

fn method(nonce: &Uint8Array, bound: &[u8]) -> Result<Object, JsValue> {
    let bound = Uint8Array::from([DOMAIN, bound].concat().as_slice());
    object(&[
        ("name", "AES-GCM".into()),
        ("iv", nonce.into()),
        ("additionalData", bound.into()),
    ])
}

pub(crate) fn object(fields: &[(&str, JsValue)]) -> Result<Object, JsValue> {
    let object = Object::new();
    for (name, value) in fields {
        Reflect::set(&object, &(*name).into(), value)?;
    }
    Ok(object)
}

fn scope() -> Result<WorkerGlobalScope, JsValue> {
    Ok(js_sys::global().dyn_into::<WorkerGlobalScope>()?)
}

fn crypto() -> Result<Crypto, JsValue> {
    scope()?.crypto()
}

pub(crate) async fn table(mode: IdbTransactionMode) -> Result<IdbObjectStore, JsValue> {
    let databases: IdbFactory = scope()?
        .indexed_db()?
        .ok_or_else(|| JsValue::from_str("no storage"))?;
    let opening: IdbOpenDbRequest = databases.open_with_u32(DATABASE, 1)?;
    let make = Closure::once({
        let opening = opening.clone();
        move || -> Result<(), JsValue> {
            let database: IdbDatabase = opening.result()?.dyn_into()?;
            database.create_object_store(TABLE).map(drop)
        }
    });
    opening.set_onupgradeneeded(Some(make.as_ref().unchecked_ref()));
    let database: IdbDatabase = done(&opening).await?.dyn_into()?;
    let within = database.transaction_with_str_and_mode(TABLE, mode)?;
    // It closes once this transaction is through.
    database.close();
    within.object_store(TABLE)
}

/// The request's result, once the browser has it.
pub(crate) async fn done(request: &IdbRequest) -> Result<JsValue, JsValue> {
    let answer = Promise::new(&mut |well: Function, ill: Function| {
        let well = Closure::once_into_js({
            let request = request.clone();
            move || {
                well.call1(
                    &JsValue::NULL,
                    &request.result().unwrap_or(JsValue::UNDEFINED),
                )
            }
        });
        let ill = Closure::once_into_js(move || ill.call0(&JsValue::NULL));
        request.set_onsuccess(Some(well.unchecked_ref()));
        request.set_onerror(Some(ill.unchecked_ref()));
    });
    JsFuture::from(answer).await
}
