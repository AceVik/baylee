//! How two versions of the account's settings become one.
use crate::Error;

/// The preferences an account that holds `stored` has once a client saved
/// `submitted` over them ([`Account::save`]), with no network in between: what
/// a client's own reader is tested against, since the account keeps every key
/// the client does not give it.
///
/// # Errors
/// None for one device alone; [`Error::Conflict`] is for two.
pub fn saved_over(
    stored: &serde_json::Value,
    submitted: serde_json::Value,
) -> Result<serde_json::Value, Error> {
    let mut local = stored.clone();
    overlay(&mut local, submitted);
    reconcile(stored, &local, stored)
}

/// Settings that were renamed: the object they stand in, the older name and
/// the one that took its place. [`overlay`] keeps every key it is not given,
/// so without this the older name stays beside the new one for good, and
/// clients 0.5.0 and 0.5.1 refuse to sign in to an account that holds both.
const RETIRED: [(&str, &str, &str); 1] = [("chat", "sounds", "notices")];

/// Removes each older name whose new one is there; whether there was any.
pub(crate) fn retire(preferences: &mut serde_json::Value) -> bool {
    let mut any = false;
    for (place, old, new) in RETIRED {
        if let Some(fields) = preferences
            .get_mut(place)
            .and_then(serde_json::Value::as_object_mut)
            && fields.contains_key(new)
        {
            any |= fields.remove(old).is_some();
        }
    }
    any
}

/// What the account holds after a device that read `base` saves `local`,
/// where `remote` is stored by now.
pub(crate) fn reconcile(
    base: &serde_json::Value,
    local: &serde_json::Value,
    remote: &serde_json::Value,
) -> Result<serde_json::Value, Error> {
    let mut next = merge(base, local, remote)?;
    retire(&mut next);
    Ok(next)
}

pub(crate) fn overlay(target: &mut serde_json::Value, submitted: serde_json::Value) {
    if let (Some(target), Some(fields)) = (target.as_object_mut(), submitted.as_object()) {
        for (key, value) in fields {
            if let Some(previous) = target.get_mut(key) {
                overlay(previous, value.clone());
            } else {
                target.insert(key.clone(), value.clone());
            }
        }
    } else {
        *target = submitted;
    }
}

pub(crate) fn merge(
    base: &serde_json::Value,
    local: &serde_json::Value,
    remote: &serde_json::Value,
) -> Result<serde_json::Value, Error> {
    if local == base {
        return Ok(remote.clone());
    }
    if remote == base || local == remote {
        return Ok(local.clone());
    }
    let (Some(base), Some(local), Some(remote)) =
        (base.as_object(), local.as_object(), remote.as_object())
    else {
        return Err(Error::Conflict);
    };
    let mut merged = remote.clone();
    for key in base
        .keys()
        .chain(local.keys())
        .collect::<std::collections::BTreeSet<_>>()
    {
        let before = base.get(key);
        let desired = local.get(key);
        let current = remote.get(key);
        if desired == before {
            continue;
        }
        if current == before || current == desired {
            if let Some(desired) = desired {
                merged.insert(key.clone(), desired.clone());
            } else {
                merged.remove(key);
            }
        } else if key == "profile_covers"
            && before.is_none()
            && let (Some(desired), Some(current)) = (desired, current)
        {
            // Both devices started on a document from before cover switches.
            merged.insert(
                key.clone(),
                merge(&serde_json::json!({}), desired, current)?,
            );
        } else if let (Some(before), Some(desired), Some(current)) = (before, desired, current) {
            merged.insert(key.clone(), merge(before, desired, current)?);
        } else {
            return Err(Error::Conflict);
        }
    }
    Ok(serde_json::Value::Object(merged))
}
