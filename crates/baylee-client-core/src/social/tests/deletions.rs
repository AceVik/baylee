//! A table's chat the player deleted stays deleted on every copy of the
//! account's history: the one the account keeps, the other device's, and an
//! older one of this device. A chat that is only missing somewhere was not
//! deleted.

use baylee_protocol::social::Conv;
use baylee_seal::{RestKind, at_rest_open};

use super::fakegw::{Client, Gateway};
use super::tables::{DAY, START, alice, game, older, sit, sit_and_say, tab};
use crate::social::disk::{self, HISTORY_DIR, STATE_FILE, TABLES_FILE};
use crate::social::{ChatDisk as _, Effect, Intent, MemoryDisk, Social, vault};

/// What of this device's folder an archive carries.
pub(super) fn archive(who: &Client) -> MemoryDisk {
    let mut copy = who.disk.clone();
    copy.remove(TABLES_FILE).unwrap();
    copy
}

/// A desktop start: the account's copy `remote` first, then what the folder
/// on this device holds. Says what the folder changed.
pub(super) fn unlock(
    gw: &mut Gateway,
    who: &mut Client,
    remote: &MemoryDisk,
    folder: &MemoryDisk,
) -> Vec<Effect> {
    who.disk = remote.clone();
    who.restart(gw);
    let keys = vault::decode_secrets(who.secrets.as_deref().unwrap()).unwrap();
    let mut changed = Vec::new();
    for copy in [remote, folder] {
        changed = who
            .social
            .restore_archive(&keys, copy, &who.disk.clone(), who.now, &mut who.rng)
            .expect("authentic");
        for effect in &changed {
            disk::apply(effect, &mut who.disk).unwrap().unwrap();
        }
    }
    who.restore(gw);
    assert!(Social::validate_archive_files(&keys, &archive(who)).is_ok());
    changed
}

pub(super) fn state(who: &Client) -> serde_json::Value {
    let keys = vault::decode_secrets(who.secrets.as_deref().unwrap()).unwrap();
    let sealed = who.disk.read(STATE_FILE).unwrap();
    let plain = at_rest_open(keys.vault_key(), RestKind::State, STATE_FILE, &sealed).unwrap();
    serde_json::from_slice(&plain).unwrap()
}

/// Three tables on both devices of one account, `game(2)` deleted on the
/// first: that device, its folder and the other's.
fn deleted_on_the_first() -> (Gateway, Client, MemoryDisk, MemoryDisk) {
    let (mut gw, mut alice) = alice(30);
    for n in 1..=3 {
        sit_and_say(&mut gw, &mut alice, &game(n), "hi");
    }
    alice.social.on_table(None);
    let other = archive(&alice);
    alice.now += 60_000;
    alice.act(&mut gw, Intent::ForgetTables(Some(game(2))));
    let first = archive(&alice);
    (gw, alice, first, other)
}

#[test]
fn a_chat_deleted_on_one_device_does_not_come_back_from_the_other() {
    let (mut gw, mut alice, first, other) = deleted_on_the_first();
    // The other device starts after the first one's upload.
    unlock(&mut gw, &mut alice, &first, &other);
    assert_eq!(older(&alice), [game(3), game(1)]);
    assert_eq!(alice.disk.list(HISTORY_DIR).len(), 2);

    // And hands on that it is deleted, not merely missing.
    let second = archive(&alice);
    unlock(&mut gw, &mut alice, &second, &other);
    assert_eq!(older(&alice), [game(3), game(1)]);

    // Nothing is left to do then.
    let again = unlock(&mut gw, &mut alice, &second, &second);
    assert!(again.is_empty(), "{again:?}");
}

#[test]
fn a_deletion_that_was_not_uploaded_holds_at_the_next_start() {
    let (mut gw, mut alice, first, other) = deleted_on_the_first();
    // The account still has the chat, whether the upload failed or the
    // other device wrote over it.
    unlock(&mut gw, &mut alice, &other, &first);
    assert_eq!(older(&alice), [game(3), game(1)]);
    assert_eq!(alice.disk.list(HISTORY_DIR).len(), 2);
    let gone = Conv::Table { game: game(2) };
    assert!(alice.social.conversation(&gone).is_none());
    assert!(!state(&alice)["convs"].to_string().contains(&game(2)));
}

#[test]
fn what_is_said_at_a_table_after_its_chat_was_deleted_is_kept() {
    let (mut gw, mut alice, _, other) = deleted_on_the_first();
    alice.now += 60_000;
    sit(&mut gw, &mut alice, &game(2));
    gw.clock = alice.now;
    alice.say(&mut gw, "/t back again");
    alice.social.on_table(None);
    let first = archive(&alice);
    for (remote, folder) in [(&first, &other), (&other, &first)] {
        unlock(&mut gw, &mut alice, remote, folder);
        assert_eq!(older(&alice).len(), 3);
        let read = alice.social.table_lines(&game(2), 100, "");
        let said: Vec<_> = read.iter().map(|(_, l)| &*l.body().unwrap().text).collect();
        assert_eq!(said, ["back again"]);
    }
}

/// The gateway may still hold a line said before the deletion, for a device
/// that was off meanwhile.
#[test]
fn a_line_from_before_the_deletion_that_arrives_late_is_not_kept() {
    let (mut gw, mut alice) = alice(30);
    let mut bob = Client::new(&mut gw, "0012", "Bob#0012", 5);
    bob.now = START;
    sit_and_say(&mut gw, &mut alice, &game(1), "hi");
    sit(&mut gw, &mut bob, &game(1));
    bob.say(&mut gw, "/t late");
    alice.social.on_table(None);
    alice.now += 60_000;
    alice.act(&mut gw, Intent::ForgetTables(Some(game(1))));
    alice.deliver(&mut gw);
    assert_eq!(older(&alice), [""; 0]);
    assert!(alice.disk.list(HISTORY_DIR).is_empty());
}

#[test]
fn delete_all_deletes_what_the_list_showed() {
    let (mut gw, mut alice, _, _) = deleted_on_the_first();
    let first = archive(&alice);
    // Another device has one more table that never got here.
    sit_and_say(&mut gw, &mut alice, &game(9), "elsewhere");
    alice.social.on_table(None);
    let other = archive(&alice);
    unlock(&mut gw, &mut alice, &first, &first);
    assert_eq!(older(&alice).len(), 2);
    alice.act(&mut gw, Intent::ForgetTables(None));
    let emptied = archive(&alice);
    unlock(&mut gw, &mut alice, &emptied, &other);
    assert_eq!(older(&alice), [game(9)], "nobody was asked about this one");
}

#[test]
fn a_deletion_is_remembered_for_as_long_as_a_history_can_be() {
    let (mut gw, mut alice, first, other) = deleted_on_the_first();
    assert!(state(&alice)["forgotten"].to_string().contains(&game(2)));
    alice.prefs.history_days = 365;
    alice.now = START + 364 * DAY;
    unlock(&mut gw, &mut alice, &first, &other);
    assert_eq!(older(&alice), [game(3), game(1)]);

    alice.now = START + 367 * DAY;
    unlock(&mut gw, &mut alice, &first, &other);
    assert_eq!(older(&alice), [""; 0], "all of it is past its days");
    sit_and_say(&mut gw, &mut alice, &game(367 * 24 * 60), "a year on");
    assert!(state(&alice).get("forgotten").is_none());
}

/// A client from before the deletions reads the state all the same.
#[test]
fn a_state_without_deletions_looks_as_it_always_did() {
    let (mut gw, mut alice) = alice(30);
    sit_and_say(&mut gw, &mut alice, &game(1), "hi");
    assert_eq!(tab(&alice), ["hi"]);
    assert!(state(&alice).get("forgotten").is_none());
}
