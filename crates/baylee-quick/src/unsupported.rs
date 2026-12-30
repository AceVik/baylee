use crate::{Blob, Error, Outcome, Request, Sealer, Unavailable, Window};

/// A platform without a device seal.
pub struct Native;

const fn reason() -> Unavailable {
    // PLATFORM(browser): WebAuthn PRF requires a page and a user gesture.
    if cfg!(target_arch = "wasm32") {
        Unavailable::Browser
    } else if cfg!(target_os = "linux") {
        Unavailable::NoKeyRelease
    } else {
        Unavailable::Unsupported
    }
}

impl Sealer for Native {
    fn available(&self) -> Result<(), Unavailable> {
        Err(reason())
    }
    fn seal(&self, _: &[u8; 32]) -> Result<Blob, Error> {
        Err(Error::NotAvailable(reason()))
    }
    fn unseal(&self, _: &Blob, _: Window, _: &str) -> Request {
        Request::ready(Outcome::NotAvailable(reason()))
    }
    fn forget(&self, _: &Blob) -> Result<(), Error> {
        Err(Error::NotAvailable(reason()))
    }
}
