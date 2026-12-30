use crate::{Blob, Error, Outcome, Request, Sealer, Secret, Unavailable, Window};
use std::sync::Mutex;

/// Development only. An opaque handle names a secret in this instance's
/// memory. No plaintext goes to disk and a restart loses all handles.
#[derive(Default)]
pub struct Software {
    keys: Mutex<Vec<([u8; 32], Secret)>>,
    next: Mutex<Option<Outcome>>,
}

impl Software {
    /// Supply the next simulated system response.
    pub fn respond(&mut self, outcome: Outcome) {
        self.next = Mutex::new(Some(outcome));
    }
}

impl Sealer for Software {
    fn available(&self) -> Result<(), Unavailable> {
        Ok(())
    }

    fn seal(&self, secret: &[u8; 32]) -> Result<Blob, Error> {
        let mut handle = [0; 32];
        getrandom::fill(&mut handle).map_err(|_| Error::Failed)?;
        self.keys
            .lock()
            .map_err(|_| Error::Failed)?
            .push((handle, Secret::copy(secret)));
        Ok(Blob(handle.to_vec()))
    }

    fn unseal(&self, blob: &Blob, _: Window, _: &str) -> Request {
        if let Ok(mut next) = self.next.lock()
            && let Some(reply) = next.take()
        {
            return Request::ready(reply);
        }
        let Ok(keys) = self.keys.lock() else {
            return Request::ready(Outcome::Failed);
        };
        Request::ready(
            keys.iter()
                .find(|(id, _)| blob.0 == id[..])
                .map_or(Outcome::KeyDead, |(_, key)| {
                    Outcome::Unsealed(Secret::copy(key.bytes()))
                }),
        )
    }

    fn forget(&self, blob: &Blob) -> Result<(), Error> {
        self.keys
            .lock()
            .map_err(|_| Error::Failed)?
            .retain(|(id, _)| blob.0 != id[..]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_answer_even_if_cancelled_or_forgotten() {
        let mut sealer = Software::default();
        assert!(sealer.available().is_ok());
        let blob = sealer.seal(&[5; 32]).unwrap();
        let ask = |s: &Software| s.unseal(&blob, None, "test");
        assert!(matches!(ask(&sealer).poll(), Some(Outcome::Unsealed(s)) if s.bytes() == &[5;32]));
        let mut request = ask(&sealer);
        request.cancel();
        assert!(matches!(request.poll(), Some(Outcome::Cancelled)));
        assert!(request.poll().is_none());
        for reply in [
            Outcome::Cancelled,
            Outcome::LockedOut,
            Outcome::KeyDead,
            Outcome::NotAvailable(Unavailable::NoBiometrics),
            Outcome::Failed,
        ] {
            let expected = std::mem::discriminant(&reply);
            sealer.respond(reply);
            let mut request = ask(&sealer);
            assert_eq!(std::mem::discriminant(&request.poll().unwrap()), expected);
            assert!(request.poll().is_none());
        }
        sealer.forget(&blob).unwrap();
        assert!(matches!(ask(&sealer).poll(), Some(Outcome::KeyDead)));
    }
}
