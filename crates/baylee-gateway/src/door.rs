//! The door of a table that waits for players, the same for a room and for a
//! draft: open, or behind a password. An invite of the caller to that table
//! stands in for the password.

use crate::{ErrorBody, Json, StatusCode, auth, err};
use std::time::Duration;

/// The longest password of a table, in bytes.
const LONGEST: usize = 128;

/// What is kept of a password its host chose; `None` leaves the table open.
/// Only the hash: people use a password more than once.
pub(crate) fn lock(password: &str) -> Result<Option<String>, (StatusCode, Json<ErrorBody>)> {
    if password.len() > LONGEST {
        return Err(err(
            StatusCode::BAD_REQUEST,
            "a password has at most 128 bytes",
        ));
    }
    Ok((!password.is_empty()).then(|| auth::token_hash(password)))
}

/// Wrong passwords of the last five minutes. An account may try a table eight
/// times. Seven friends behind one connection who each mistype four times stay
/// within what an address has at all tables together, and three such houses
/// within what a table takes from everybody. A table past that still opens to
/// an invite.
pub(crate) struct Tries {
    account: auth::RateLimiter,
    address: auth::RateLimiter,
    table: auth::RateLimiter,
}

const PER_ACCOUNT: usize = 8;
const PER_ADDRESS: usize = 32;
const PER_TABLE: usize = 96;

impl Default for Tries {
    fn default() -> Self {
        let within = |tries| auth::RateLimiter::new(Duration::from_mins(5), tries);
        Self {
            account: within(PER_ACCOUNT),
            address: within(PER_ADDRESS),
            table: within(PER_TABLE),
        }
    }
}

/// Whether this account may sit down at `table`, from its address, which is
/// `None` on this machine. A wrong and a missing password are answered alike.
/// The tries are asked for before the password is: spent is spent, or guessing
/// would go on and only the answer change.
pub(crate) fn pass(
    tries: &Tries,
    table: &str,
    (account, address): (&str, Option<&str>),
    lock: Option<&str>,
    given: Option<&str>,
    invited: bool,
) -> Result<(), (StatusCode, Json<ErrorBody>)> {
    let Some(want) = lock.filter(|_| !invited) else {
        return Ok(());
    };
    let account = format!("{account}:{table}");
    let counts = [
        Some((&tries.account, &*account)),
        address.map(|address| (&tries.address, address)),
        Some((&tries.table, table)),
    ];
    let counts = counts.into_iter().flatten();
    if counts.clone().any(|(count, key)| count.spent(key)) {
        return Err(err(StatusCode::TOO_MANY_REQUESTS, "too many attempts"));
    }
    let given = given.unwrap_or_default();
    if given.len() > LONGEST || !auth::ct_eq(&auth::token_hash(given), want) {
        for (count, key) in counts {
            count.allow(key);
        }
        return Err(err(StatusCode::FORBIDDEN, "wrong password"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WRONG: Result<(), StatusCode> = Err(StatusCode::FORBIDDEN);
    const LATE: Result<(), StatusCode> = Err(StatusCode::TOO_MANY_REQUESTS);

    fn locked(password: &str) -> Option<String> {
        lock(password).unwrap_or_else(|(_, body)| panic!("{}", body.error))
    }

    fn knock(
        tries: &Tries,
        table: &str,
        who: (&str, Option<&str>),
        given: Option<&str>,
        invited: bool,
    ) -> Result<(), StatusCode> {
        let lock = locked("swordfish");
        pass(tries, table, who, lock.as_deref(), given, invited).map_err(|(status, _)| status)
    }

    #[test]
    fn a_locked_table_opens_to_its_password_or_an_invite_and_an_account_has_eight_tries() {
        let tries = Tries::default();
        let word = Some("swordfish");
        assert_eq!(locked(""), None);
        assert!(pass(&tries, "open", ("eve", None), None, None, false).is_ok());
        assert_eq!(knock(&tries, "a", ("ada", None), word, false), Ok(()));
        assert_eq!(knock(&tries, "a", ("bo", None), None, true), Ok(()));
        let hash = locked("swordfish");
        for at in 0..PER_ACCOUNT {
            let given = [None, Some(""), Some("Swordfish"), hash.as_deref()][at % 4];
            assert_eq!(knock(&tries, "a", ("eve", None), given, false), WRONG);
        }
        // The right one comes too late, here and for nobody else.
        assert_eq!(knock(&tries, "a", ("eve", None), word, false), LATE);
        assert_eq!(knock(&tries, "a", ("eve", None), None, true), Ok(()));
        assert_eq!(knock(&tries, "b", ("eve", None), word, false), Ok(()));
        assert_eq!(knock(&tries, "a", ("ada", None), word, false), Ok(()));
    }

    #[test]
    fn a_password_has_at_most_128_bytes() {
        let tries = Tries::default();
        let (longest, longer) = ("é".repeat(64), "x".repeat(129));
        let status = lock(&longer).map_err(|(status, _)| status);
        assert_eq!(status, Err(StatusCode::BAD_REQUEST));
        let try_with = |word: &str| {
            let want = Some(auth::token_hash(word));
            pass(
                &tries,
                "a",
                ("ada", None),
                want.as_deref(),
                Some(word),
                false,
            )
            .is_ok()
        };
        assert!(locked(&longest).is_some() && try_with(&longest));
        assert!(!try_with(&longer), "not even the one a table was kept with");
    }

    #[test]
    fn an_address_and_a_table_have_their_own_count_that_friends_who_mistype_stay_within() {
        let tries = Tries::default();
        let word = Some("swordfish");
        let wrong = |table: &str, home: &str, each: usize, friends: std::ops::Range<usize>| {
            for friend in friends {
                let who = format!("{home}-{friend}");
                for _ in 0..each {
                    assert_eq!(knock(&tries, table, (&who, Some(home)), None, false), WRONG);
                }
            }
        };
        // Seven friends in one house, four slips each, and all get in.
        wrong("party", "house", 4, 0..7);
        for friend in 0..7 {
            let who = format!("house-{friend}");
            assert_eq!(
                knock(&tries, "party", (&who, Some("house")), word, false),
                Ok(())
            );
        }
        // The address counts over all tables, whoever asks.
        wrong("other", "house", 4, 7..8);
        assert_eq!(
            knock(&tries, "third", ("new", Some("house")), word, false),
            LATE
        );
        assert_eq!(
            knock(&tries, "third", ("new", Some("street")), word, false),
            Ok(())
        );
        // The table counts over all addresses, and still opens to an invite.
        for home in 0..3 {
            let home = format!("home-{home}");
            wrong("busy", &home, 8, 0..4);
        }
        assert_eq!(
            knock(&tries, "busy", ("far", Some("away")), word, false),
            LATE
        );
        assert_eq!(
            knock(&tries, "busy", ("far", Some("away")), None, true),
            Ok(())
        );
    }
}
