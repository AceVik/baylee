//! A friend's invite to a booster draft: it comes, is answered and ends the
//! same way as one to a table.

use baylee_protocol::social::{Down, DraftInvite, InviteAnswer, Person, Snapshot, TableBrief};

use super::fakegw::{Client, Gateway};
use crate::social::{ChatPhrase, Contacts, Door, Effect, Intent, Invited, Method};

fn alice() -> Client {
    Client::new(&mut Gateway::default(), "af03", "Alice#af03", 1)
}

fn invite(id: &str) -> DraftInvite {
    DraftInvite {
        id: id.into(),
        from: Person {
            tag: "b0b0".into(),
            handle: "Bob#b0b0".into(),
            guest: false,
        },
        draft: "pod-1".into(),
        table: TableBrief {
            name: "Friday".into(),
            seats: 8,
            taken: 2,
            state: "waiting".into(),
            locked: true,
        },
        opens: Some("Dominaria".into()),
        expires_in: 600,
    }
}

fn hear(alice: &mut Client, frame: Down) -> Vec<Effect> {
    alice.social.on_frame(frame, alice.now, &mut alice.rng)
}

fn act(alice: &mut Client, intent: Intent) -> Vec<Effect> {
    alice.social.act(intent, alice.now, &mut alice.rng)
}

fn toasts(effects: &[Effect]) -> Vec<(ChatPhrase, Vec<String>)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Toast(toast) => Some((toast.phrase, toast.args.clone())),
            _ => None,
        })
        .collect()
}

fn answered(accept: bool) -> Intent {
    Intent::AnswerInvite {
        id: "i1".into(),
        accept,
    }
}

#[test]
fn an_invite_to_a_draft_is_shown_and_joins_it() {
    let mut alice = alice();
    let shown = toasts(&hear(&mut alice, Down::DraftInvite(invite("i1"))));
    let words = vec!["Bob#b0b0".to_owned(), "Friday · Dominaria".to_owned()];
    assert_eq!(shown, [(ChatPhrase::ToastDraftInvite, words)]);
    let joined = act(&mut alice, answered(true));
    assert!(joined.contains(&Effect::JoinDraft {
        draft: "pod-1".into(),
        door: Door::Invite("i1".into()),
    }));
    assert!(alice.social.contacts().invites.is_empty());
}

#[test]
fn an_invite_to_a_draft_is_declined_like_a_tables() {
    let mut alice = alice();
    hear(&mut alice, Down::DraftInvite(invite("i1")));
    let said = act(&mut alice, answered(false));
    assert!(said.iter().any(|effect| matches!(
        effect,
        Effect::Http { method: Method::Delete, path, .. } if path == "/social/invites/i1"
    )));
}

#[test]
fn a_connection_brings_the_open_invites_and_the_end_takes_them() {
    let snapshot = Snapshot {
        draft_invites: vec![invite("i1")],
        ..Snapshot::default()
    };
    let held = Contacts::from_snapshot(&snapshot, 0);
    assert_eq!(held.invites[0].to, Invited::Draft("pod-1".into()));
    let mut alice = alice();
    hear(&mut alice, Down::Snapshot(snapshot));
    let gone = |id: &str| Down::InviteGone {
        id: id.into(),
        answer: None,
    };
    // One this client never saw is passed over.
    assert!(toasts(&hear(&mut alice, gone("other"))).is_empty());
    assert_eq!(alice.social.contacts().invites.len(), 1);
    hear(&mut alice, gone("i1"));
    assert!(alice.social.contacts().invites.is_empty());
}

#[test]
fn a_friend_is_invited_to_the_waiting_draft_and_the_answer_is_heard() {
    let mut alice = alice();
    let to_bob = || Intent::InviteToTable { tag: "b0b0".into() };
    let posted = |effects: &[Effect]| {
        effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::Http { path, body: Some(body), .. }
                    if path == "/social/invites/draft"
                        && *body == serde_json::json!({ "tag": "b0b0", "draft": "pod-1" })
            )
        })
    };
    assert!(!alice.social.has_a_chair_to_offer());
    assert!(!posted(&act(&mut alice, to_bob())));
    alice.social.on_draft(Some("pod-1".into()));
    assert!(alice.social.has_a_chair_to_offer());
    let sent = act(&mut alice, to_bob());
    assert!(posted(&sent), "{sent:?}");
    let tag = sent
        .iter()
        .find_map(|effect| match effect {
            Effect::Http { tag, .. } => Some(tag.clone()),
            _ => None,
        })
        .expect("a request");
    let body = br#"{"id":"i7"}"#;
    let now = alice.now;
    let told = alice.social.on_http(tag, 201, body, now, &mut alice.rng);
    assert_eq!(toasts(&told)[0].0, ChatPhrase::Invited);
    let declined = Down::InviteGone {
        id: "i7".into(),
        answer: Some(InviteAnswer::Declined),
    };
    let told = toasts(&hear(&mut alice, declined));
    assert_eq!(told[0].0, ChatPhrase::InviteDeclined);
}
