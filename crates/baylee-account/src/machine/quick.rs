//! Installed clients only. Hold the store lock from selection through commit or
//! rollback. The renderer gets an opaque blob and returns one system outcome.
use crate::{
    Account, CentralHttp, Endpoint, Error,
    clerk::Clerk,
    data::SignInStep,
    device::{DeviceInfo, DevicePlatform},
    said::format_profile_handle,
    wire::{Identity, Request, Response},
};
use baylee_quick::{Binding, Blob, Native, Outcome, Record, Sealer, Secret, Store, Unavailable};
use central_client::device::{self, DeviceRecord};
use central_crypto::device::DeviceHalf;
use std::{path::PathBuf, sync::Arc};
use zeroize::Zeroizing;

/// One installation. The Android store is always the activity's no-backup folder.
#[derive(Clone)]
pub struct Local {
    system: Arc<dyn Sealer + Send + Sync>,
    store: Arc<dyn Fn() -> Result<Store, baylee_quick::Error> + Send + Sync>,
}

/// Safe reasons for the interface. No provider diagnostics cross this boundary.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failure {
    /// Nothing to report.
    Cancelled,
    /// Use the password for now.
    Locked,
    /// The system invalidated the enrolment.
    Changed,
    /// Central no longer accepts this device.
    Password,
    /// No local slot remains.
    Full,
    /// The private store could not be updated.
    Storage,
    /// The list has five entries.
    Limit,
    /// A temporary refusal, or no answer.
    Central(Error),
}

impl From<Error> for Failure {
    fn from(value: Error) -> Self {
        Self::Central(value)
    }
}

impl From<baylee_quick::Error> for Failure {
    fn from(value: baylee_quick::Error) -> Self {
        match value {
            baylee_quick::Error::Full => Self::Full,
            baylee_quick::Error::Busy => Self::Central(Error::Busy),
            _ => Self::Storage,
        }
    }
}

/// What the account page needs. No record or seal.
pub struct List {
    /// The entries at Central.
    pub devices: Vec<DeviceInfo>,
    /// Which one the switch controls.
    pub here: Option<[u8; 16]>,
    /// Whether this password login may show the offer.
    pub offer: bool,
}

impl Local {
    /// The system name for a new entry in the owner's device list.
    #[must_use]
    pub fn device_name(&self) -> Option<String> {
        self.system.device_name()
    }

    /// Connect to the native provider without showing a prompt.
    ///
    /// # Errors
    /// The platform cannot protect a key.
    pub fn native(root: PathBuf) -> Result<Self, Failure> {
        let system = Arc::new(Native::current()?);
        let owner = Arc::clone(&system);
        Ok(Self {
            system,
            store: Arc::new(move || owner.store(&root)),
        })
    }

    /// Use process-local test keys and an isolated profile.
    #[cfg(feature = "dev-software")]
    pub fn software(root: PathBuf, system: Arc<baylee_quick::Software>) -> Self {
        Self {
            system,
            store: Arc::new(move || Store::fixture(&root)),
        }
    }

    /// A prompt is only started by an explicit press, on the render thread.
    pub fn prompt(&self, blob: &Blob, reason: &str) -> baylee_quick::Request {
        self.system.unseal(blob, None, reason)
    }

    /// Read the names for the configured Central only. An older listener refuses
    /// even a challenge. Its refusal is never evidence against a record.
    ///
    /// # Errors
    /// Unsafe storage, or no capability here.
    pub fn choices(&self, endpoint: &Endpoint) -> Result<Vec<Binding>, Failure> {
        if !matches!(
            self.system.available(),
            Ok(()) | Err(Unavailable::LockedOut | Unavailable::NotEnrolled)
        ) {
            return Ok(Vec::new());
        }
        let choices: Vec<_> = (self.store)()?
            .records()?
            .into_iter()
            .filter(|r| r.binding().origin == endpoint.origin())
            .map(|r| r.binding().clone())
            .collect();
        if let Some(first) = choices.first() {
            let probe = CentralHttp::new(endpoint.clone()).exchange(
                &Request::DeviceChallenge {
                    device: first.device,
                },
                None,
            );
            if matches!(probe, Err(Error::Rejected))
                || matches!(probe, Ok(ref r) if !matches!(r, Response::DeviceChallenge { .. }))
            {
                return Ok(Vec::new());
            }
        }
        Ok(choices)
    }

    fn discard(&self, store: &mut Store, record: &Record) -> Result<(), Failure> {
        store.remove(record)?;
        self.system.forget(record.blob())?;
        Ok(())
    }

    fn mine(store: &Store, account: &Account) -> Result<Option<Record>, Failure> {
        Ok(store.records()?.into_iter().find(|r| {
            let b = r.binding();
            b.origin == account.endpoint_origin() && b.account == account.public_id()
        }))
    }

    /// A quiet offer is made once on this installation.
    ///
    /// # Errors
    /// The store is unavailable.
    pub fn offered(&self, account: [u8; 16]) -> Result<(), Failure> {
        Ok((self.store)()?.mark_offered(account)?)
    }
}

fn released(outcome: Outcome) -> Result<Secret, Failure> {
    match outcome {
        Outcome::Unsealed(secret) => Ok(secret),
        Outcome::Cancelled => Err(Failure::Cancelled),
        Outcome::KeyDead | Outcome::NotAvailable(Unavailable::NotEnrolled) => Err(Failure::Changed),
        Outcome::LockedOut | Outcome::NotAvailable(Unavailable::LockedOut) => Err(Failure::Locked),
        Outcome::NotAvailable(_) | Outcome::Failed => Err(Failure::Storage),
    }
}

// Central recognises the same public key if it committed the enrolment
// before the connection broke. Never generate a second key for the retry.
fn enrol_once<T>(
    public: &[u8; 32],
    mut send: impl FnMut(&[u8; 32]) -> Result<T, Error>,
) -> Result<T, Error> {
    match send(public) {
        Err(Error::Unavailable) => send(public),
        answer => answer,
    }
}

struct Unlocked<'a> {
    record: &'a Record,
    selected: &'a Binding,
    secret: Secret,
}

impl DeviceRecord for Unlocked<'_> {
    fn sign(&self, nonce: &[u8; 32]) -> Result<[u8; 64], Error> {
        self.selected
            .sign(&self.secret, nonce)
            .map_err(|_| Error::Rejected)
    }

    fn open(&self, identity: Identity, half: &DeviceHalf) -> Result<Zeroizing<[u8; 32]>, Error> {
        let expected = Binding {
            account: identity.account,
            epoch: identity.epoch,
            ..self.selected.clone()
        };
        self.record
            .open(&expected, &self.secret, &Secret::copy(half.as_bytes()))
            .map_err(|_| Error::Rejected)
    }
}

impl Account {
    /// Release the selected key, authenticate, then use the usual account restore.
    ///
    /// # Errors
    /// Only key invalidation and a definitive refusal retire the record.
    pub fn device_login(
        endpoint: Endpoint,
        local: &Local,
        selected: &Binding,
        ask: impl FnOnce(&Blob) -> Outcome,
    ) -> Result<(Self, String), Failure> {
        if selected.origin != endpoint.origin() {
            return Err(Failure::Password);
        }
        let mut store = (local.store)()?;
        let record = store
            .records()?
            .into_iter()
            .find(|r| r.binding() == selected)
            .ok_or(Failure::Password)?;
        let secret = released(ask(record.blob())).inspect_err(|failure| {
            if *failure == Failure::Changed {
                let _ = local.discard(&mut store, &record);
            }
        })?;
        let http = CentralHttp::new(endpoint);
        let login = device::sign_in(
            &http,
            selected.device,
            &Unlocked {
                record: &record,
                selected,
                secret,
            },
        );
        let (session, who) = match login {
            Err(Error::Rejected) => {
                local.discard(&mut store, &record)?;
                return Err(Failure::Password);
            }
            other => other?,
        };
        if who.username != selected.name {
            let _ = session.logout(&http);
            local.discard(&mut store, &record)?;
            return Err(Failure::Password);
        }
        drop(store);
        let handle = format_profile_handle(
            who.display_name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(who.username),
            who.tag,
        );
        let mut account = Self::restore(http, session, &mut SignInStep::Restore)?;
        account.proof.device = Some(selected.device);
        Ok((account, handle))
    }

    /// List this account's sign-in devices. A missing local device was revoked.
    ///
    /// # Errors
    /// Unavailable provider, private storage or Central.
    pub fn sign_in_devices(&self, local: &Local) -> Result<List, Failure> {
        local.system.available().map_err(|_| Failure::Storage)?;
        let mut store = (local.store)()?;
        let devices = self.session.devices(&self.http)?;
        let mut here = None;
        if let Some(record) = Local::mine(&store, self)? {
            let b = record.binding();
            if b.epoch == self.session.identity().epoch && devices.iter().any(|d| d.id == b.device)
            {
                here = Some(b.device);
            } else {
                local.discard(&mut store, &record)?;
            }
        }
        let offer = self.password_login()
            && here.is_none()
            && !store.offered(self.public_id())?
            && store.records()?.len() < 4
            && devices.len() < crate::device::PER_ACCOUNT;
        Ok(List {
            devices,
            here,
            offer,
        })
    }

    /// Remove one device, or all of them. A lost answer leaves the record until
    /// the next successful list or login settles it.
    ///
    /// # Errors
    /// The removal was refused or could not be confirmed.
    pub fn remove_sign_in_device(
        &self,
        local: &Local,
        id: Option<[u8; 16]>,
    ) -> Result<(), Failure> {
        let mut store = (local.store)()?;
        let mine = Local::mine(&store, self)?;
        if let Some(id) = id {
            self.session.remove_device(&self.http, id)?;
        } else {
            self.session.remove_devices(&self.http)?;
        }
        if let Some(record) = mine
            && id.is_none_or(|id| id == record.binding().device)
        {
            local.discard(&mut store, &record)?;
        }
        Ok(())
    }

    /// Turn on this device. The local unlock comes first, so a cancelled one
    /// leaves nothing at Central and sends no message about a new device. A
    /// lost enrolment answer is retried once with the identical public key.
    ///
    /// # Errors
    /// The system, store or Central refused. Undo any confirmed enrolment.
    pub fn enable_device(
        &mut self,
        local: &Local,
        platform: DevicePlatform,
        label: &str,
        ask: impl FnOnce(&Blob) -> Outcome,
    ) -> Result<(), Failure> {
        let mut store = (local.store)()?;
        if Local::mine(&store, self)?.is_some() {
            return Err(Failure::Central(Error::Conflict));
        }
        if store.records()?.len() >= 4 {
            return Err(Failure::Full);
        }
        let name = self.session.account_summary(&self.http)?.username;
        let secret = Secret::generate()?;
        let public = secret.public_key()?;
        let blob = local.system.seal(secret.bytes())?;
        let opens = released(ask(&blob)).and_then(|opened| {
            if opened.public_key()? == public {
                Ok(())
            } else {
                Err(Failure::Changed)
            }
        });
        if let Err(why) = opens {
            let _ = local.system.forget(&blob);
            return Err(why);
        }
        let enrol = self.with_proof(|session, http| {
            enrol_once(&public, |key| {
                session.enrol_device(http, key, label, platform)
            })
        });
        let added = enrol.map_err(|error| {
            let _ = local.system.forget(&blob);
            if error == Error::Conflict {
                Failure::Limit
            } else {
                Failure::Central(error)
            }
        })?;
        let binding = Binding {
            origin: self.endpoint_origin().into(),
            account: added.identity.account,
            epoch: added.identity.epoch,
            name,
            device: added.device,
        };
        let save = || -> Result<(), Failure> {
            let record = self.session.lend_master_key(|master| {
                Record::wrap(
                    binding,
                    blob.clone(),
                    &secret,
                    &Secret::copy(added.half.as_bytes()),
                    master,
                )
            })??;
            drop(added.half);
            drop(secret);
            if let Err(error) = store.put(&record) {
                let _ = store.remove(&record);
                return Err(error.into());
            }
            Ok(())
        };
        save().inspect_err(|_| {
            let _ = self.session.remove_device(&self.http, added.device);
            let _ = local.system.forget(&blob);
        })
    }
}

impl Clerk {
    /// Renew the same account without taking down its workers or table.
    ///
    /// # Errors
    /// The local binding must still name this exact account and key epoch.
    pub fn renew_device(
        &mut self,
        local: &Local,
        endpoint: Endpoint,
        device: [u8; 16],
        ask: impl FnOnce(&Blob) -> Outcome,
    ) -> Result<(), Failure> {
        let current = self.account_mut().ok_or(Failure::Cancelled)?;
        let selected = Local::mine(&(local.store)()?, current)?.ok_or(Failure::Password)?;
        let binding = selected.binding();
        if binding.device != device || binding.epoch != current.session.identity().epoch {
            return Err(Failure::Password);
        }
        let (mut renewed, _) = Account::device_login(endpoint, local, binding, ask)?;
        renewed.proof.prompt = current.proof.prompt.take();
        renewed.proof.generation = current.proof_generation().wrapping_add(1);
        *current = renewed;
        Ok(())
    }

    /// Use this worker's account for the local record store.
    ///
    /// # Errors
    /// A remote clerk never has a native provider.
    pub fn devices_here(&mut self, local: &Local) -> Result<List, Failure> {
        self.account_mut()
            .ok_or(Failure::Cancelled)?
            .sign_in_devices(local)
    }

    /// Turn on device sign-in after the local prompt succeeds.
    ///
    /// # Errors
    /// As for [`Account::enable_device`].
    pub fn enable_device(
        &mut self,
        local: &Local,
        platform: DevicePlatform,
        label: &str,
        ask: impl FnOnce(&Blob) -> Outcome,
    ) -> Result<(), Failure> {
        self.account_mut()
            .ok_or(Failure::Cancelled)?
            .enable_device(local, platform, label, ask)
    }

    /// Turn off one device or all of them.
    ///
    /// # Errors
    /// As for [`Account::remove_sign_in_device`].
    pub fn remove_device(&mut self, local: &Local, id: Option<[u8; 16]>) -> Result<(), Failure> {
        self.account_mut()
            .ok_or(Failure::Cancelled)?
            .remove_sign_in_device(local, id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_answer_reuses_the_enrolled_key_just_once() {
        let public = Secret::generate().unwrap().public_key().unwrap();
        let mut seen = Vec::new();
        let result = enrol_once(&public, |key| {
            seen.push(*key);
            if seen.len() == 1 {
                Err(Error::Unavailable)
            } else {
                Ok(7)
            }
        });
        assert_eq!(result, Ok(7));
        assert_eq!(seen, [public, public]);
        for error in [Error::Unavailable, Error::Rejected, Error::Busy] {
            let mut attempts = 0;
            let _ = enrol_once(&public, |_| {
                attempts += 1;
                Err::<(), _>(error)
            });
            assert_eq!(attempts, if error == Error::Unavailable { 2 } else { 1 });
        }
    }

    #[test]
    fn the_system_owns_retries_and_only_invalidation_is_terminal() {
        for (result, why) in [
            (Outcome::Failed, Failure::Storage),
            (Outcome::Cancelled, Failure::Cancelled),
            (Outcome::LockedOut, Failure::Locked),
            (Outcome::KeyDead, Failure::Changed),
            (
                Outcome::NotAvailable(Unavailable::NotEnrolled),
                Failure::Changed,
            ),
        ] {
            assert_eq!(released(result).err(), Some(why));
        }
    }
}
