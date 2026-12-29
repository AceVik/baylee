//! What a browser's worker gives the account in place of `desktop.rs`: one
//! blocking `XMLHttpRequest` for each request, which only a worker may make,
//! where `ureq` would open a socket, and the page's clock. Everything above it
//! (`http`, `gateway`, `tower`) stays as it is.
//!
//! The browser checks certificates and sends no request the page's policy does
//! not allow. Two things are weaker than on a desktop. A redirect is followed
//! before it can be refused, and a request's own time limit is not seen here,
//! only its agent's.
use js_sys::{Int32Array, Object, Reflect, SharedArrayBuffer, Uint8Array, WebAssembly};
use std::{
    cell::RefCell,
    collections::BTreeSet,
    io::Read as _,
    time::{Duration, SystemTime},
};
use ureq::{
    Body, RequestBuilder, SendBody,
    config::ConfigBuilder,
    http::{Request, Response, request::Parts},
    middleware::{Middleware, MiddlewareNext},
    typestate::{AgentScope, WithBody},
};
use wasm_bindgen::{JsCast as _, JsValue};
use web_sys::{XmlHttpRequest, XmlHttpRequestResponseType};

/// The time of day.
pub(crate) fn now() -> SystemTime {
    web_time::web::SystemTimeExt::to_std(web_time::SystemTime::now())
}

/// Where Central answers Baylee's own page.
pub(crate) fn asked_at(central: &crate::Endpoint) -> String {
    central.page_url()
}

/// The origin of the ranked relay a page plays through.
#[cfg(feature = "client")]
pub(crate) fn relay_of(central: &crate::Endpoint) -> String {
    let listener = central.page_url();
    listener.trim_end_matches(central_api::page::PATH).into()
}

/// Where Central takes the page's one file, a profile picture, and how.
#[cfg(feature = "client")]
pub(crate) fn upload_at(
    agent: &ureq::Agent,
    central: &crate::Endpoint,
    _: &str,
) -> RequestBuilder<WithBody> {
    agent.post(central.page_picture_url())
}

/// Settings of an agent whose requests the browser makes.
pub(crate) fn connected(https_only: bool, total: Duration) -> ConfigBuilder<AgentScope> {
    ureq::Agent::config_builder().middleware(Page { https_only, total })
}

/// What an agent on a desktop holds in its configuration.
struct Page {
    https_only: bool,
    total: Duration,
}

impl Middleware for Page {
    fn handle(
        &self,
        request: Request<SendBody>,
        _: MiddlewareNext,
    ) -> Result<Response<Body>, ureq::Error> {
        if self.https_only && request.uri().scheme_str() != Some("https") {
            return Err(ureq::Error::RequireHttpsOnly(request.uri().to_string()));
        }
        self.asked(request)
            .map_err(|_| ureq::Error::ConnectionFailed)
    }
}

/// Says that this client knows a playmat's border.
const BORDER: &str = central_api::advent::framing::CAPABILITY_HEADER;

thread_local! {
    /// Gateways from before pages could say it. The browser refuses such a question
    /// before it is sent, so they are asked without.
    static UNTOLD: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

impl Page {
    fn asked(&self, request: Request<SendBody>) -> Result<Response<Body>, JsValue> {
        let (mut parts, body) = request.into_parts();
        let mut sent = zeroize::Zeroizing::new(Vec::new());
        body.into_reader()
            .read_to_end(&mut sent)
            .map_err(|_| JsValue::NULL)?;
        if !parts.headers.contains_key(BORDER) {
            return self.exchange(&parts, &sent);
        }
        let host = parts.uri.authority().map_or_default(ToString::to_string);
        let untold = UNTOLD.with_borrow(|untold| untold.contains(&host));
        if !untold && let Ok(answer) = self.exchange(&parts, &sent) {
            return Ok(answer);
        }
        parts.headers.remove(BORDER);
        let answer = self.exchange(&parts, &sent)?;
        UNTOLD.with_borrow_mut(|untold| untold.insert(host));
        Ok(answer)
    }

    fn exchange(&self, parts: &Parts, sent: &[u8]) -> Result<Response<Body>, JsValue> {
        let asked = XmlHttpRequest::new()?;
        let url = parts.uri.to_string();
        asked.open_with_async(parts.method.as_str(), &url, false)?;
        asked.set_response_type(XmlHttpRequestResponseType::Arraybuffer);
        asked.set_timeout(u32::try_from(self.total.as_millis()).unwrap_or(u32::MAX));
        for (name, value) in &parts.headers {
            asked.set_request_header(name.as_str(), value.to_str().map_err(|_| JsValue::NULL)?)?;
        }
        if sent.is_empty() {
            asked.send()?;
        } else {
            asked.send_with_opt_u8_array(Some(sent))?;
        }
        // A blocking request follows a redirect and cannot be told not to.
        // Where it went is known only afterwards.
        if asked.response_url() != url {
            return Err(JsValue::from_str("redirected"));
        }
        let mut answer = Response::builder().status(asked.status()?);
        // A gateway's answer hides its date, and the browser complains about a
        // question for what is hidden.
        let shown = asked.get_all_response_headers()?.to_ascii_lowercase();
        for name in ["content-type", "date"] {
            if shown
                .lines()
                .any(|line| line.split(':').next() == Some(name))
                && let Some(value) = asked.get_response_header(name)?
            {
                answer = answer.header(name, value);
            }
        }
        let bytes = Uint8Array::new(&asked.response()?).to_vec();
        answer
            .body(Body::builder().data(bytes))
            .map_err(|_| JsValue::NULL)
    }
}

/// Stops this worker for `time`: the retry waits of [`crate::http`]. Without
/// memory that threads share a page has no `SharedArrayBuffer` by name, but an
/// engine may still make one for a WebAssembly memory. Where it does not, the
/// worker counts the time off: a wait Central asked for is never left out.
pub(crate) fn pause(time: Duration) {
    if try_sleep(time).is_err() {
        let until = web_time::Instant::now() + time;
        while web_time::Instant::now() < until {
            std::hint::spin_loop();
        }
    }
}

fn try_sleep(time: Duration) -> Result<(), JsValue> {
    let wanted = Object::new();
    for (name, value) in [
        ("initial", 1.into()),
        ("maximum", 1.into()),
        ("shared", JsValue::TRUE),
    ] {
        Reflect::set(&wanted, &name.into(), &value)?;
    }
    let shared: SharedArrayBuffer = WebAssembly::Memory::new(&wanted)?.buffer().unchecked_into();
    let word = Int32Array::new(&shared);
    #[allow(clippy::cast_precision_loss)]
    js_sys::Atomics::wait_with_timeout(&word, 0, 0, time.as_millis() as f64)?;
    Ok(())
}
