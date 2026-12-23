//! The door of a table that waits for players, the same for a room and for a
//! draft: open, or behind a password. An invite of the caller to that table
//! stands in for the password.

use crate::{ErrorBody, Json, StatusCode, auth, err};

/// What is kept of a password its host chose; `None` leaves the table open.
/// Only the hash: people use a password more than once.
pub(crate) fn lock(password: &str) -> Option<String> {
    (!password.is_empty()).then(|| auth::token_hash(password))
}

/// Whether `account` may sit down at `table`. A wrong and a missing password
/// are answered alike. Tries are counted per account and table, and asked for
/// before the password is: spent is spent, or guessing would go on and only
/// the answer change.
pub(crate) fn pass(
    tries: &auth::RateLimiter,
    (account, table): (&str, &str),
    lock: Option<&str>,
    given: Option<&str>,
    invited: bool,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let Some(want) = lock.filter(|_| !invited) else {
        return Ok(());
    };
    let key = format!("room:{account}:{table}");
    if tries.spent(&key) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    if !auth::ct_eq(&auth::token_hash(given.unwrap_or_default()), want) {
        tries.allow(&key);
        return Err(err(StatusCode::FORBIDDEN, "wrong password"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_locked_table_opens_to_its_password_or_an_invite_and_stops_a_guesser() {
        let tries = auth::RateLimiter::new(std::time::Duration::from_secs(300), 8);
        let lock = lock("swordfish");
        let knock = |who: &str, table: &str, given, invited| {
            pass(&tries, (who, table), lock.as_deref(), given, invited)
                .map_err(|(status, _)| status)
        };
        assert_eq!(super::lock(""), None);
        assert!(pass(&tries, ("eve", "open"), None, None, false).is_ok());
        assert_eq!(knock("ada", "a", Some("swordfish"), false), Ok(()));
        assert_eq!(knock("bo", "a", None, true), Ok(()));
        for at in 0..8 {
            let given = [None, Some(""), Some("Swordfish"), lock.as_deref()][at % 4];
            assert_eq!(knock("eve", "a", given, false), Err(StatusCode::FORBIDDEN));
        }
        // The right one comes too late, here and for nobody else.
        let late = knock("eve", "a", Some("swordfish"), false);
        assert_eq!(late, Err(StatusCode::TOO_MANY_REQUESTS));
        assert_eq!(knock("eve", "b", Some("swordfish"), false), Ok(()));
        assert_eq!(knock("ada", "a", Some("swordfish"), false), Ok(()));
    }
}
