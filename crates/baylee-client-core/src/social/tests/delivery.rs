//! Nothing waits in silence (`docs/client.md` §"Friends and chat"): what an
//! own line says while it waits, that it survives a restart, that a wrong
//! clock and a lost answer do not end it, and that a message that cannot be
//! opened stands there as one.

use baylee_protocol::social::{Conv, Down, FriendEvent, Header, Up, Why};
use baylee_seal::b64::url;
use baylee_seal::testkit::registered;

use super::deletions::{archive, state, unlock};
use super::fakegw::{Client, Device, Gateway};
use crate::social::disk::{self, ChatDisk};
use crate::social::{
    ChatPhrase, ChatPrefs, Delay, Effect, HttpTag, Intent, LineState, RosterSeat, TableContext,
    vault,
};

const ALICE: &str = "af03";
const BOB: &str = "0012";
const DM: &str = "dm:0012:af03";
const TABLE: &str = "tbl:g1";
const MINUTE: u64 = 60_000;

/// A gateway where Alice and Bob are friends.
fn world() -> Gateway {
    let mut gw = Gateway::default();
    for (tag, handle) in [(ALICE, "Alice#af03"), (BOB, "Bob#0012")] {
        gw.handles.insert(tag.into(), handle.into());
    }
    gw.befriend(ALICE, BOB);
    gw
}

fn pair() -> (Gateway, Client, Client) {
    let mut gw = world();
    gw.tables
        .insert(TABLE.into(), vec![ALICE.into(), BOB.into()]);
    let mut alice = Client::new(&mut gw, ALICE, "Alice#af03", 1);
    let bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    alice.social.on_table(Some(room()));
    (gw, alice, bob)
}

fn room() -> TableContext {
    let seat = |seat, handle: &str| RosterSeat {
        seat,
        handle: handle.into(),
        team: None,
        guest: false,
    };
    TableContext {
        game: "g1".into(),
        playing: false,
        roster: vec![seat(0, "Alice#af03"), seat(1, "Bob#0012")],
        me_seat: Some(0),
        my_team: None,
        watching: false,
        format: None,
    }
}

/// Every own line of `conv`: its text, its state and what stands beside it.
fn own(client: &Client, conv: &str) -> Vec<(String, LineState, ChatPhrase)> {
    client
        .message_lines(conv)
        .into_iter()
        .map(|line| {
            let text = line.body().unwrap().text.clone();
            (text, line.state, client.social.line_status(line).0)
        })
        .collect()
}

/// The headers of the sends `client` put on the wire.
fn headers(gw: &Gateway, client: &Client) -> Vec<Header> {
    gw.ups
        .iter()
        .filter(|(device, _)| *device == client.device())
        .filter_map(|(_, up)| match up {
            Up::Send { sealed, .. } => {
                Some(serde_json::from_slice(&url::decode(&sealed.hdr).unwrap()).unwrap())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn what_is_unsent_survives_a_restart_and_goes_once() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.link_down(&mut gw);
    alice.say(&mut gw, "/w Bob written offline");
    alice.say(&mut gw, "/t to the table");
    let offline = (
        "written offline".to_string(),
        LineState::Pending,
        ChatPhrase::ChatOffline,
    );
    assert_eq!(own(&alice, DM), [offline]);
    let before = alice.message_lines(DM)[0].key.clone();

    alice.now += 3 * 24 * 60 * MINUTE;
    alice.restart(&mut gw);
    assert_eq!(alice.message_lines(DM)[0].key, before);
    assert_eq!(
        own(&alice, DM),
        [(
            "written offline".into(),
            LineState::Final,
            ChatPhrase::MessageAccepted
        )]
    );
    assert_eq!(
        own(&alice, TABLE),
        [(
            "to the table".into(),
            LineState::Failed,
            ChatPhrase::SendInterrupted
        )],
        "that table may be over: the player says whether it still goes"
    );
    let line = alice.message_lines(TABLE)[0].key.clone();
    alice.social.on_table(Some(room()));
    alice.act(&mut gw, Intent::Retry { line });
    alice.restart(&mut gw);
    bob.now = alice.now;
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["written offline"]);
    assert_eq!(bob.texts(TABLE), ["to the table"]);
    assert_eq!(headers(&gw, &alice).len(), 2, "neither goes twice");
}

/// The states of the own lines of `conv`.
fn states(client: &Client, conv: &str) -> Vec<LineState> {
    own(client, conv).into_iter().map(|line| line.1).collect()
}

/// A session at Central starts from the account's copy, which another
/// computer or an older client may have written since, or which never heard
/// of a line because Central could not be reached.
#[test]
fn what_waits_in_this_computer_s_folder_alone_is_taken_up_and_goes_once() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.say(&mut gw, "/w Bob before");
    let account = archive(&alice);
    alice.link_down(&mut gw);
    alice.say(&mut gw, "/w Bob written offline");
    let folder = archive(&alice);
    unlock(&mut gw, &mut alice, &account, &folder);
    let later = alice.now + MINUTE;
    alice.tick(&mut gw, later);
    assert_eq!(states(&alice, DM), [LineState::Final; 2]);

    // The folder of a computer that has not heard of it since.
    let account = archive(&alice);
    unlock(&mut gw, &mut alice, &account, &folder);
    alice.tick(&mut gw, later + MINUTE);
    assert_eq!(states(&alice, DM), [LineState::Final; 2]);
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["before", "written offline"]);
    assert_eq!(headers(&gw, &alice).len(), 2, "each went once");
}

#[test]
fn a_line_for_somebody_without_chat_waits_through_every_merge() {
    const CLEO: &str = "dm:0c1e:af03";
    let (mut gw, mut alice, _bob) = pair();
    gw.handles.insert("0c1e".into(), "Cleo#0c1e".into());
    gw.befriend(ALICE, "0c1e");
    alice.restart(&mut gw);
    let account = archive(&alice);
    alice.say(&mut gw, "/w Cleo#0c1e hello");
    let folder = archive(&alice);
    unlock(&mut gw, &mut alice, &account, &folder);
    assert_eq!(states(&alice, CLEO), [LineState::Pending]);
    assert_eq!(state(&alice)["unsent"].as_array().unwrap().len(), 1);

    let mut cleo = Client::new(&mut gw, "0c1e", "Cleo#0c1e", 3);
    let later = alice.now + 60 * MINUTE;
    alice.tick(&mut gw, later);
    cleo.now = alice.now;
    cleo.deliver(&mut gw);
    assert_eq!(cleo.texts(CLEO), ["hello"]);
    assert_eq!(states(&alice, CLEO), [LineState::Final]);
}

/// The account's copy still has it waiting, this computer's knows it sent.
#[test]
fn what_another_copy_knows_as_sent_is_not_sent_again() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.link_down(&mut gw);
    alice.say(&mut gw, "/w Bob once");
    let account = archive(&alice);
    alice.link_up(&mut gw);
    assert_eq!(states(&alice, DM), [LineState::Final]);
    let folder = archive(&alice);
    // Its copy is gone from the inbox, and the one try before the folder is
    // read is put off: only the folder says that it was sent.
    gw.slots.remove(&alice.device());
    gw.refuse_sends.push_back(Why::Rate);
    unlock(&mut gw, &mut alice, &account, &folder);
    assert_eq!(headers(&gw, &alice).len(), 2);
    let later = alice.now + MINUTE;
    alice.tick(&mut gw, later);
    assert_eq!(states(&alice, DM), [LineState::Final]);
    assert_eq!(headers(&gw, &alice).len(), 2, "it left the queue");
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["once"]);
}

#[test]
fn a_removed_line_does_not_come_back_from_an_older_copy() {
    let (mut gw, mut alice, _bob) = pair();
    gw.refuse_sends.push_back(Why::NotMember);
    alice.say(&mut gw, "/w Bob never mind");
    let folder = archive(&alice);
    let line = alice.message_lines(DM)[0].key.clone();
    let before = alice.social.files_lost();
    alice.act(&mut gw, Intent::Forget { line });
    // Its file would go with it.
    assert!(alice.social.files_lost() > before);
    let account = archive(&alice);
    unlock(&mut gw, &mut alice, &account, &folder);
    assert_eq!(own(&alice, DM), []);
}

#[test]
fn a_refused_line_is_kept_until_it_is_sent_again_or_forgotten() {
    let (mut gw, mut alice, _bob) = pair();
    for text in ["/w Bob one", "/w Bob two"] {
        gw.refuse_sends.push_back(Why::NotMember);
        alice.say(&mut gw, text);
    }
    alice.restart(&mut gw);
    alice.tick(&mut gw, 10 * MINUTE);
    let states: Vec<_> = own(&alice, DM).into_iter().map(|line| line.1).collect();
    assert_eq!(states, [LineState::Failed, LineState::Failed]);
    let line = alice.message_lines(DM)[0].key.clone();
    alice.act(&mut gw, Intent::Forget { line });
    alice.restart(&mut gw);
    let texts: Vec<_> = own(&alice, DM).into_iter().map(|line| line.0).collect();
    assert_eq!(texts, ["two"]);
}

#[test]
fn with_the_history_off_nothing_unsent_is_written_down() {
    let mut gw = world();
    let prefs = ChatPrefs {
        history_days: 0,
        ..ChatPrefs::default()
    };
    let mut alice = Client::with_prefs(&mut gw, ALICE, "Alice#af03", 1, prefs);
    let _bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    alice.link_down(&mut gw);
    alice.say(&mut gw, "/w Bob secret");
    alice.restart(&mut gw);
    assert!(alice.message_lines(DM).is_empty());
}

#[test]
fn a_line_that_waited_long_is_dated_anew_under_its_old_id() {
    let (mut gw, mut alice, mut bob) = pair();
    gw.refuse_sends.push_back(Why::Rate);
    alice.say(&mut gw, "/w Bob patience");
    alice.now += 20 * MINUTE;
    let now = alice.now;
    alice.tick(&mut gw, now);
    let sent = headers(&gw, &alice);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].id, sent[1].id);
    assert_eq!((sent[0].ts, sent[1].ts), (1_000, now));
    bob.now = alice.now;
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["patience"]);
}

#[test]
fn a_try_whose_answer_was_lost_is_repeated_as_it_was() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.drop_answers = true;
    alice.say(&mut gw, "/w Bob once");
    alice.drop_answers = false;
    alice.link_down(&mut gw);
    alice.now += MINUTE;
    alice.link_up(&mut gw);
    let sent = headers(&gw, &alice);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].ts, sent[1].ts);
    assert_eq!(own(&alice, DM)[0].1, LineState::Final);
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["once"]);
}

#[test]
fn a_wrong_clock_does_not_keep_a_line_from_going() {
    let (mut gw, mut alice, _bob) = pair();
    let hours = 5 * 60 * MINUTE;
    // The service refuses the header, and says what time it is.
    gw.refuse_sends.push_back(Why::Stale);
    alice.now = hours;
    alice
        .social
        .set_clock_offset(1_000 - i64::try_from(hours).unwrap());
    alice.say(&mut gw, "/w Bob from another time");
    let sent = headers(&gw, &alice);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].ts, 1_000);
    assert_eq!(own(&alice, DM)[0].1, LineState::Final);
    // Without the time it fails after one more try, with that reason.
    gw.refuse_sends.extend([Why::Stale, Why::Stale]);
    alice.say(&mut gw, "/w Bob again");
    let last = own(&alice, DM).pop().unwrap();
    assert_eq!((last.1, last.2), (LineState::Failed, ChatPhrase::SendStale));
    // A few seconds are the answer's own way.
    alice.social.set_clock_offset(20_000);
    alice.say(&mut gw, "/w Bob near");
    let near = headers(&gw, &alice).pop().unwrap();
    assert_eq!(near.ts, hours);
}

#[test]
fn a_service_that_cannot_take_it_now_is_tried_again_ever_later() {
    let (mut gw, mut alice, mut bob) = pair();
    for (delay, phrase) in [
        (Delay::Busy, ChatPhrase::ChatRateRetry),
        (Delay::Unreachable, ChatPhrase::WaitsForServer),
        (Delay::Terms, ChatPhrase::WaitsForTerms),
    ] {
        alice.drop_answers = true;
        alice.say(&mut gw, "/w Bob try");
        alice.drop_answers = false;
        let sends = headers(&gw, &alice).len();
        let req = gw.ups.iter().rev().find_map(|(_, up)| match up {
            Up::Send { req, .. } => Some(*req),
            _ => None,
        });
        let req = req.unwrap();
        let mut waits = Vec::new();
        for _ in 0..9 {
            alice.social.put_off(req, delay, alice.now);
            assert_eq!(own(&alice, DM).pop().unwrap().2, phrase);
            let from = alice.now;
            alice.drop_answers = true;
            while headers(&gw, &alice).len() == sends + waits.len() {
                let next = alice.now + 1_000;
                alice.tick(&mut gw, next);
            }
            alice.drop_answers = false;
            waits.push((alice.now - from) / 1_000);
        }
        assert!(waits.is_sorted() && waits[0] <= 2, "{waits:?}");
        assert_eq!(waits.last(), Some(&60), "{waits:?}");
        alice.link_down(&mut gw);
        alice.link_up(&mut gw);
        assert_eq!(own(&alice, DM).pop().unwrap().1, LineState::Final);
    }
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["try", "try", "try"], "each arrived once");
}

#[test]
fn its_own_copy_in_the_inbox_proves_a_line_was_taken() {
    let (mut gw, mut alice, _bob) = pair();
    alice.drop_answers = true;
    alice.say(&mut gw, "/w Bob echo");
    alice.drop_answers = false;
    assert_eq!(own(&alice, DM)[0].1, LineState::Pending);
    alice.deliver(&mut gw);
    assert_eq!(own(&alice, DM)[0].1, LineState::Final);
    alice.link_down(&mut gw);
    alice.link_up(&mut gw);
    assert_eq!(headers(&gw, &alice).len(), 1);
    let written = |effect: &&Effect| matches!(effect, Effect::AppendHistory { .. });
    assert_eq!(alice.log.iter().filter(written).count(), 1);
}

/// Baylee Central takes one id once, and under another header never: a line
/// that may have been taken is looked for before it is dated anew.
#[test]
fn a_line_perhaps_taken_is_looked_for_in_the_inbox_before_it_is_dated_anew() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.social.use_account_transport();
    alice.say(&mut gw, "/w Bob first");
    let away = |alice: &mut Client, gw: &mut Gateway| {
        alice.link_down(gw);
        alice.now += 11 * MINUTE;
        alice.link_up(gw);
    };

    // Taken, and the answer lost: its copy in the inbox says so.
    alice.drop_answers = true;
    alice.say(&mut gw, "/w Bob taken");
    alice.drop_answers = false;
    assert_eq!(own(&alice, DM)[1].1, LineState::Pending);
    away(&mut alice, &mut gw);
    assert_eq!(own(&alice, DM)[1].1, LineState::Final);
    assert_eq!(
        headers(&gw, &alice).len(),
        2,
        "not sent under another header"
    );

    // Never arrived: once the inbox was read to its end it goes.
    alice.social.composer_mut().typed("/w Bob lost");
    let enter = crate::social::ComposerKey::Enter;
    drop(alice.social.key(enter, alice.now, &mut alice.rng));
    away(&mut alice, &mut gw);
    let waiting = (
        "lost".to_string(),
        LineState::Pending,
        ChatPhrase::ChatOffline,
    );
    assert_eq!(own(&alice, DM)[2], waiting);
    let now = alice.now;
    let effects = alice.social.on_inbox_read(now, &mut alice.rng);
    alice.run(&mut gw, effects);
    assert_eq!(own(&alice, DM)[2].1, LineState::Final);
    assert_eq!(headers(&gw, &alice).len(), 3);
    bob.now = alice.now;
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["first", "taken", "lost"]);
}

#[test]
fn keys_nobody_answered_for_are_asked_for_again() {
    let (mut gw, mut alice, mut bob) = pair();
    // The request goes out, and its connection with it.
    alice.social.composer_mut().typed("/w Bob hello");
    let enter = crate::social::ComposerKey::Enter;
    let (_, lost) = alice.social.key(enter, alice.now, &mut alice.rng);
    let asked = |effects: &[Effect]| {
        let keys = |effect: &&Effect| matches!(effect, Effect::Http { tag: HttpTag::Keys(tags), .. } if tags.contains(&BOB.to_string()));
        effects.iter().filter(keys).count()
    };
    assert_eq!(asked(&lost), 1);
    assert_eq!(own(&alice, DM)[0].2, ChatPhrase::ChatAwaitKeys);
    alice.tick(&mut gw, 30_000);
    assert_eq!(own(&alice, DM)[0].1, LineState::Pending);
    alice.tick(&mut gw, 62_000);
    assert_eq!(own(&alice, DM)[0].1, LineState::Final, "after a minute");
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(DM), ["hello"]);
}

#[test]
fn a_private_conversation_comes_back_with_the_start_unless_it_was_closed() {
    let (mut gw, mut alice, mut bob) = pair();
    let conv: Conv = DM.parse().unwrap();
    bob.say(&mut gw, "/w Alice hi");
    alice.deliver(&mut gw);
    alice.restart(&mut gw);
    alice.restore(&mut gw);
    assert!(alice.conv(DM).unwrap().open);
    alice.act(&mut gw, Intent::CloseConv(conv));
    for _ in 0..2 {
        alice.restart(&mut gw);
        assert!(!alice.conv(DM).unwrap().open);
    }
    alice.restore(&mut gw);
    alice.restart(&mut gw);
    alice.restore(&mut gw);
    assert!(!alice.conv(DM).unwrap().open);
    bob.say(&mut gw, "/w Alice still there?");
    alice.deliver(&mut gw);
    assert!(
        alice.conv(DM).unwrap().open,
        "the next message brings it back"
    );
    alice.restart(&mut gw);
    assert!(alice.conv(DM).unwrap().open);
}

#[test]
fn an_unopened_message_shown_before_is_not_new_at_the_next_start() {
    let (mut gw, mut alice, mut bob) = pair();
    let conv: Conv = DM.parse().unwrap();
    bob.say(&mut gw, "/w Alice damaged");
    let mut frame = gw.waiting(&alice.device()).pop().unwrap();
    let Down::Msg { sealed, .. } = &mut frame else {
        panic!("delivery")
    };
    sealed.sig = url::encode(&[7; 64]);
    alice.feed(&mut gw, frame.clone());
    assert_eq!(alice.unopened(DM), [ChatPhrase::UnopenedDamaged]);
    assert_eq!(alice.conv(DM).unwrap().unread, 1);
    alice.feed(&mut gw, frame.clone());
    assert_eq!(alice.unopened(DM).len(), 1, "it stands there once");
    alice.act(&mut gw, Intent::CloseConv(conv));
    alice.restart(&mut gw);
    alice.restore(&mut gw);
    alice.feed(&mut gw, frame);
    assert_eq!(alice.unopened(DM).len(), 1);
    assert_eq!(alice.conv(DM).unwrap().unread, 0);
    assert!(!alice.conv(DM).unwrap().open);
    // What came after it opens all the same.
    bob.say(&mut gw, "/w Alice whole");
    alice.deliver(&mut gw);
    assert!(alice.texts(DM).contains(&"whole".to_string()));
}

/// Alice's account at Baylee Central, whose gateway still lists a device it
/// had under an earlier tag: its statement holds for nobody now.
#[test]
fn a_device_from_under_an_older_tag_goes_and_silences_nobody() {
    let (mut gw, mut alice, mut bob) = pair();
    let (_, stale) = registered("0bad", 77);
    gw.devices.push(Device {
        id: stale.id.clone(),
        tag: ALICE.into(),
        ik: url::encode(&stale.ik),
        dk: url::encode(&stale.dk),
        dsig: url::encode(&stale.dsig),
        label: "before".into(),
    });
    let secrets = vault::decode_secrets(alice.secrets.as_deref().unwrap()).unwrap();
    alice.social.use_account_transport();
    alice
        .social
        .trust_own_devices(vec![(secrets.ik(), secrets.dk())]);
    alice.game_link(&mut gw, true);
    assert_eq!(gw.device_ids(ALICE), [alice.device()]);
    alice.say(&mut gw, "/t hello table");
    assert_eq!(own(&alice, TABLE)[0].1, LineState::Final);
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(TABLE), ["hello table"]);
}

#[test]
fn a_table_line_waits_for_the_gateway_and_a_private_one_does_not() {
    let (mut gw, mut alice, mut bob) = pair();
    let secrets = vault::decode_secrets(alice.secrets.as_deref().unwrap()).unwrap();
    alice.social.use_account_transport();
    alice
        .social
        .trust_own_devices(vec![(secrets.ik(), secrets.dk())]);
    alice.say(&mut gw, "/t table");
    alice.say(&mut gw, "/w Bob private");
    let state = |alice: &Client, conv| own(alice, conv)[0].clone();
    assert_eq!(state(&alice, TABLE).2, ChatPhrase::ChatOffline);
    assert_eq!(state(&alice, DM).1, LineState::Final);
    alice.game_link(&mut gw, true);
    assert_eq!(state(&alice, TABLE).1, LineState::Final);
    alice.game_link(&mut gw, false);
    alice.say(&mut gw, "/t later");
    alice.game_link(&mut gw, true);
    bob.deliver(&mut gw);
    assert_eq!(bob.texts(TABLE), ["table", "later"]);
}

/// Alice does not know the device Bob wrote from: the message stands
/// unopened. Gives the directory back as it was.
fn from_an_unlisted_device(gw: &mut Gateway, alice: &mut Client, bob: &mut Client) -> Vec<Device> {
    bob.say(gw, "/w Alice from a device that is gone");
    let listed = gw.devices.clone();
    gw.devices.retain(|device| device.tag != BOB);
    alice.deliver(gw);
    assert_eq!(alice.unopened(DM), [ChatPhrase::UnopenedKey]);
    assert!(gw.waiting(&alice.device()).is_empty(), "handed over once");
    listed
}

#[test]
fn a_message_handed_over_once_stands_unopened_after_a_restart_and_opens_later() {
    let (mut gw, mut alice, mut bob) = pair();
    let listed = from_an_unlisted_device(&mut gw, &mut alice, &mut bob);
    let kept = alice.disk.read(disk::UNOPENED_FILE).expect("written down");
    for _ in 0..2 {
        alice.restart(&mut gw);
        alice.restore(&mut gw);
        assert_eq!(alice.unopened(DM), [ChatPhrase::UnopenedKey]);
        assert_eq!(alice.conv(DM).unwrap().unread, 0, "not new again");
    }
    let travels = state(&alice).to_string();
    assert!(!travels.contains("unopened"), "this device's alone");
    alice.link_up(&mut gw);
    gw.devices = listed;
    alice.feed(&mut gw, Down::KeysChanged { tag: BOB.into() });
    assert_eq!(alice.texts(DM), ["from a device that is gone"]);
    assert!(alice.unopened(DM).is_empty());
    assert_ne!(alice.disk.read(disk::UNOPENED_FILE).unwrap(), kept);
    alice.restart(&mut gw);
    alice.restore(&mut gw);
    assert!(alice.unopened(DM).is_empty());
    assert_eq!(alice.texts(DM), ["from a device that is gone"]);
}

#[test]
fn an_unopened_message_of_another_gateway_acks_nothing_at_this_one() {
    let (mut gw, mut alice, mut bob) = pair();
    bob.say(&mut gw, "/w Alice elsewhere");
    let mut frame = gw.waiting(&alice.device()).pop().unwrap();
    let Down::Msg { seq, .. } = &mut frame else {
        panic!("delivery")
    };
    *seq = 900;
    let listed = gw.devices.clone();
    gw.devices.retain(|device| device.tag != BOB);
    alice.feed(&mut gw, frame);
    assert_eq!(alice.unopened(DM).len(), 1);
    alice.restart(&mut gw);
    alice.restore(&mut gw);
    alice.link_up(&mut gw);
    gw.devices = listed;
    alice.feed(&mut gw, Down::KeysChanged { tag: BOB.into() });
    assert_eq!(alice.texts(DM), ["elsewhere"]);
    bob.say(&mut gw, "/w Alice here");
    alice.deliver(&mut gw);
    assert_eq!(alice.texts(DM), ["elsewhere", "here"]);
}

#[test]
fn a_table_s_undecodable_messages_leave_no_mark_that_travels() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.say(&mut gw, "/t damaged");
    let mut frame = gw.waiting(&bob.device()).pop().unwrap();
    let Down::Msg { sealed, at, .. } = &mut frame else {
        panic!("delivery")
    };
    sealed.sig = url::encode(&[7; 64]);
    *at = u64::MAX;
    bob.feed(&mut gw, frame.clone());
    bob.feed(&mut gw, frame);
    assert_eq!(bob.unopened(TABLE), [ChatPhrase::UnopenedDamaged]);
    assert_eq!(bob.lines(TABLE).last().unwrap().at, bob.now + 10 * MINUTE);
    bob.act(&mut gw, Intent::Ignore { tag: "0c11".into() });
    assert!(!state(&bob).to_string().contains("unopened"));
}

#[test]
fn a_line_that_waits_does_not_go_to_somebody_blocked_meanwhile() {
    for here in [true, false] {
        let (mut gw, mut alice, bob) = pair();
        let listed = gw.devices.clone();
        gw.devices.retain(|device| device.tag != BOB);
        alice.say(&mut gw, "/w Bob before the block");
        assert_eq!(own(&alice, DM)[0].1, LineState::Pending);
        if here {
            alice.act(&mut gw, Intent::Block { tag: BOB.into() });
            assert_eq!(own(&alice, DM)[0].1, LineState::Failed, "at once");
        } else {
            // Another computer of the account blocked them.
            let event = FriendEvent::Blocked;
            let person = gw.person_of(BOB);
            let presence = None;
            alice.feed(
                &mut gw,
                Down::Friend {
                    event,
                    person,
                    presence,
                },
            );
        }
        gw.devices = listed;
        alice.feed(&mut gw, Down::KeysChanged { tag: BOB.into() });
        alice.tick(&mut gw, 5 * MINUTE);
        assert_eq!(gw.sends_from(&alice.device()), 0);
        assert!(gw.waiting(&bob.device()).is_empty());
        let (_, line, phrase) = own(&alice, DM)[0].clone();
        assert_eq!(
            (line, phrase),
            (LineState::Failed, ChatPhrase::SendNotAllowed)
        );
    }
}

#[test]
fn a_line_that_waited_for_the_link_goes_only_once_the_blocks_are_known() {
    for restarted in [true, false] {
        let (mut gw, mut alice, mut bob) = pair();
        alice.say(&mut gw, "/w Bob before");
        alice.link_down(&mut gw);
        alice.say(&mut gw, "/w Bob while away");
        // Blocked on another computer meanwhile.
        gw.blocks.push((ALICE.into(), BOB.into()));
        if restarted {
            alice.restart(&mut gw);
            alice.restore(&mut gw);
        }
        alice.link_up(&mut gw);
        bob.deliver(&mut gw);
        assert_eq!(bob.texts(DM), ["before"], "restarted: {restarted}");
        assert_eq!(own(&alice, DM)[1].1, LineState::Failed);
    }
}

#[test]
fn a_deleted_chat_and_a_history_turned_off_empty_the_kept_messages() {
    let kept = |bob: &Client| bob.disk.read(disk::UNOPENED_FILE).unwrap().len();
    for delete in [true, false] {
        let (mut gw, mut alice, mut bob) = pair();
        alice.say(&mut gw, "/t damaged");
        let mut frame = gw.waiting(&bob.device()).pop().unwrap();
        let Down::Msg { sealed, .. } = &mut frame else {
            panic!("delivery")
        };
        sealed.sig = url::encode(&[7; 64]);
        bob.feed(&mut gw, frame);
        let before = kept(&bob);
        if delete {
            bob.act(&mut gw, Intent::ForgetTables(None));
        } else {
            let history_days = 0;
            let prefs = ChatPrefs {
                history_days,
                ..bob.prefs.clone()
            };
            bob.act(&mut gw, Intent::SetPrefs(prefs));
        }
        assert!(kept(&bob) < before / 4, "delete: {delete}");
    }
}

#[test]
fn what_was_typed_in_a_closed_tab_does_not_go_to_the_one_beside_it() {
    let (mut gw, mut alice, _bob) = pair();
    let (dm, table): (Conv, Conv) = (DM.parse().unwrap(), TABLE.parse().unwrap());
    alice.act(&mut gw, Intent::OpenConv(dm.clone()));
    alice.social.composer_mut().typed("for Bob alone");
    alice.act(&mut gw, Intent::CloseConv(dm.clone()));
    assert_eq!(alice.social.composer().text(), "");
    alice.act(&mut gw, Intent::OpenConv(table));
    assert_eq!(alice.social.composer().text(), "");
    alice.act(&mut gw, Intent::OpenConv(dm));
    assert_eq!(alice.social.composer().text(), "for Bob alone");
}

#[test]
fn a_message_dated_ahead_of_the_service_opens_once_the_clock_is_measured() {
    let (mut gw, mut alice, mut bob) = pair();
    bob.now = alice.now + 9 * MINUTE;
    bob.say(&mut gw, "/w Alice a little ahead");
    bob.now = alice.now + 60 * MINUTE;
    bob.say(&mut gw, "/w Alice an hour ahead");
    bob.now = alice.now + 40 * 24 * 60 * MINUTE;
    bob.say(&mut gw, "/w Alice next year");
    alice.deliver(&mut gw);
    assert_eq!(alice.texts(DM), ["a little ahead"]);
    assert_eq!(alice.unopened(DM), [ChatPhrase::UnopenedAhead; 2]);
    // It was this computer's clock that was behind, by an hour.
    let hour = i64::try_from(60 * MINUTE).unwrap();
    alice.social.set_gateway_clock(hour);
    alice.tick(&mut gw, alice.now + 1_000);
    assert_eq!(alice.texts(DM), ["a little ahead", "an hour ahead"]);
    // A gateway may not move it by weeks.
    alice.social.set_gateway_clock(40 * 24 * hour);
    alice.tick(&mut gw, alice.now + 1_000);
    assert_eq!(alice.unopened(DM), [ChatPhrase::UnopenedAhead]);
}

#[test]
fn a_moved_clock_brings_no_message_back_whose_id_was_forgotten() {
    let (mut gw, mut alice, mut bob) = pair();
    alice.now = 100 * 24 * 60 * MINUTE;
    bob.now = alice.now;
    bob.say(&mut gw, "/w Alice once");
    let frame = gw.waiting(&alice.device()).pop().unwrap();
    alice.deliver(&mut gw);
    assert_eq!(alice.texts(DM), ["once"]);
    // Handed over again a month later, under a clock set back by a day.
    alice.now += 30 * 24 * 60 * MINUTE + 12 * 60 * MINUTE;
    alice.restart(&mut gw);
    alice
        .social
        .set_gateway_clock(-i64::try_from(24 * 60 * MINUTE).unwrap());
    alice.feed(&mut gw, frame);
    assert!(alice.texts(DM).is_empty());
}

#[test]
fn new_unopened_messages_keep_nobody_else_s_waiting() {
    let (mut gw, mut alice, mut bob) = pair();
    gw.handles.insert("0c11".into(), "Carol#0c11".into());
    gw.befriend(ALICE, "0c11");
    let mut carol = Client::new(&mut gw, "0c11", "Carol#0c11", 3);
    alice.link_down(&mut gw);
    alice.link_up(&mut gw);
    let asked = |alice: &Client| {
        let of = |e: &&Effect| matches!(e, Effect::Http { tag: HttpTag::Keys(t), .. } if t.contains(&BOB.to_string()));
        alice.log.iter().filter(of).count()
    };
    from_an_unlisted_device(&mut gw, &mut alice, &mut bob);
    gw.devices.retain(|device| device.tag != "0c11");
    let before = asked(&alice);
    let start = alice.now;
    for n in 1..=120 {
        carol.say(&mut gw, "/w Alice noise");
        alice.deliver(&mut gw);
        alice.tick(&mut gw, start + n * 5_000);
    }
    // After 10, 20, 40, 80, 160 and 320 seconds, and once more.
    let asked = asked(&alice) - before;
    assert!(
        (5..=8).contains(&asked),
        "asked {asked} times in ten minutes"
    );
}
