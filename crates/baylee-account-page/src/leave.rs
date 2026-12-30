//! The ways out of the page. It is served with `Referrer-Policy: no-referrer`,
//! so nothing learns from it where a player came from, with one exception.
use wasm_bindgen::{JsCast as _, prelude::*};
use web_sys::HtmlAnchorElement;

/// Goes on to the website's consent page, in this tab. This one request names the
/// page it comes from: the website asks its question only then, so that no link in
/// a chat or on another page can put it.
///
/// # Errors
/// Outside a page.
pub fn for_the_website(address: &str) -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or("no page")?;
    let link: HtmlAnchorElement = document.create_element("a")?.dyn_into()?;
    link.set_href(address);
    link.set_referrer_policy("origin");
    link.click();
    Ok(())
}

/// Opens `address` beside the page. It is not told where the player came from and
/// gets no hold on the page.
///
/// # Errors
/// The browser opens nothing here.
pub fn beside(address: &str) -> Result<(), JsValue> {
    web_sys::window()
        .ok_or("no page")?
        .open_with_url_and_target_and_features(address, "_blank", "noopener,noreferrer")
        .map(drop)
}
