//! "Check chat": every step of a private message, each with a real answer.

use baylee_protocol::social::Conv;

use super::fakegw::{Client, Gateway};
use crate::social::{ChatPhrase, CheckStep, Effect, Finding, HttpTag, Intent};

const ALICE: &str = "af03";
const BOB: &str = "0012";
const DM: &str = "dm:0012:af03";

fn alice_alone() -> (Gateway, Client) {
    let mut gw = Gateway::default();
    for (tag, handle) in [(ALICE, "Alice#af03"), (BOB, "Bob#0012")] {
        gw.handles.insert(tag.into(), handle.into());
    }
    gw.befriend(ALICE, BOB);
    let alice = Client::new(&mut gw, ALICE, "Alice#af03", 1);
    (gw, alice)
}

fn check(alice: &mut Client, gw: &mut Gateway) -> Vec<Effect> {
    let with = Some(BOB.to_owned());
    alice.act(gw, Intent::Check { with })
}

fn finding(alice: &Client, step: CheckStep) -> Finding {
    alice.social.check().expect("a check").findings[&step]
}

#[test]
fn a_chat_that_works_is_in_order_at_every_step() {
    let (mut gw, mut alice) = alice_alone();
    let mut bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    alice.say(&mut gw, "/w Bob there");
    bob.deliver(&mut gw);
    bob.say(&mut gw, "/w Alice back");
    alice.deliver(&mut gw);
    assert_eq!(alice.social.check_partner().as_deref(), Some(BOB));
    check(&mut alice, &mut gw);
    let ran = alice.social.check().expect("a check");
    assert!(ran.done());
    assert_eq!(ran.fails(), None, "{ran:?}");
    for step in [
        CheckStep::Service,
        CheckStep::Device,
        CheckStep::Inbox,
        CheckStep::Keys,
        CheckStep::Sealing,
    ] {
        assert_eq!(ran.findings[&step], Finding::Works, "{step:?}");
    }
    for step in [CheckStep::Sent, CheckStep::Received] {
        assert!(matches!(ran.findings[&step], Finding::At(_)), "{step:?}");
    }
    assert!(!ran.findings.contains_key(&CheckStep::Table), "at no table");
    let lines = alice.lines(DM).len();
    assert_eq!(lines, 2, "the check says nothing to anybody");
}

#[test]
fn a_friend_who_never_opened_the_chat_is_named_as_the_reason() {
    let (mut gw, mut alice) = alice_alone();
    alice.say(&mut gw, "/w Bob there");
    check(&mut alice, &mut gw);
    let waits = Finding::Fails(ChatPhrase::NoChatYet);
    assert_eq!(finding(&alice, CheckStep::Keys), waits);
    assert_eq!(finding(&alice, CheckStep::Sent), waits);
    assert_eq!(finding(&alice, CheckStep::Received), Finding::Never);
    assert_eq!(finding(&alice, CheckStep::Device), Finding::Works);
    // They open it, and the next check says so.
    let _bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    check(&mut alice, &mut gw);
    assert_eq!(finding(&alice, CheckStep::Keys), Finding::Works);
}

/// A service that never answers is a finding too, not a spinner for good.
#[test]
fn what_nobody_answers_fails_after_a_while() {
    let (mut gw, mut alice) = alice_alone();
    alice.social.use_account_transport();
    let with = Some(BOB.to_owned());
    let now = alice.now;
    let mut rng = baylee_seal::testkit::Seeded::new(7);
    let asked = alice.social.act(Intent::Check { with }, now, &mut rng);
    let tags: Vec<&HttpTag> = asked
        .iter()
        .filter_map(|effect| match effect {
            Effect::Http { tag, .. } => Some(tag),
            _ => None,
        })
        .collect();
    assert_eq!(
        tags,
        [
            &HttpTag::Keys(vec![BOB.into(), ALICE.into()]),
            &HttpTag::CheckInbox
        ]
    );
    assert_eq!(finding(&alice, CheckStep::Inbox), Finding::Asking);
    alice.tick(&mut gw, now + 19_000);
    assert!(!alice.social.check().unwrap().done());
    alice.tick(&mut gw, now + 21_000);
    let ran = alice.social.check().unwrap();
    assert!(ran.done());
    for step in [CheckStep::Device, CheckStep::Inbox, CheckStep::Keys] {
        let silent = Finding::Fails(ChatPhrase::CheckNoAnswer);
        assert_eq!(ran.findings[&step], silent, "{step:?}");
    }
}

/// The refusal says which it was: terms, an old build, a sign-in.
#[test]
fn a_refusal_is_told_by_its_reason() {
    for (status, phrase) in [
        (0, ChatPhrase::CheckNoAnswer),
        (403, ChatPhrase::HeadRefused),
        (426, ChatPhrase::HeadUpdate),
        (451, ChatPhrase::HeadTerms),
    ] {
        let (_, mut alice) = alice_alone();
        alice.social.use_account_transport();
        let now = alice.now;
        let mut rng = baylee_seal::testkit::Seeded::new(7);
        let with = Some(BOB.to_owned());
        let _ = alice.social.act(Intent::Check { with }, now, &mut rng);
        let tags = vec![BOB.to_owned(), ALICE.to_owned()];
        for tag in [HttpTag::Keys(tags), HttpTag::CheckInbox] {
            let _ = alice.social.on_http(tag, status, b"{}", now, &mut rng);
        }
        for step in [CheckStep::Device, CheckStep::Inbox, CheckStep::Keys] {
            assert_eq!(finding(&alice, step), Finding::Fails(phrase), "{step:?}");
        }
    }
}

/// One's own tag is nobody to write to, and a check of nobody asks only for
/// the account's own steps.
#[test]
fn a_check_with_nobody_has_only_the_accounts_own_steps() {
    let (mut gw, mut alice) = alice_alone();
    for with in [None, Some(ALICE.to_owned())] {
        alice.act(&mut gw, Intent::Check { with });
        let ran = alice.social.check().unwrap();
        assert_eq!(ran.with, None);
        assert!(!ran.findings.contains_key(&CheckStep::Keys));
        assert_eq!(ran.fails(), None, "{ran:?}");
    }
    assert!(
        alice
            .social
            .conversation(&Conv::dm(ALICE, BOB).unwrap())
            .is_none()
    );
}
