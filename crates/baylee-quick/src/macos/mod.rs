//! Only `CryptoKit` exposes a persistent representation for this Enclave key.
mod seal;

use crate::{Blob, Error, Outcome, Request, Sealer, Secret, Unavailable, Window};
use seal::Envelope;
use std::{
    ffi::c_void,
    sync::atomic::{AtomicBool, Ordering},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Point = [u8; 65];
const PACKET: usize = 65 + 12 + 48;
const MAX_KEY: usize = 8192 - PACKET;

// SAFETY: Enclave.swift exports these C signatures. Each buffer is borrowed
// synchronously and the cancellation callback runs only during exchange.
unsafe extern "C" {
    fn baylee_enclave_status(flags: *mut u32) -> i64;
    fn baylee_enclave_create(
        out: *mut u8,
        capacity: u32,
        length: *mut u32,
        point: *mut u8,
        point_capacity: u32,
        point_length: *mut u32,
    ) -> i64;
    fn baylee_enclave_exchange(
        blob: *const u8,
        count: u32,
        point: *const u8,
        point_size: u32,
        reason: *const u8,
        reason_size: u32,
        out: *mut u8,
        capacity: u32,
        length: *mut u32,
        flag: *const c_void,
        cancelled: extern "C" fn(*const c_void) -> bool,
    ) -> i64;
}

extern "C" fn cancelled(ptr: *const c_void) -> bool {
    // SAFETY: exchange supplies its borrowed AtomicBool unmodified. Swift
    // calls back on this worker before returning, never on the reply queue.
    unsafe { &*ptr.cast::<AtomicBool>() }.load(Ordering::Acquire)
}

/// Touch ID with a Secure Enclave key invalidated by enrolment changes.
pub struct Native;

impl Sealer for Native {
    fn device_name(&self) -> Option<String> {
        let system = rustix::system::uname();
        let name = system.nodename().to_str().ok()?;
        Some(name.strip_suffix(".local").unwrap_or(name).to_owned())
    }

    fn available(&self) -> std::result::Result<(), Unavailable> {
        let mut flags = 0;
        // SAFETY: the sole output is a writable 32-bit word.
        match unsafe { baylee_enclave_status(&raw mut flags) } {
            0 if flags == 7 => Ok(()),
            -8 => Err(Unavailable::LockedOut),
            -7 => Err(Unavailable::NotEnrolled),
            _ => Err(Unavailable::NoBiometrics),
        }
    }

    fn seal(&self, secret: &[u8; 32]) -> std::result::Result<Blob, Error> {
        self.available().map_err(Error::NotAvailable)?;
        let mut blob = vec![0; MAX_KEY];
        let mut point = [0; 65];
        let (mut length, mut size) = (0, 0);
        let capacity = u32::try_from(MAX_KEY).map_err(|_| Error::Failed)?;
        // SAFETY: two disjoint buffers of the indicated capacities and two
        // live, exclusive output lengths. Swift cannot retain these addresses.
        let code = unsafe {
            baylee_enclave_create(
                blob.as_mut_ptr(),
                capacity,
                &raw mut length,
                point.as_mut_ptr(),
                65,
                &raw mut size,
            )
        };
        if code != 0 || !(1..=capacity).contains(&length) || size != 65 || point[0] != 4 {
            return Err(Error::Failed);
        }
        blob.truncate(usize::try_from(length).map_err(|_| Error::Failed)?);
        Envelope::seal(&point, secret)
            .and_then(|packet| packet.write(&mut blob))
            .map_err(|_| Error::Failed)?;
        Ok(Blob(blob))
    }

    fn unseal(&self, blob: &Blob, _: Window, reason: &str) -> Request {
        if !(1..=256).contains(&reason.len())
            || reason.contains('\0')
            || !(PACKET + 1..=PACKET + MAX_KEY).contains(&blob.0.len())
        {
            return Request::ready(Outcome::Failed);
        }
        let (blob, reason) = (blob.0.clone(), reason.to_owned());
        Request::start(move |stop| {
            let (key, bytes) = blob.split_at(blob.len() - PACKET);
            let Ok(packet) = Envelope::read(bytes) else {
                return Outcome::Failed;
            };
            let mut secret = Secret::copy(&[0; 32]);
            let mut size = 0;
            let (Ok(count), Ok(len)) = (u32::try_from(key.len()), u32::try_from(reason.len()))
            else {
                return Outcome::Failed;
            };
            // SAFETY: all inputs and the flag outlive this synchronous call.
            // Swift writes at most 32 bytes and copies the reason before waiting.
            let code = unsafe {
                baylee_enclave_exchange(
                    key.as_ptr(),
                    count,
                    packet.peer.as_ptr(),
                    65,
                    reason.as_ptr(),
                    len,
                    secret.0.as_mut_ptr(),
                    32,
                    &raw mut size,
                    std::ptr::from_ref(stop).cast(),
                    cancelled,
                )
            };
            if code == 0 && size == 32 {
                return packet
                    .open(secret.bytes())
                    .map_or(Outcome::Failed, Outcome::Unsealed);
            }
            refusal(code)
        })
    }

    fn forget(&self, _: &Blob) -> std::result::Result<(), Error> {
        // There is no Keychain entry. The representation lives in the record alone.
        Ok(())
    }
}

fn refusal(code: i64) -> Outcome {
    match code {
        -2 | -3 | -4 | -9 | -128 => Outcome::Cancelled,
        -8 => Outcome::LockedOut,
        -7 | -25293 | -25300 => Outcome::KeyDead,
        -5 | -6 => Outcome::NotAvailable(Unavailable::NoBiometrics),
        _ => Outcome::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_and_lockout_do_not_retire_a_key() {
        assert!(matches!(refusal(-2), Outcome::Cancelled));
        assert!(matches!(refusal(-8), Outcome::LockedOut));
        assert!(matches!(refusal(-25300), Outcome::KeyDead));
        assert!(matches!(refusal(-1004), Outcome::Failed));
    }

    #[test]
    fn bridge_rejects_bad_buffers_before_using_the_enclave() {
        let mut length = 99;
        // SAFETY: these null outputs are explicitly checked before use.
        let code = unsafe {
            baylee_enclave_create(
                std::ptr::null_mut(),
                0,
                &raw mut length,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
            )
        };
        assert_eq!((code, length), (-70001, 0));
        let flag = AtomicBool::new(true);
        assert!(cancelled(std::ptr::from_ref(&flag).cast()));
    }
}
