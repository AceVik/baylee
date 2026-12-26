//! Which of an account's registered devices count.
//!
//! A device's statement signs its keys together with the account's tag
//! (`baylee_seal::verify_device`), and every client checks it: a device
//! whose statement does not hold is nobody's to write to. A tag can change
//! (Baylee Central gives a player the one they have there), and the devices
//! registered before still name the old one. They are left out wherever
//! devices are named or counted, so that one computer no longer used does
//! not keep a whole table from writing.

use super::Shared;
use baylee_db::social::{self as db, Device, Who};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use uuid::Uuid;

/// The most answers kept: a statement is checked once, not with every send.
const MOST_KEPT: usize = 20_000;

/// A statement: the device whose id is the fingerprint of the key that
/// signed it, the tag it is asked for and the signature.
type Statement = (String, i32, Vec<u8>);

/// What was found of each statement.
#[derive(Default)]
pub(crate) struct Statements(Mutex<HashMap<Statement, bool>>);

impl Statements {
    /// Whether `device`'s statement holds for an account of `tag`.
    fn holds(&self, tag: i32, device: &Device) -> bool {
        let key = (device.id.clone(), tag, device.dsig.clone());
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(holds) = kept.get(&key) {
            return *holds;
        }
        let holds = holds(&crate::handle::tag_text(tag), device);
        if kept.len() >= MOST_KEPT {
            kept.clear();
        }
        kept.insert(key, holds);
        holds
    }
}

/// Whether `device`'s keys are signed for `tag`, by the key its id names.
fn holds(tag: &str, device: &Device) -> bool {
    let (Ok(ik), Ok(dk), Ok(dsig)) = (
        <[u8; 32]>::try_from(device.ik.as_slice()),
        <[u8; 32]>::try_from(device.dk.as_slice()),
        <[u8; 64]>::try_from(device.dsig.as_slice()),
    ) else {
        return false;
    };
    baylee_seal::device_id(&ik) == device.id
        && baylee_seal::verify_device(tag, &ik, &dk, &dsig).is_ok()
}

/// The devices of `whos` that count, oldest first.
///
/// # Errors
///
/// When the query fails.
pub(crate) async fn of(state: &Shared, whos: &[Who]) -> anyhow::Result<Vec<Device>> {
    let ids: Vec<Uuid> = whos.iter().map(|who| who.id).collect();
    let mut devices = db::devices_of(&state.db, &ids).await?;
    devices.retain(|device| {
        whos.iter()
            .find(|who| who.id == device.account_id)
            .is_some_and(|who| state.social.statements.holds(who.tag, device))
    });
    Ok(devices)
}

/// Removes `account`'s devices whose statement does not hold for its `tag`,
/// and answers those that stay. `but` is the one being registered: it says
/// itself anew.
///
/// # Errors
///
/// When a query fails.
pub(crate) async fn tidied(
    state: &Shared,
    account: Uuid,
    tag: i32,
    but: &str,
) -> anyhow::Result<Vec<Device>> {
    let (stay, gone): (Vec<Device>, Vec<Device>) = db::devices_of(&state.db, &[account])
        .await?
        .into_iter()
        .partition(|device| device.id == but || state.social.statements.holds(tag, device));
    for device in &gone {
        db::remove_device(&state.db, account, &device.id).await?;
        state
            .social
            .close_device(&device.id, 4003, "device removed");
    }
    if !gone.is_empty() {
        tracing::info!(
            count = gone.len(),
            "social: devices registered under an earlier tag were removed"
        );
    }
    Ok(stay)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(tag: &str, seed: u64) -> Device {
        let (_, public) = baylee_seal::testkit::registered(tag, seed);
        let now = time::OffsetDateTime::UNIX_EPOCH;
        Device {
            id: baylee_seal::device_id(&public.ik),
            account_id: Uuid::nil(),
            ik: public.ik.to_vec(),
            dk: public.dk.to_vec(),
            dsig: public.dsig.to_vec(),
            label: "macOS".into(),
            added_at: now,
            seen_at: now,
        }
    }

    #[test]
    fn a_statement_holds_for_its_own_tag_and_no_other() {
        let statements = Statements::default();
        let tag = 0x1234;
        let own = device(&crate::handle::tag_text(tag), 1);
        assert!(statements.holds(tag, &own));
        assert!(statements.holds(tag, &own), "the kept answer is the same");
        assert!(!statements.holds(0x1235, &own));

        // Another key under the same statement, and one under another id.
        let other = device(&crate::handle::tag_text(tag), 2);
        assert!(!statements.holds(
            tag,
            &Device {
                dk: other.dk.clone(),
                dsig: other.dsig.clone(),
                ..device(&crate::handle::tag_text(tag), 1)
            }
        ));
        assert!(!statements.holds(
            tag,
            &Device {
                id: own.id.clone(),
                ..other
            }
        ));
    }
}
