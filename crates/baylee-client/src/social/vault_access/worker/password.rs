//! The vault behind a password, for an account that a gateway keeps itself.

use super::central::bounded_read;
use super::{
    Arc, AtomicBool, ChatHome, Choice, Error, Job, Me, Mutex, Ordering, OsEntropy, Ready, Scope,
    SecretStore as _, Session, Social, SocialHost, WORKER_BUSY, Zeroizing, mpsc, now_ms, social,
};
use social::vault::password::PasswordStore;

pub(super) fn begin(
    host: &mut SocialHost,
    choice: Choice,
    password: Zeroizing<String>,
    previous: Option<Zeroizing<String>>,
    rewrap: Option<Zeroizing<String>>,
) {
    if host.vault.busy() || host.machine.is_some() {
        return;
    }
    let Some(root) = crate::social::config_dir() else {
        return;
    };
    let Some(session) = host.session.clone().filter(|s| !s.guest) else {
        return;
    };
    if WORKER_BUSY
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        host.vault.error = Some(Error::Busy);
        return;
    }
    let prefs = host.vault.prefs.clone();
    let keep = host.keep_days;
    let cancelled = Arc::new(AtomicBool::new(false));
    let cancel_job = cancelled.clone();
    let (sender, receiver) = mpsc::channel();
    host.vault.attempted = true;
    host.vault.error = None;
    host.vault.job = Some(Job {
        receiver: Mutex::new(receiver),
        cancelled,
    });
    std::thread::spawn(move || {
        struct Done;
        impl Drop for Done {
            fn drop(&mut self) {
                WORKER_BUSY.store(false, Ordering::Release);
            }
        }
        let _done = Done;
        let result = prepare(
            &root,
            &session,
            choice,
            &password,
            previous.as_deref().map(String::as_str),
            rewrap.as_deref().map(String::as_str),
            &cancel_job,
        )
        .and_then(|(disk, store)| {
            if cancel_job.load(Ordering::Acquire) {
                return Err(Error::Busy);
            }
            let slot = social::SecretSlot::new(&session.tag, &session.gateway);
            let secrets = store.load(&slot).map_err(|_| Error::Io)?;
            let stored = disk.read(social::disk::STATE_FILE);
            let me = Me {
                tag: session.tag,
                handle: session.handle,
                guest: false,
                gateway: session.gateway,
            };
            let (mut machine, mut effects) =
                Social::start(me, stored, secrets, prefs, now_ms(), &mut OsEntropy);
            machine.set_key_home(social::KeyHome::Password);
            machine.set_keep_days(keep);
            effects.extend(machine.restore(&*disk, now_ms(), &mut OsEntropy));
            Ok(Ready {
                machine,
                effects,
                disk,
                store: Box::new(store),
                sync: None,
            })
        });
        let _ = sender.send(result);
    });
}

// The network already accepted the new password before this runs. If the
// old wrapper still opens, rewrap it; a reset password is not recovery.
#[allow(clippy::too_many_arguments)] // one bounded job, no credentials in persistent state
pub(super) fn prepare(
    root: &std::path::Path,
    session: &Session,
    choice: Choice,
    password: &str,
    previous: Option<&str>,
    rewrap: Option<&str>,
    cancelled: &AtomicBool,
) -> Result<(ChatHome, PasswordStore), Error> {
    let scope = Scope::new(&session.tag, &session.gateway)?;
    let slot = social::SecretSlot::new(&session.tag, &session.gateway);
    let folder = root.join(scope.folder()).join("chat");
    if cancelled.load(Ordering::Acquire) {
        return Err(Error::Busy);
    }
    let mut changed_password = None;
    let store = if choice == Choice::Unlock {
        match PasswordStore::open(root, scope.clone(), slot.clone(), password, None) {
            Ok(store) => store,
            Err(Error::Authentication) if previous.is_some() => {
                let store = PasswordStore::open(
                    root,
                    scope.clone(),
                    slot.clone(),
                    previous.unwrap_or_default(),
                    None,
                )?;
                if cancelled.load(Ordering::Acquire) {
                    return Err(Error::Busy);
                }
                changed_password = Some(password);
                store
            }
            Err(error) => return Err(error),
        }
    } else {
        if folder.try_exists().map_err(|_| Error::Io)? {
            return Err(Error::Exists);
        }
        let secrets = baylee_seal::DeviceSecrets::generate(&mut OsEntropy);
        PasswordStore::open(
            root,
            scope,
            slot.clone(),
            password,
            Some(&secrets.to_bytes()),
        )?
    };
    // A damaged state must not be treated as a brand-new device by Social.
    if folder.join(social::disk::STATE_FILE).exists() {
        let value = Zeroizing::new(
            store
                .load(&slot)
                .map_err(|_| Error::Io)?
                .ok_or(Error::Missing)?,
        );
        let secrets = social::vault::decode_secrets(&value).ok_or(Error::Format)?;
        validate_state(&folder, &secrets)?;
    }
    if let Some(new_password) = rewrap.or(changed_password) {
        if cancelled.load(Ordering::Acquire) {
            return Err(Error::Busy);
        }
        store.rewrap(new_password)?;
    }
    Ok((Box::new(social::disk::DirDisk::new(folder)), store))
}

fn validate_state(
    folder: &std::path::Path,
    secrets: &baylee_seal::DeviceSecrets,
) -> Result<(), Error> {
    let bytes = bounded_read(&folder.join(social::disk::STATE_FILE))?;
    Social::validate_stored_state(secrets, &bytes).map_err(|_| Error::Authentication)?;
    Ok(())
}
