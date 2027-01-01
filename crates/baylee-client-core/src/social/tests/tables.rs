//! The tables' chats: the table tab shows the current table alone, those
//! before it are read by table, with who sat there, for the days the player
//! chose, and go when the player says so. What is written down of a table stays on this
//! device.

use baylee_protocol::social::{Conv, Down};
use baylee_seal::DeviceSecrets;

use super::fakegw::{Client, Gateway};
use crate::social::disk::{HISTORY_DIR, STATE_FILE, TABLES_FILE, UNOPENED_FILE};
use crate::social::{
    ChatDisk as _, ChatPrefs, ChatTab, Effect, Intent, LineState, RosterSeat, Social, TabFilter,
    TableContext, vault,
};

const ALICE: &str = "af03";
const BOB: &str = "0012";
pub(super) const DAY: u64 = 86_400_000;
/// 01.12.2026.
pub(super) const START: u64 = 1_796_083_200_000;

/// The id of the `n`th game, a minute after the one before it.
pub(super) fn game(n: u64) -> String {
    let ms = format!("{:012x}", START + n * 60_000);
    format!("{}-{}-7000-8000-{n:012x}", &ms[..8], &ms[8..])
}

fn table(game: &str, others: &[&str]) -> TableContext {
    let seat = |seat, handle: &str| RosterSeat {
        seat,
        handle: handle.into(),
        team: None,
        guest: false,
    };
    let mut roster = vec![seat(0, "Alice#af03")];
    roster.extend(others.iter().zip(1..).map(|(handle, n)| seat(n, handle)));
    TableContext {
        game: game.into(),
        playing: true,
        roster,
        me_seat: Some(0),
        my_team: None,
        watching: false,
        format: Some("commander".into()),
    }
}

/// Alice alone with her disk read, keeping `history_days` of history.
pub(super) fn alice(history_days: u16) -> (Gateway, Client) {
    let mut gw = Gateway::default();
    // Nothing is sealed for a table whose other chair has no device.
    let _bob = Client::new(&mut gw, BOB, "Bob#0012", 3);
    let prefs = ChatPrefs {
        history_days,
        ..ChatPrefs::default()
    };
    let mut alice = Client::with_prefs(&mut gw, ALICE, "Alice#af03", 1, prefs);
    alice.now = START;
    alice.social.restore_tables(&alice.disk.clone());
    (gw, alice)
}

/// `who` sits at `game` with Alice and Bob, and the gateway says so.
pub(super) fn sit(gw: &mut Gateway, who: &mut Client, game: &str) {
    let conv = format!("tbl:{game}");
    gw.tables
        .insert(conv.clone(), vec![ALICE.into(), BOB.into()]);
    let effects = who.social.on_table(Some(table(game, &["Bob#0012"])));
    who.run(gw, effects);
    let members = vec![gw.person_of(ALICE), gw.person_of(BOB)];
    who.feed(gw, Down::Members { conv, members });
}

/// Alice sits at `game` with Bob and writes `text` there.
pub(super) fn sit_and_say(gw: &mut Gateway, alice: &mut Client, game: &str, text: &str) {
    sit(gw, alice, game);
    gw.clock = gw.clock.max(alice.now);
    alice.say(gw, &format!("/t {text}"));
    // Her own copy arrives as well, and a start does not get it again.
    let own = alice.social.device_id().to_string();
    gw.slots.remove(&own);
    let conv = Conv::Table { game: game.into() };
    let lines = &alice.social.conversation(&conv).expect("a chat").lines;
    let sent: Vec<_> = lines
        .iter()
        .map(|l| (&*l.body().unwrap().text, l.state))
        .collect();
    assert_eq!(sent, [(text, LineState::Final)]);
}

pub(super) fn tab(alice: &Client) -> Vec<String> {
    alice
        .social
        .lines_where(&TabFilter::standard(ChatTab::Table), 100)
        .into_iter()
        .filter_map(|(_, l)| l.body().map(|b| b.text.clone()))
        .collect()
}

pub(super) fn older(alice: &Client) -> Vec<String> {
    alice
        .social
        .older_tables()
        .into_iter()
        .map(|t| t.game)
        .collect()
}

fn reopen(gw: &mut Gateway, alice: &mut Client) {
    alice.restart(gw);
    alice.restore(gw);
    alice.social.restore_tables(&alice.disk.clone());
}

#[test]
fn friend_watch_notices_are_quiet_and_scoped_to_the_current_game() {
    use crate::notices::{Kind, Level};
    let (mut gw, mut alice) = alice(7);
    gw.befriend(ALICE, BOB);
    let snapshot = gw.snapshot(ALICE);
    alice.feed(&mut gw, Down::Snapshot(snapshot));
    sit(&mut gw, &mut alice, &game(1));
    let arrival = |n| Down::Watching {
        game: game(n),
        tag: BOB.into(),
    };
    alice.seen.clear();
    alice.feed(&mut gw, arrival(2));
    assert!(alice.seen.is_empty());
    let notices = alice.social.prefs().clone();
    let mut off = notices.clone();
    off.notices.set(Kind::MyTable, Level::Off);
    alice.act(&mut gw, Intent::SetPrefs(off));
    alice.seen.clear();
    alice.feed(&mut gw, arrival(1));
    assert!(alice.seen.is_empty());
    alice.act(&mut gw, Intent::SetPrefs(notices));
    alice.seen.clear();
    alice.feed(&mut gw, arrival(1));
    assert!(matches!(alice.seen.as_slice(), [Effect::Toast(_)]));
    alice.seen.clear();
    alice.feed(&mut gw, arrival(1));
    assert!(alice.seen.is_empty(), "a reconnect is not a second arrival");
}

#[test]
fn friend_watch_rematch_belongs_to_the_game_being_watched() {
    let (mut gw, mut alice) = alice(7);
    let mut at = table(&game(1), &[]);
    at.watching = true;
    at.me_seat = None;
    let _ = alice.social.on_table(Some(at));
    let offer = |n| Down::WatchOffer {
        game: game(2),
        name: "Friday".into(),
        seats: 2,
        previous: Some(game(n)),
    };
    alice.feed(&mut gw, offer(3));
    assert_eq!(alice.social.watch_rematch(), None);
    alice.feed(&mut gw, offer(1));
    assert_eq!(alice.social.watch_rematch(), Some(game(2).as_str()));
    let _ = alice.social.on_table(None);
    assert_eq!(alice.social.watch_rematch(), None);
}

#[test]
fn a_new_table_starts_with_an_empty_table_tab_and_the_last_one_is_read_by_table() {
    let (mut gw, mut alice) = alice(30);
    sit_and_say(&mut gw, &mut alice, &game(1), "first");
    assert_eq!(tab(&alice), ["first"]);
    assert_eq!(
        older(&alice),
        [""; 0],
        "the current table is not an old one"
    );

    alice
        .social
        .on_table(Some(table(&game(2), &["Carol#0c11"])));
    assert_eq!(tab(&alice), [""; 0]);
    assert_eq!(older(&alice), [game(1)]);

    let first = &alice.social.older_tables()[0];
    assert_eq!(first.people, ["Bob#0012"]);
    assert_eq!(first.format.as_deref(), Some("commander"));
    assert_eq!((first.at, first.messages), (START + 60_000, 1));
    let read: Vec<_> = alice.social.table_lines(&game(1), 100, "");
    assert_eq!(read.len(), 1);
    assert!(
        alice
            .social
            .table_lines(&game(1), 100, "nowhere")
            .is_empty()
    );

    // Left for the lobby, the tab shows no table either.
    alice.social.on_table(None);
    assert_eq!(tab(&alice), [""; 0]);
}

#[test]
fn an_older_tables_unread_line_counts_nowhere() {
    let (mut gw, mut alice) = alice(30);
    let mut bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    bob.now = START;
    sit_and_say(&mut gw, &mut alice, &game(1), "hello");
    sit(&mut gw, &mut bob, &game(1));
    bob.say(&mut gw, "/t good game");
    alice.deliver(&mut gw);
    let all = TabFilter::standard(ChatTab::All);
    assert_eq!(alice.social.unread_where(&all).0, 1, "at the table it does");
    alice.social.on_table(None);
    assert_eq!(alice.social.unread_where(&all).0, 0);
    assert_eq!(alice.social.older_tables()[0].messages, 2, "it is kept");
}

/// Only the days the player chose take a chat away, however many there are.
#[test]
fn every_table_of_the_chosen_days_is_kept_however_many_they_are() {
    let (mut gw, mut alice) = alice(365);
    for n in 1..=60 {
        sit_and_say(&mut gw, &mut alice, &game(n), "hi");
    }
    alice.social.on_table(None);
    assert_eq!(older(&alice).len(), 60, "none goes while playing");
    alice.now = START + 300 * DAY;
    reopen(&mut gw, &mut alice);
    let left = older(&alice);
    assert_eq!(left.len(), 60, "nor at the next start");
    assert_eq!((&left[0], &left[59]), (&game(60), &game(1)), "newest first");
    assert_eq!(alice.disk.list(HISTORY_DIR).len(), 60);
    // The next start finds nothing more to do.
    reopen(&mut gw, &mut alice);
    let again = alice.social.restore(&alice.disk, alice.now, &mut alice.rng);
    assert!(again.is_empty(), "{again:?}");
}

#[test]
fn tables_past_the_history_length_leave_the_list_and_the_index() {
    let (mut gw, mut alice) = alice(7);
    sit_and_say(&mut gw, &mut alice, &game(1), "long ago");
    alice.social.on_table(None);
    reopen(&mut gw, &mut alice);
    assert_eq!(older(&alice), [game(1)]);

    alice.now = START + 9 * DAY;
    reopen(&mut gw, &mut alice);
    assert_eq!(older(&alice), [""; 0]);
    let id = Conv::Table { game: game(1) };
    assert!(alice.social.conversation(&id).is_none());
    assert!(alice.disk.list(HISTORY_DIR).is_empty());
    // And not found again by the start after, the game long over.
    gw.tables.clear();
    alice.restart(&mut gw);
    assert!(alice.social.conversation(&id).is_none());
}

/// The file says who sat there, not what was said: a second line at the same
/// table has nothing to write.
#[test]
fn a_tables_note_is_written_once_and_not_with_every_line() {
    let (mut gw, mut alice) = alice(30);
    let notes = |alice: &Client| {
        let written = |e: &&Effect| matches!(e, Effect::SaveTables(_));
        alice.log.iter().filter(written).count()
    };
    sit_and_say(&mut gw, &mut alice, &game(1), "one");
    assert_eq!(notes(&alice), 1);
    alice.say(&mut gw, "/t two");
    alice.say(&mut gw, "/t three");
    assert_eq!(notes(&alice), 1);
    sit_and_say(&mut gw, &mut alice, &game(2), "next");
    assert_eq!(notes(&alice), 2);
}

#[test]
fn an_older_table_is_deleted_from_this_device_and_the_current_one_stays() {
    let (mut gw, mut alice) = alice(30);
    for n in 1..=4 {
        sit_and_say(&mut gw, &mut alice, &game(n), "hi");
    }
    alice.act(&mut gw, Intent::ForgetTables(Some(game(2))));
    assert_eq!(older(&alice), [game(3), game(1)]);
    assert_eq!(alice.disk.list(HISTORY_DIR).len(), 3);

    alice.act(&mut gw, Intent::ForgetTables(None));
    assert_eq!(older(&alice), [""; 0]);
    assert_eq!(tab(&alice), ["hi"], "the table being played keeps its chat");
    alice.social.on_table(None);
    reopen(&mut gw, &mut alice);
    assert_eq!(older(&alice), [game(4)]);
}

#[test]
fn who_sat_there_is_read_back_from_this_devices_own_sealed_file() {
    let (mut gw, mut alice) = alice(30);
    // Bob never wrote: only the note knows him.
    sit_and_say(&mut gw, &mut alice, &game(1), "anyone?");
    alice.social.on_table(None);
    let sealed = alice.disk.read(TABLES_FILE).expect("written down");
    assert!(!sealed.windows(3).any(|w| w == b"Bob"), "sealed");

    reopen(&mut gw, &mut alice);
    let first = &alice.social.older_tables()[0];
    assert_eq!(first.people, ["Bob#0012"]);
    assert_eq!(first.format.as_deref(), Some("commander"));

    // Without the file the table is still there, by its date.
    alice.disk.remove(TABLES_FILE).unwrap();
    reopen(&mut gw, &mut alice);
    let first = &alice.social.older_tables()[0];
    assert_eq!((first.at, first.people.len()), (START + 60_000, 0));
}

/// The account's archive refuses every other name, and with it the whole backup. A page
/// has all of its files in one place.
#[test]
fn only_the_index_and_the_logs_go_up_to_the_account() {
    let (mut gw, mut alice) = alice(30);
    sit_and_say(&mut gw, &mut alice, &game(1), "hi");
    alice.disk.write(UNOPENED_FILE, b"sealed").unwrap();
    let device = DeviceSecrets::generate(&mut alice.rng);
    let part = Social::archive_part(&device, alice.disk.clone()).unwrap();
    let mut kept = alice.disk.clone();
    kept.remove(TABLES_FILE).unwrap();
    kept.remove(UNOPENED_FILE).unwrap();
    assert_eq!(kept.list(HISTORY_DIR).len(), 1);
    assert_eq!(part.files, kept.files);
}

#[test]
fn what_is_known_of_a_table_never_reaches_the_copy_an_archive_is_built_from() {
    let (mut gw, mut alice) = alice(7);
    sit_and_say(&mut gw, &mut alice, &game(1), "hi");
    alice.now = START + 5 * DAY;
    sit_and_say(&mut gw, &mut alice, &game(5 * 24 * 60), "hi again");
    let mut copy = alice.disk.clone();
    copy.remove(TABLES_FILE).unwrap();
    // As a start does it: the history restored on the copy, the first table
    // past its days, then the archive read back from it.
    alice.now = START + 9 * DAY;
    alice.restart(&mut gw);
    let effects = alice
        .social
        .restore(&copy.clone(), alice.now, &mut alice.rng);
    assert!(!effects.is_empty(), "the first table goes");
    for effect in effects {
        assert!(!matches!(effect, Effect::SaveTables(_)));
        crate::social::disk::apply(&effect, &mut copy);
    }
    assert_eq!(copy.list(""), [STATE_FILE]);
    let secrets = vault::decode_secrets(alice.secrets.as_deref().unwrap()).unwrap();
    assert!(Social::validate_archive_files(&secrets, &copy).is_ok());
}

/// A line may arrive before the file was read: it is not replaced unread.
#[test]
fn a_line_before_the_tables_were_read_leaves_what_was_written_down() {
    let (mut gw, mut alice) = alice(30);
    sit_and_say(&mut gw, &mut alice, &game(1), "first");
    alice.social.on_table(None);
    alice.restart(&mut gw);
    alice.restore(&mut gw);
    sit_and_say(&mut gw, &mut alice, &game(2), "second");
    alice.social.restore_tables(&alice.disk.clone());
    let first = alice.social.older_tables().remove(0);
    assert_eq!(first.game, game(1));
    assert_eq!(first.people, ["Bob#0012"]);
    assert_eq!(first.format.as_deref(), Some("commander"));
}

#[test]
fn without_a_history_nothing_is_written_down_and_what_was_goes() {
    let (mut gw, mut alice) = alice(0);
    sit_and_say(&mut gw, &mut alice, &game(1), "hi");
    assert!(alice.disk.read(TABLES_FILE).is_none());
    assert!(alice.disk.list(HISTORY_DIR).is_empty());

    let (mut gw, mut alice) = self::alice(30);
    sit_and_say(&mut gw, &mut alice, &game(1), "hi");
    alice.social.on_table(None);
    alice.prefs.history_days = 0;
    let before = alice.disk.read(TABLES_FILE).unwrap().len();
    reopen(&mut gw, &mut alice);
    alice.act(&mut gw, Intent::MarkRead(Conv::Global));
    assert!(alice.disk.list(HISTORY_DIR).is_empty());
    assert!(alice.disk.read(TABLES_FILE).unwrap().len() < before);
}

#[test]
fn a_watched_table_is_no_table_of_the_players() {
    let (_gw, mut alice) = alice(30);
    alice.social.on_table(Some(TableContext {
        watching: true,
        me_seat: None,
        ..table(&game(1), &["Bob#0012"])
    }));
    assert!(!alice.social.is_current(&Conv::Table { game: game(1) }));
    assert_eq!(older(&alice), [""; 0]);
}
