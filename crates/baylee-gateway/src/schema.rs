//! `baylee-gateway schema`: every migration this build brings, as JSON, and
//! for each the oldest release that still works on a database holding it.
//!
//! The supervisor asks a new release before it installs it: one that leaves
//! no way back is not installed by itself (`baylee_companions::wire::Schema`).
//! It opens no database and reads no setting.

use baylee_companions::wire::{Migration, Schema};

/// The last migration of 0.5.4. That release refuses a database holding any
/// migration it does not know, whatever the migration does, so nothing after
/// it is readable by anything older than [`FIRST_ASKED`], and nobody was asked
/// about the ones up to it.
#[cfg(test)]
const BEFORE_ANYBODY_WAS_ASKED: &str = "m20261226_000045_tallies";

/// The first release that starts on a later schema when its supervisor says it
/// may.
#[cfg(test)]
const FIRST_ASKED: &str = "0.6.0-beta.o1";

/// Whether an older release works on a database holding this migration.
#[derive(Clone, Copy)]
enum Old {
    /// The oldest one that does, `0.6.0-beta.o1` or later. As the release is
    /// called in full: `0.6.0` alone would be newer than its beta, and bar it.
    From(&'static str),
    /// None does: it takes something away or gives it another meaning. Such a
    /// release is not installed by itself, only after an administrator's yes.
    #[expect(dead_code, reason = "no migration is one yet")]
    None,
}

/// Every migration after [`BEFORE_ANYBODY_WAS_ASKED`], by whoever wrote it.
///
/// The older release goes on as if the migration were not there: it must find
/// every table and column it reads with the meaning it knows, and every row
/// it writes must be accepted. A new table, a new column that may be `NULL`
/// or has a default, and a new index are readable by the release before; a
/// dropped or renamed column, a tighter check, or a moved meaning are not.
const ASKED: &[(&str, Old)] = &[
    // A column that may be `NULL`.
    (
        "m20261227_000046_ranked_opening",
        Old::From("0.6.0-beta.o1"),
    ),
    // A new table.
    (
        "m20261229_000047_central_unlinked",
        Old::From("0.6.0-beta.o1"),
    ),
    // New tables.
    (
        "m20261229_000048_administration_desk",
        Old::From("0.6.0-beta.o1"),
    ),
    (
        "m20261230_000049_player_replays",
        Old::From("0.6.0-beta.o1"),
    ),
    // New tables and columns that may be NULL or have defaults.
    ("m20270101_000050_answers", Old::From("0.6.0-beta.o1")),
    ("m20270101_000051_play", Old::From("0.6.0-beta.o1")),
    ("m20270101_000052_audit_states", Old::From("0.6.0-beta.o1")),
    ("m20270101_000053_range", Old::From("0.6.0-beta.o1")),
    ("m20270101_000054_friend_watch", Old::From("0.6.0-beta.o1")),
    ("m20270101_000055_replay_links", Old::From("0.6.0-beta.o1")),
    // A new table.
    ("m20270102_000056_wanted_cards", Old::From("0.6.0-beta.o1")),
];

fn schema() -> Schema {
    Schema {
        migrations: baylee_db::migration::names()
            .into_iter()
            .map(|name| Migration {
                readable_by: ASKED
                    .iter()
                    .find(|(asked, _)| *asked == name)
                    .and_then(|(_, old)| match old {
                        Old::From(version) => Some((*version).to_owned()),
                        Old::None => None,
                    }),
                name,
            })
            .collect(),
    }
}

/// Prints it on one line.
pub(crate) fn print() {
    println!(
        "{}",
        serde_json::to_string(&schema()).expect("strings serialize")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A migration nobody thought about would stop every gateway from
    /// updating by itself, or, worse, let one go back to a release that
    /// cannot read the database.
    #[test]
    fn whoever_writes_a_migration_says_who_can_still_read_it() {
        let names = baylee_db::migration::names();
        let last = names
            .iter()
            .position(|name| name == BEFORE_ANYBODY_WAS_ASKED)
            .expect("the last migration of 0.5.4");
        let new: Vec<&str> = names[last + 1..].iter().map(String::as_str).collect();
        let asked: Vec<&str> = ASKED.iter().map(|(name, _)| *name).collect();
        assert_eq!(new, asked, "say it in ASKED, in the same order");
        let first = semver::Version::parse(FIRST_ASKED).expect("a version");
        let beta = !semver::Version::parse(env!("CARGO_PKG_VERSION"))
            .expect("this version")
            .pre
            .is_empty();
        for (name, old) in ASKED {
            if let Old::From(version) = old {
                let version = semver::Version::parse(version).expect("a version");
                assert!(version >= first, "{name}: 0.5.4 reads no later migration");
                assert!(
                    !beta || !version.pre.is_empty(),
                    "{name}: {version} is newer than its own beta, which it would bar"
                );
            }
        }
    }
}
