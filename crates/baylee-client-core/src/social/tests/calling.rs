//! The letters of a call: only friends write them, each for the devices it
//! names, and none is heard twice.

use central_api::call::Signal;

use super::fakegw::{Client, Gateway};
use crate::social::{CallLetter, CannotCall, Intent};
use baylee_protocol::social::Sealed;

const ALICE: &str = "af03";
const BOB: &str = "0012";
const MALLORY: &str = "0bad";

fn world() -> (Gateway, Client, Client) {
    let mut gw = Gateway::default();
    gw.handles.insert(BOB.into(), "Bob#0012".into());
    gw.befriend(ALICE, BOB);
    let alice = Client::new(&mut gw, ALICE, "Alice#af03", 1);
    let bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    (gw, alice, bob)
}

/// The devices `client` would call `tag` on, its keys fetched if need be.
fn callable(client: &mut Client, gw: &mut Gateway, tag: &str) -> Result<Vec<String>, CannotCall> {
    let mut out = Vec::new();
    let now = client.now;
    let first = client.social.callable(tag, now, &mut out);
    if first != Err(CannotCall::Asking) {
        return first;
    }
    client.run(gw, out);
    client.social.callable(tag, now, &mut Vec::new())
}

fn letter(from: &mut Client, tag: &str, devices: &[String], text: &[u8]) -> Option<Sealed> {
    let now = from.now;
    let (_, sealed) = from
        .social
        .seal_signal(tag, devices, text, now, &mut from.rng)?;
    Some(sealed)
}

/// `sealed` as Central hands it on under `from`'s name.
fn handed(gw: &Gateway, from: &Client, sealed: &Sealed) -> Signal {
    let id = from.device();
    let device = gw.devices.iter().find(|d| d.id == id).expect("registered");
    let value = serde_json::json!({
        "seq": 1,
        "sender": {
            "tag": u32::from_str_radix(&from.tag, 16).unwrap(),
            "display_name": "Somebody",
        },
        "device": {
            "id": device.id,
            "ik": device.ik,
            "dk": device.dk,
            "dsig": device.dsig,
            "label": device.label,
            "added_at": 0,
        },
        "sealed": sealed,
    });
    serde_json::from_value(value).expect("what Central sends")
}

#[test]
fn a_friend_is_rung_on_every_device_and_hears_the_letter_once() {
    let (mut gw, mut alice, mut bob) = world();
    let bobs = callable(&mut alice, &mut gw, BOB).unwrap();
    assert_eq!(bobs, gw.device_ids(BOB));

    let sealed = letter(&mut alice, BOB, &bobs, b"ring").unwrap();
    assert_eq!(sealed.wraps.len(), 1, "for Bob, and not for Alice herself");
    let signal = handed(&gw, &alice, &sealed);
    let now = bob.now;
    let heard = bob.social.open_signal(&signal, now).unwrap();
    let wanted = CallLetter {
        tag: ALICE.into(),
        device: alice.device(),
        letter: b"ring".to_vec(),
    };
    assert_eq!(heard, wanted);
    assert_eq!(bob.social.open_signal(&signal, now), None, "heard already");

    // Bob answers the device that wrote, without having asked for its keys.
    let back = letter(&mut bob, ALICE, &[alice.device()], b"here").unwrap();
    let signal = handed(&gw, &bob, &back);
    assert!(alice.social.open_signal(&signal, now).is_some());
}

#[test]
fn nobody_but_a_friend_calls_or_is_called() {
    let (mut gw, mut alice, mut bob) = world();
    gw.befriend(MALLORY, BOB);
    let mut mallory = Client::new(&mut gw, MALLORY, "Mallory#0bad", 3);
    let bobs = callable(&mut mallory, &mut gw, BOB).unwrap();
    let sealed = letter(&mut mallory, BOB, &bobs, b"ring").unwrap();
    let signal = handed(&gw, &mallory, &sealed);
    let now = bob.now;
    // Bob's client does not know of that friendship.
    assert_eq!(bob.social.open_signal(&signal, now), None);
    assert_eq!(
        callable(&mut alice, &mut gw, MALLORY),
        Err(CannotCall::NoFriend)
    );
    let hers = [mallory.device()];
    assert_eq!(letter(&mut alice, MALLORY, &hers, b"ring"), None);

    // A friend who was blocked is none.
    let bobs = callable(&mut alice, &mut gw, BOB).unwrap();
    let sealed = letter(&mut alice, BOB, &bobs, b"ring").unwrap();
    let signal = handed(&gw, &alice, &sealed);
    bob.act(&mut gw, Intent::Block { tag: ALICE.into() });
    gw.blocks.push((BOB.into(), ALICE.into()));
    bob.link_down(&mut gw);
    bob.link_up(&mut gw);
    assert_eq!(bob.social.open_signal(&signal, now), None);
}

#[test]
fn a_letter_under_another_name_or_kind_or_time_is_not_heard() {
    let (mut gw, mut alice, mut bob) = world();
    let bobs = callable(&mut alice, &mut gw, BOB).unwrap();
    let sealed = letter(&mut alice, BOB, &bobs, b"ring").unwrap();
    let now = bob.now;

    // Changed on the way.
    let mut bent = sealed.clone();
    bent.ct
        .replace_range(0..1, if bent.ct.starts_with('A') { "B" } else { "A" });
    let signal = handed(&gw, &alice, &bent);
    assert_eq!(bob.social.open_signal(&signal, now), None);

    // Under a name that did not sign it.
    let signal = handed(&gw, &bob, &sealed);
    assert_eq!(bob.social.open_signal(&signal, now), None);

    // Old, and one from a clock that is far ahead.
    let signal = handed(&gw, &alice, &sealed);
    let later = now + 11 * 60 * 1000;
    assert_eq!(bob.social.open_signal(&signal, later), None);
    alice.now = later;
    let early = letter(&mut alice, BOB, &bobs, b"ring").unwrap();
    let early = handed(&gw, &alice, &early);
    assert_eq!(bob.social.open_signal(&early, now), None);
    assert!(
        bob.social.open_signal(&signal, now).is_some(),
        "the true one"
    );

    // A message is no letter.
    alice.now = now;
    alice.say(&mut gw, "/w Bob hello");
    alice.tick(&mut gw, now + 1);
    let said = gw.ups.iter().rev().find_map(|(_, up)| match up {
        baylee_protocol::social::Up::Send { sealed, .. } => Some(sealed.clone()),
        _ => None,
    });
    let signal = handed(&gw, &alice, &said.expect("sent"));
    assert_eq!(bob.social.open_signal(&signal, now + 1), None);
}

#[test]
fn whoever_was_verified_by_hand_calls_with_those_devices_alone() {
    let (mut gw, mut alice, mut bob) = world();
    callable(&mut bob, &mut gw, ALICE).unwrap();
    let expected = bob.social.safety(ALICE).unwrap().expected;
    bob.act(
        &mut gw,
        Intent::Verify {
            tag: ALICE.into(),
            expected,
        },
    );
    assert!(bob.social.safety(ALICE).unwrap().verified);

    let mut other = Client::new(&mut gw, ALICE, "Alice#af03", 7);
    let bobs = callable(&mut other, &mut gw, BOB).unwrap();
    let sealed = letter(&mut other, BOB, &bobs, b"ring").unwrap();
    let signal = handed(&gw, &other, &sealed);
    let now = bob.now;
    assert_eq!(bob.social.open_signal(&signal, now), None, "a new device");

    let sealed = letter(&mut alice, BOB, &bobs, b"ring");
    let sealed = sealed.or_else(|| {
        callable(&mut alice, &mut gw, BOB).unwrap();
        letter(&mut alice, BOB, &bobs, b"ring")
    });
    let signal = handed(&gw, &alice, &sealed.unwrap());
    assert!(
        bob.social.open_signal(&signal, now).is_some(),
        "the old one"
    );

    // And Alice, with a device Bob did not see, is not rung until he agrees.
    bob.social.devices_changed(ALICE);
    assert_eq!(callable(&mut bob, &mut gw, ALICE), Err(CannotCall::Verify));
}
