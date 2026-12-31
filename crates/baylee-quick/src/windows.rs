//! The unpackaged Hello credential can sign, but cannot decrypt. Its
//! signature on a per-key challenge must be deterministic and require UI.
use crate::{Blob, Error, Outcome, Request, Sealer, Secret, Unavailable, Window};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use subtle::ConstantTimeEq;
use windows::{
    Security::{
        Credentials::{
            KeyCredential, KeyCredentialAttestationStatus, KeyCredentialCreationOption,
            KeyCredentialManager as Manager, KeyCredentialStatus as Status,
        },
        Cryptography::CryptographicBuffer as Buffer,
    },
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
    core::{Array, HSTRING},
};
use zeroize::{Zeroize, Zeroizing};

// Enable only after observing a prompt on every signature, also minutes later.
const PROVEN: bool = false;
const CONTEXT: &[u8] = b"baylee/quick/hello/v1\0";
const SIZE: usize = 32 + 24 + 48;

/// Windows Hello. The release gate applies to every entry point.
pub struct Native;

fn gate() -> Result<(), Unavailable> {
    if PROVEN {
        Ok(())
    } else {
        Err(Unavailable::NotProvenYet)
    }
}

struct Apartment;
impl Apartment {
    fn enter() -> Result<Self, windows::core::Error> {
        // SAFETY: the calling worker owns the apartment until the local guard
        // drops. A failed initialization never constructs a guard.
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED)?;
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: successful initialization on this same worker, after its
        // last WinRT object has been released.
        unsafe {
            RoUninitialize();
        }
    }
}

fn name(id: &[u8]) -> HSTRING {
    use std::fmt::Write as _;
    let mut alias = String::from("app.baylee.quick.");
    for byte in id {
        let _ = write!(alias, "{byte:02x}");
    }
    HSTRING::from(alias)
}

fn attested(key: &KeyCredential) -> windows::core::Result<bool> {
    let report = key.GetAttestationAsync()?.join()?;
    Ok(report.Status()? == KeyCredentialAttestationStatus::Success
        && report.AttestationBuffer()?.Length()? > 0)
}

fn check(status: Status) -> Result<(), Outcome> {
    match status {
        Status::Success => Ok(()),
        Status::NotFound => Err(Outcome::KeyDead),
        Status::UserCanceled | Status::UserPrefersPassword => Err(Outcome::Cancelled),
        Status::SecurityDeviceLocked => Err(Outcome::LockedOut),
        _ => Err(Outcome::Failed),
    }
}

fn focus(window: Window) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetForegroundWindow, SetForegroundWindow,
    };
    let Some(window) = window else { return };
    // SAFETY: the system checks the opaque window handles. The class name
    // is a static terminated string. Never take focus from another app.
    unsafe {
        if GetForegroundWindow().addr() == window.get().cast_unsigned() {
            let dialog = FindWindowW(
                windows_sys::w!("Credential Dialog Xaml Host"),
                std::ptr::null(),
            );
            if !dialog.is_null() {
                SetForegroundWindow(dialog);
            }
        }
    }
}

fn failed(_: windows::core::Error) -> Outcome {
    Outcome::Failed
}

struct Signature(Array<u8>);
impl Drop for Signature {
    fn drop(&mut self) {
        self.0[..].zeroize();
    }
}

fn sign(
    key: &KeyCredential,
    id: &[u8],
    window: Window,
    stop: &AtomicBool,
) -> Result<Signature, Outcome> {
    let challenge = Buffer::CreateFromByteArray(&[CONTEXT, id].concat()).map_err(failed)?;
    if stop.load(Ordering::Acquire) {
        return Err(Outcome::Cancelled);
    }
    let pending = key.RequestSignAsync(&challenge).map_err(failed)?;
    while pending.Status().map_err(failed)?.0 == 0 {
        if stop.load(Ordering::Acquire) {
            let _ = pending.Cancel();
            return Err(Outcome::Cancelled);
        }
        focus(window);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let result = pending.join().map_err(failed)?;
    check(result.Status().map_err(failed)?)?;
    let mut bytes = Signature(Array::new());
    Buffer::CopyToByteArray(&result.Result().map_err(failed)?, &mut bytes.0).map_err(failed)?;
    if bytes.0.len() != 256 {
        return Err(Outcome::Failed);
    }
    Ok(bytes)
}

fn cipher(signature: &Signature) -> XChaCha20Poly1305 {
    let mut hash = Sha256::digest(&signature.0[..]);
    let cipher = XChaCha20Poly1305::new(&hash);
    hash.as_mut_slice().zeroize();
    cipher
}

fn open(bytes: &[u8], window: Window, stop: &AtomicBool) -> Result<Secret, Outcome> {
    let _apartment = Apartment::enter().map_err(failed)?;
    let id = &bytes[..32];
    let opened = Manager::OpenAsync(&name(id))
        .and_then(|op| op.join())
        .map_err(failed)?;
    check(opened.Status().map_err(failed)?)?;
    let key = opened.Credential().map_err(failed)?;
    if !attested(&key).map_err(failed)? {
        return Err(Outcome::NotAvailable(Unavailable::NoBiometrics));
    }
    let signature = sign(&key, id, window, stop)?;
    let nonce: [u8; 24] = bytes[32..56].try_into().map_err(|_| Outcome::Failed)?;
    let plain = Zeroizing::new(
        cipher(&signature)
            .decrypt(
                &XNonce::from(nonce),
                Payload {
                    msg: &bytes[56..],
                    aad: id,
                },
            )
            .map_err(|_| Outcome::Failed)?,
    );
    Ok(Secret::copy(
        plain.as_slice().try_into().map_err(|_| Outcome::Failed)?,
    ))
}

fn provider(_: windows::core::Error) -> Error {
    Error::Failed
}

impl Sealer for Native {
    fn device_name(&self) -> Option<String> {
        std::env::var("COMPUTERNAME").ok()
    }

    fn available(&self) -> Result<(), Unavailable> {
        gate()?;
        let _apartment = Apartment::enter().map_err(|_| Unavailable::NoBiometrics)?;
        Manager::IsSupportedAsync()
            .and_then(|op| op.join())
            .unwrap_or(false)
            .then_some(())
            .ok_or(Unavailable::NoBiometrics)
    }

    fn seal(&self, secret: &[u8; 32]) -> Result<Blob, Error> {
        self.available().map_err(Error::NotAvailable)?;
        let _apartment = Apartment::enter().map_err(provider)?;
        let mut id = [0; 32];
        let mut nonce = [0; 24];
        getrandom::fill(&mut id).map_err(|_| Error::Failed)?;
        getrandom::fill(&mut nonce).map_err(|_| Error::Failed)?;
        let alias = name(&id);
        let created =
            Manager::RequestCreateAsync(&alias, KeyCredentialCreationOption::FailIfExists)
                .and_then(|op| op.join())
                .map_err(provider)?;
        check(created.Status().map_err(provider)?).map_err(|_| Error::Failed)?;
        let seal = || {
            let key = created.Credential().map_err(provider)?;
            if !attested(&key).map_err(provider)? {
                return Err(Error::NotAvailable(Unavailable::NoBiometrics));
            }
            let stop = AtomicBool::new(false);
            let first = sign(&key, &id, None, &stop).map_err(|_| Error::Failed)?;
            let second = sign(&key, &id, None, &stop).map_err(|_| Error::Failed)?;
            if !bool::from(first.0[..].ct_eq(&second.0[..])) {
                return Err(Error::Failed);
            }
            let wrapped = cipher(&first)
                .encrypt(
                    &XNonce::from(nonce),
                    Payload {
                        msg: secret,
                        aad: &id,
                    },
                )
                .map_err(|_| Error::Failed)?;
            Ok(Blob([id.as_slice(), &nonce, &wrapped].concat()))
        };
        seal().inspect_err(|_| {
            let _ = Manager::DeleteAsync(&alias).and_then(|op| op.join());
        })
    }

    fn unseal(&self, blob: &Blob, window: Window, _: &str) -> Request {
        if let Err(why) = gate() {
            return Request::ready(Outcome::NotAvailable(why));
        }
        if blob.0.len() != SIZE {
            return Request::ready(Outcome::Failed);
        }
        let bytes = blob.0.clone();
        Request::start(move |stop| open(&bytes, window, stop).map_or_else(|e| e, Outcome::Unsealed))
    }

    fn forget(&self, blob: &Blob) -> Result<(), Error> {
        gate().map_err(Error::NotAvailable)?;
        if blob.0.len() != SIZE {
            return Err(Error::Invalid);
        }
        let _apartment = Apartment::enter().map_err(provider)?;
        Manager::DeleteAsync(&name(&blob.0[..32]))
            .and_then(|op| op.join())
            .map_err(provider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_before_any_system_call() {
        let blob = Blob(vec![0; SIZE]);
        assert_eq!(Native.available(), Err(Unavailable::NotProvenYet));
        assert!(matches!(Native.seal(&[0; 32]), Err(Error::NotAvailable(_))));
        assert!(matches!(
            Native.unseal(&blob, None, "test").poll(),
            Some(Outcome::NotAvailable(_))
        ));
        assert!(matches!(Native.forget(&blob), Err(Error::NotAvailable(_))));
    }
}
