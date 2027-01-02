//! The line of a call that nobody took: sealed, of its own kind, and never
//! mistaken for something that was typed.

use super::fakegw::{Client, Gateway};
use crate::i18n::Lang;
use crate::social::{Attachment, Body, ChatPhrase, Effect, Intent, LineState};

const ALICE: &str = "af03";
const BOB: &str = "0012";
const DM: &str = "dm:0012:af03";

fn pair(friends: bool) -> (Gateway, Client, Client) {
    let mut gw = Gateway::default();
    gw.handles.insert(ALICE.into(), "Alice#af03".into());
    gw.handles.insert(BOB.into(), "Bob#0012".into());
    if friends {
        gw.befriend(ALICE, BOB);
    }
    let mut alice = Client::new(&mut gw, ALICE, "Alice#af03", 1);
    let mut bob = Client::new(&mut gw, BOB, "Bob#0012", 2);
    alice.social.use_account_transport();
    bob.social.use_account_transport();
    (gw, alice, bob)
}

fn rang(film: bool) -> Intent {
    Intent::MissedCall {
        tag: BOB.into(),
        film,
    }
}

fn read(value: serde_json::Value) -> Body {
    serde_json::from_value::<Body>(value)
        .unwrap()
        .checked()
        .unwrap()
}

#[test]
fn each_side_reads_a_missed_call_in_its_own_words() {
    for (film, sent, theirs, mine) in [
        (
            false,
            "Missed call",
            ChatPhrase::CallMissed,
            ChatPhrase::CallUnanswered,
        ),
        (
            true,
            "Missed video call",
            ChatPhrase::CallMissedVideo,
            ChatPhrase::CallUnansweredVideo,
        ),
    ] {
        let (mut gw, mut alice, mut bob) = pair(true);
        alice.act(&mut gw, rang(film));
        bob.deliver(&mut gw);
        let line = bob.message_lines(DM)[0].clone();
        let body = line.body().unwrap();
        // What a client reads that knows no such kind.
        assert_eq!(body.text, sent);
        assert_eq!(body.missed_call(), Some(film));
        let said = |client: &Client, line| client.social.in_short(line, Lang::De).unwrap().text;
        assert_eq!(said(&bob, &line), theirs.text(Lang::De));
        let own = (*alice.lines(DM).last().unwrap()).clone();
        assert_eq!(own.state, LineState::Final);
        assert_eq!(said(&alice, &own), mine.text(Lang::De));
        let toast = bob.log.iter().find_map(|effect| match effect {
            Effect::Toast(toast) => Some(toast),
            _ => None,
        });
        let (_, line) = bob.social.toast_line(toast.unwrap(), Lang::De).unwrap();
        assert_eq!(line.text, theirs.text(Lang::De));
    }
}

#[test]
fn nobody_but_a_friend_is_told_of_a_call() {
    let (mut gw, mut alice, mut bob) = pair(false);
    alice.act(&mut gw, rang(false));
    bob.deliver(&mut gw);
    assert!(
        bob.social
            .conversations()
            .iter()
            .all(|c| c.lines.is_empty())
    );
}

#[test]
fn words_that_were_typed_never_become_a_call() {
    for text in ["Missed call", "Missed video call", "[Missed call]"] {
        assert_eq!(
            read(serde_json::json!({ "text": text })).missed_call(),
            None
        );
    }
}

#[test]
fn nothing_hides_behind_a_line_that_is_drawn_in_our_words() {
    let call = |text: &str, film: bool| {
        read(serde_json::json!({
            "text": text, "attachment": {"kind": "missed_call", "film": film}
        }))
    };
    assert_eq!(call("Missed video call", true).missed_call(), Some(true));
    for body in [
        call("Something else", false),
        call("Missed call", true),
        call("Missed video call", false),
    ] {
        // It stays a message with the words it came with.
        assert_eq!(body.missed_call(), None, "{}", body.text);
        assert!(!body.text.is_empty());
    }
}

#[test]
fn a_reader_without_the_kind_keeps_the_sentence() {
    #[derive(serde::Deserialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum Before {
        Media,
        Sticker,
    }
    let sent = serde_json::to_value(Body {
        text: "Missed call".into(),
        attachment: Some(Attachment::MissedCall { film: false }),
        ..Body::default()
    })
    .unwrap();
    assert_eq!(
        sent["attachment"],
        serde_json::json!({"kind":"missed_call"})
    );
    assert!(serde_json::from_value::<Before>(sent["attachment"].clone()).is_err());
    assert_eq!(sent["text"], "Missed call");
}
