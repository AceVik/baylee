//! The device seal for Baylee Central. Enrol and remove on the account worker.
//! Start an unlock only on a person's request. Poll once per frame until it
//! finishes, or drop it to cancel. Never use a record to choose a server.
//!
//! Tests never touch system credentials. A person must check the actual
//! fingerprint or face prompt, retries and lockout, cancellation, enrolment
//! changes, and reopening after an update. Windows also needs a TPM, two
//! equal signatures and a foreground prompt on *every* use, even back to back.

mod record;
mod request;
// PLATFORM(browser): the page has no private native file store.
#[cfg(any(unix, windows))]
mod store;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
// PLATFORM(android): only Android has Keystore and the activity's JNI callback.
#[cfg(target_os = "android")]
mod android;
// PLATFORM(browser, mobile): refuse before starting a worker on unsupported systems.
#[cfg(not(any(target_os = "android", target_os = "macos", windows)))]
mod unsupported;

#[cfg(target_os = "macos")]
pub use macos::Native;
#[cfg(windows)]
pub use windows::Native;
// PLATFORM(android): the activity supplies the application context.
#[cfg(target_os = "android")]
pub use android::Native;
pub use record::{Binding, Record};
pub use request::Request;
// PLATFORM(browser): no native filesystem.
#[cfg(any(unix, windows))]
pub use store::Store;
// PLATFORM(browser, mobile): the refusal has the same interface as a system seal.
#[cfg(not(any(target_os = "android", target_os = "macos", windows)))]
pub use unsupported::Native;

#[cfg(feature = "dev-software")]
mod software;
#[cfg(feature = "dev-software")]
pub use software::Software;

use zeroize::Zeroizing;

/// An owned secret. Borrow its bytes only while sealing or restoring the account.
pub struct Secret(Zeroizing<[u8; 32]>);

impl Secret {
    /// Draw a fresh device secret.
    ///
    /// # Errors
    /// The system random source failed.
    pub fn generate() -> Result<Self, Error> {
        let mut secret = Self::copy(&[0; 32]);
        getrandom::fill(secret.0.as_mut()).map_err(|_| Error::Failed)?;
        Ok(secret)
    }

    /// Take a private copy. The caller still owns and must wipe the original.
    pub fn copy(bytes: &[u8; 32]) -> Self {
        Self(Zeroizing::new(*bytes))
    }

    /// Borrow the 32 bytes. Never log them.
    pub fn bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Opaque platform ciphertext. Only the matching sealer interprets its contents.
#[derive(Clone)]
pub struct Blob(Vec<u8>);

/// Why the system cannot offer an unlock. The caller translates these reasons.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unavailable {
    /// Linux fingerprint verification does not release a hardware key.
    NoKeyRelease,
    /// The browser has no native device seal.
    Browser,
    /// Android lacks per-operation biometric-only keys before API 30.
    AndroidTooOld,
    /// No usable strong biometric or secure hardware.
    NoBiometrics,
    /// There is no longer an enrolled fingerprint or face.
    NotEnrolled,
    /// The system has temporarily disabled biometric checks.
    LockedOut,
    /// Windows Hello has yet to demonstrate a prompt on every use.
    NotProvenYet,
    /// No adapter on this platform.
    Unsupported,
}

/// The single terminal reply to a request. Contains no provider diagnostics.
pub enum Outcome {
    /// The device released S.
    Unsealed(Secret),
    /// The person, system or caller cancelled.
    Cancelled,
    /// The system stopped retrying.
    LockedOut,
    /// The key was removed or invalidated. Discard its record.
    KeyDead,
    /// No service here.
    NotAvailable(Unavailable),
    /// No verified result. Keep the record.
    Failed,
}

/// Non-interactive operation errors, without input bytes or provider text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Unknown version, invalid binding or malformed record.
    Invalid,
    /// Authentication or key derivation failed.
    Authentication,
    /// Unsafe file, or private storage could not be read or updated.
    Io,
    /// Another worker owns the record store.
    Busy,
    /// All four account slots are occupied.
    Full,
    /// The system cannot perform this operation.
    NotAvailable(Unavailable),
    /// Sealing or cleanup failed.
    Failed,
}

/// An optional foreground window handle for Windows Hello. Other systems
/// use their application context. The caller retains ownership.
pub type Window = Option<std::num::NonZeroIsize>;

/// Only unsealing is a render-thread operation. Run all other calls on a worker.
pub trait Sealer {
    /// The system's display name for this machine, read only on enrolment.
    fn device_name(&self) -> Option<String> {
        None
    }

    /// Probe without presenting UI.
    ///
    /// # Errors
    /// Gives the reason to hide or disable the offer.
    fn available(&self) -> Result<(), Unavailable>;

    /// Give a fresh secret to the device.
    ///
    /// # Errors
    /// The platform could not create a protected key or seal the secret.
    fn seal(&self, secret: &[u8; 32]) -> Result<Blob, Error>;

    /// Ask the system to release S. Supply a short, localized reason.
    fn unseal(&self, blob: &Blob, window: Window, reason: &str) -> Request;

    /// Delete any platform key. Also remove the local record and revoke at Central.
    ///
    /// # Errors
    /// An invalid blob or a provider failure prevented deletion.
    fn forget(&self, blob: &Blob) -> Result<(), Error>;
}
