//! Invitations to a table that travel as a friend's private message
//! (`docs/accounts/central-chat-sync.md` §"Inviting a friend to a table"): the
//! friendship is known where the chat is, and to no game gateway.

use super::fakegw::{Client, Gateway};
use crate::i18n::Lang;
use crate::social::invitation::STANDS_MS;
use crate::social::{
    Body, ChatPhrase, ChatPrefs, Door, Effect, Intent, Invitation, Invited, Key, LineState, Offer,
};

const ALICE: &str = "af03";
const BOB: &str = "0012";
const DM: &str = "dm:0012:af03";
const HERE: &str = "https://play.example.org";
const TABLE: &str = "01a2c30e-5b6e-73f4-a2d4-ccb7d21b4d50";
const WORD: &str = "xyzzy-plugh";

/// Alice and Bob, both signed in with Baylee Central's accounts at one gateway.
fn pair(friends: bool) -> (Gateway, Client, Client) {
    let mut gw = Gateway::default();
    gw.handles.insert(ALICE.into(), "Alice#af03".into());
    gw.handles.insert(BOB.into(), "Bob#0012".into());
    if friends {
        gw.befriend(ALICE, BOB);
    }
    let prefs = ChatPrefs {
        history_days: 30,
        ..ChatPrefs::default()
    };
    let mut alice = Client::with_prefs(&mut gw, ALICE, "Alice#af03", 1, prefs.clone());
    let mut bob = Client::with_prefs(&mut gw, BOB, "Bob#0012", 2, prefs);
    signed_in(&mut alice);
    signed_in(&mut bob);
    (gw, alice, bob)
}

fn signed_in(client: &mut Client) {
    client.social.use_account_transport();
    client.social.on_offer(Some(HERE.into()), None, client.now);
}

fn table(offer: Offer, locked: bool, key: Option<&str>) -> Option<Invitation> {
    Invitation::new(HERE, TABLE, "Friday", offer, locked, key.and_then(Key::of))
}

/// Alice invites Bob, and Bob's client hears it.
fn invited(gw: &mut Gateway, alice: &mut Client, bob: &mut Client, to: Option<Invitation>) {
    alice.social.on_offer(Some(HERE.into()), to, alice.now);
    alice.act(gw, Intent::InviteToTable { tag: BOB.into() });
    bob.log.clear();
    bob.deliver(gw);
}

fn toasts(client: &Client) -> Vec<(ChatPhrase, Vec<String>)> {
    let toast = |effect: &Effect| match effect {
        Effect::Toast(toast) => Some((toast.phrase, toast.args.clone())),
        _ => None,
    };
    client.log.iter().filter_map(toast).collect()
}

/// Bob takes the one invite he holds; what his client then does.
fn accepted(gw: &mut Gateway, bob: &mut Client) -> Vec<Effect> {
    let id = bob.social.contacts().invites[0].id.clone();
    bob.act(gw, Intent::AnswerInvite { id, accept: true })
}

fn body(client: &Client) -> Body {
    client.message_lines(DM)[0].body().unwrap().clone()
}

#[test]
fn a_friend_the_gateway_does_not_know_is_invited_and_sits_down() {
    let (mut gw, mut alice, mut bob) = pair(true);
    let to = table(Offer::Join, false, None);
    invited(&mut gw, &mut alice, &mut bob, to);
    let asked = |effect: &Effect| matches!(effect, Effect::Http { path, .. } if path.starts_with("/social/invites"));
    assert!(!alice.log.iter().any(asked), "no gateway is asked");
    let words = vec!["Alice#af03".to_owned(), "Friday".to_owned()];
    assert_eq!(toasts(&bob), [(ChatPhrase::ToastJoinInvite, words)]);
    assert_eq!(body(&bob).text, "Table invitation · Friday");
    assert_eq!(alice.lines(DM).last().unwrap().state, LineState::Final);

    let joined = accepted(&mut gw, &mut bob);
    let game = TABLE.to_owned();
    assert!(joined.contains(&Effect::JoinTable {
        game,
        door: Door::Open
    }));
    assert!(bob.social.contacts().invites.is_empty());
    assert!(!bob.log.iter().any(asked), "nor told of the answer");
}

#[test]
fn watching_and_drafts_lead_where_they_say() {
    for (offer, to) in [
        (Offer::Watch, Invited::Watch(TABLE.into())),
        (Offer::Draft, Invited::Draft(TABLE.into())),
    ] {
        let (mut gw, mut alice, mut bob) = pair(true);
        invited(&mut gw, &mut alice, &mut bob, table(offer, false, None));
        assert_eq!(bob.social.contacts().invites[0].to, to);
    }
}

#[test]
fn the_notice_of_a_table_elsewhere_speaks_the_readers_language() {
    let (mut gw, mut alice, mut bob) = pair(true);
    let there = Some("https://other.example.org".into());
    bob.social.on_offer(there, None, bob.now);
    let to = table(Offer::Join, false, None);
    invited(&mut gw, &mut alice, &mut bob, to);
    let toast = bob.log.iter().find_map(|effect| match effect {
        Effect::Toast(toast) => Some(toast),
        _ => None,
    });
    let (_, line) = bob
        .social
        .toast_line(toast.expect("a notice"), Lang::De)
        .expect("its line");
    assert_eq!(line.text, "Einladung zu Friday auf play.example.org");
}

#[test]
fn a_password_opens_the_door_and_is_seen_and_kept_nowhere() {
    let (mut gw, mut alice, mut bob) = pair(true);
    let to = table(Offer::Join, true, Some(WORD));
    invited(&mut gw, &mut alice, &mut bob, to);
    for client in [&alice, &bob] {
        assert_eq!(body(client).invitation().unwrap().key, None);
        assert!(client.log.iter().all(|e| !format!("{e:?}").contains(WORD)));
        let line = client.message_lines(DM)[0];
        assert!(
            !serde_json::to_string(line.body().unwrap())
                .unwrap()
                .contains(WORD)
        );
    }
    // Nothing that would prove the line to a reader of reports, for it holds it all.
    let held = bob.social.contacts().invites[0].door.clone();
    assert_eq!(held, Door::Key(Key::of(WORD).unwrap()));
    bob.restart(&mut gw);
    bob.restore(&mut gw);
    signed_in(&mut bob);
    assert!(bob.social.contacts().invites.is_empty());
    assert_eq!(bob.message_lines(DM).len(), 1);
    assert_eq!(body(&bob).invitation().unwrap().key, None);

    invited(
        &mut gw,
        &mut alice,
        &mut bob,
        table(Offer::Join, true, None),
    );
    let game = TABLE.to_owned();
    let door = Door::Ask("Friday".into());
    assert!(accepted(&mut gw, &mut bob).contains(&Effect::JoinTable { game, door }));
}

#[test]
fn it_lapses_after_ten_minutes_and_an_old_one_never_stands() {
    let (mut gw, mut alice, mut bob) = pair(true);
    invited(
        &mut gw,
        &mut alice,
        &mut bob,
        table(Offer::Join, false, None),
    );
    let until = bob.social.contacts().invites[0].expires_at;
    assert!(until <= bob.now + STANDS_MS);
    bob.tick(&mut gw, until - 1);
    assert_eq!(bob.social.contacts().invites.len(), 1);
    bob.tick(&mut gw, until);
    assert!(bob.social.contacts().invites.is_empty());

    alice.act(&mut gw, Intent::InviteToTable { tag: BOB.into() });
    bob.now += STANDS_MS;
    gw.clock += STANDS_MS;
    bob.log.clear();
    bob.deliver(&mut gw);
    assert_eq!(bob.message_lines(DM).len(), 2, "the line is there");
    assert!(bob.social.contacts().invites.is_empty());
}

#[test]
fn only_a_friend_at_this_gateway_invites_and_the_last_word_counts() {
    let (mut gw, mut alice, mut bob) = pair(true);
    invited(
        &mut gw,
        &mut alice,
        &mut bob,
        table(Offer::Join, false, None),
    );
    invited(
        &mut gw,
        &mut alice,
        &mut bob,
        table(Offer::Watch, false, None),
    );
    assert_eq!(bob.social.contacts().invites.len(), 1);
    let again = gw.snapshot(BOB);
    bob.feed(&mut gw, baylee_protocol::social::Down::Snapshot(again));
    assert_eq!(
        bob.social.contacts().invites.len(),
        1,
        "no snapshot takes it"
    );
    gw.friends.clear();
    let alone = gw.snapshot(BOB);
    bob.feed(&mut gw, baylee_protocol::social::Down::Snapshot(alone));
    assert!(
        bob.social.contacts().invites.is_empty(),
        "no friend, no invite"
    );

    let (mut gw, mut alice, mut bob) = pair(true);
    invited(
        &mut gw,
        &mut alice,
        &mut bob,
        table(Offer::Join, false, None),
    );
    let id = bob.social.contacts().invites[0].id.clone();
    assert_eq!(bob.social.invited_elsewhere(&id), None);
    let go = |bob: &mut Client, at: &str| bob.social.on_offer(Some(at.into()), None, bob.now);
    go(&mut bob, "https://other.example.org");
    assert!(bob.social.contacts().invites.is_empty());
    assert!(!bob.social.is_here(body(&bob).invitation().unwrap()));
    assert_eq!(bob.social.invited_elsewhere(&id), Some(HERE));
    let back = go(&mut bob, HERE);
    assert!(back.iter().any(|effect| matches!(effect, Effect::Toast(_))));
    assert_eq!(bob.social.contacts().invites[0].id, id, "it waited there");

    let (mut gw, mut alice, mut bob) = pair(false);
    invited(
        &mut gw,
        &mut alice,
        &mut bob,
        table(Offer::Join, false, None),
    );
    assert!(
        bob.message_lines(DM).is_empty(),
        "a stranger is not written to"
    );
}
