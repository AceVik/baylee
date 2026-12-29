//! A Central on this machine in place of the live one, for a page a developer
//! builds (`BAYLEE_ACCOUNT_LOCAL=1`, `docs/dev/commands.md`). Its own address
//! says where: `?central=` and, where they have ports of their own, `&page=`
//! for Central's listener for the page and `&site=` for the website. No page
//! for players is built with it: its release is refused with the words below in
//! it (`baylee_ops::webclient`).
use baylee_account::Endpoint;
use js_sys::global;
use wasm_bindgen::{JsCast as _, JsValue};
use web_sys::DedicatedWorkerGlobalScope;

/// What a build with this module can be told by.
const MARK: &str = "BAYLEE ACCOUNT WORKER FOR A CENTRAL ON THIS MACHINE";

pub(crate) fn central() -> Result<Endpoint, JsValue> {
    let scope: DedicatedWorkerGlobalScope = global().dyn_into()?;
    let address = scope.location().search();
    let named = |name: &str| {
        address
            .trim_start_matches('?')
            .split('&')
            .find_map(|field| field.strip_prefix(name)?.strip_prefix('='))
    };
    let central = named("central").ok_or(MARK)?;
    Endpoint::development(central)
        .and_then(|at| {
            at.with_page(
                named("page").unwrap_or(central),
                named("site").unwrap_or(central),
            )
        })
        .map_err(|why| format!("{MARK}: {why}").into())
}
