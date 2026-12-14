//! The realm and its workers authenticate only on their own upgrade routes.
//! Derive the digests at startup. No bearer, session key or local account ID
//! is sent through the relay or included in a diagnostic.

use crate::{HeaderMap, bearer_token, sessions::Live};
use baylee_world_protocol::owner;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use uuid::Uuid;
use zeroize::Zeroizing;

#[derive(Clone, Copy)]
pub(super) enum Role {
    Realm,
    Worker,
}

pub(super) struct Access {
    realm: [u8; 32],
    worker: [u8; 32],
}

fn credential(key: &str) -> Result<Option<Zeroizing<String>>, &'static str> {
    match std::env::var(key) {
        Ok(value) => Ok(Some(Zeroizing::new(value))),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err("invalid world credential encoding"),
    }
}

impl Access {
    pub(super) fn from_env() -> Result<Option<Self>, &'static str> {
        let realm = credential("BAYLEE_REALM_TOKEN")?;
        let worker = credential("BAYLEE_WORLD_TOKEN")?;
        let result = Self::pair(
            realm.as_ref().map(|value| value.as_str()),
            worker.as_ref().map(|value| value.as_str()),
        )?;
        if let Some(keys) = &result {
            for other in [
                "BAYLEE_AGENT_TOKEN",
                "BAYLEE_ADMIN_TOKEN",
                "BAYLEE_FEEDBACK_TOKEN",
                "BAYLEE_FEEDBACK_KEY",
                "BAYLEE_DIRECT_REPORT_KEY",
                "BAYLEE_SEATHOST_TOKEN",
                "BAYLEE_TRAINING_KEY",
                "BAYLEE_TOWER_HOST_TOKEN",
            ] {
                if let Some(value) = credential(other)?
                    && keys.collides(&value)
                {
                    return Err("world credentials must differ from other gateway secrets");
                }
            }
        }
        Ok(result)
    }

    fn pair(realm: Option<&str>, worker: Option<&str>) -> Result<Option<Self>, &'static str> {
        let (realm, worker) = match (realm, worker) {
            (None, None) => return Ok(None),
            (Some(realm), Some(worker)) => (realm, worker),
            _ => return Err("configure BAYLEE_REALM_TOKEN and BAYLEE_WORLD_TOKEN together"),
        };
        if ![realm, worker]
            .iter()
            .all(|key| (32..=512).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic()))
        {
            return Err("world credentials must each have 32–512 printable non-space ASCII bytes");
        }
        if realm == worker {
            return Err("BAYLEE_REALM_TOKEN and BAYLEE_WORLD_TOKEN must differ");
        }
        Ok(Some(Self {
            realm: Sha256::digest(realm).into(),
            worker: Sha256::digest(worker).into(),
        }))
    }

    fn collides(&self, value: &str) -> bool {
        let digest: [u8; 32] = Sha256::digest(value).into();
        self.realm == digest || self.worker == digest
    }

    pub(super) fn accepts(&self, headers: &HeaderMap, role: Role) -> bool {
        let Some(token) = bearer_token(headers) else {
            return false;
        };
        if headers.get_all("authorization").iter().count() != 1 {
            return false;
        }
        let expected = match role {
            Role::Realm => self.realm,
            Role::Worker => self.worker,
        };
        expected.ct_eq(&Sha256::digest(token)[..]).into()
    }
}

/// A Central account keeps its realm character across token rotations and
/// gateway-local account mappings. Local accounts belong to a disjoint space.
pub(super) fn owner(live: &Live) -> Option<String> {
    if let Some(signed) = live.signed() {
        Some(owner::central(Uuid::from_bytes(signed.central)))
    } else {
        Uuid::parse_str(live.account()).ok().map(owner::local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn disabled_or_two_independent_roles_never_a_partial_configuration() {
        let a = "a".repeat(32);
        let b = "b".repeat(512);
        assert!(Access::pair(None, None).unwrap().is_none());
        assert!(Access::pair(Some(&a), None).is_err());
        assert!(Access::pair(None, Some(&b)).is_err());
        for malformed in [
            a.clone(),
            "x".repeat(31),
            "y".repeat(513),
            format!("{a} "),
            format!("{b}\n"),
            format!("{a}ü"),
        ] {
            assert!(Access::pair(Some(&a), Some(&malformed)).is_err());
        }
        let keys = Access::pair(Some(&a), Some(&b)).unwrap().unwrap();
        assert!(keys.collides(&a));
        assert!(keys.collides(&b));
        assert!(!keys.collides("other"));
        let mut headers = HeaderMap::new();
        assert!(!keys.accepts(&headers, Role::Realm));
        headers.insert(
            "authorization",
            HeaderValue::from_str(&format!("Bearer {a}")).unwrap(),
        );
        assert!(keys.accepts(&headers, Role::Realm));
        assert!(!keys.accepts(&headers, Role::Worker));
        headers.append(
            "authorization",
            HeaderValue::from_str(&format!("Bearer {b}")).unwrap(),
        );
        assert!(!keys.accepts(&headers, Role::Realm));
        headers.insert(
            "authorization",
            HeaderValue::from_str(&format!("Bearer {b}")).unwrap(),
        );
        assert!(keys.accepts(&headers, Role::Worker));
        assert!(!keys.accepts(&headers, Role::Realm));
    }
}
