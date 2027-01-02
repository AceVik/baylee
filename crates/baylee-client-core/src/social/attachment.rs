//! Optional metadata in the existing authenticated message body. Older
//! clients still get ordinary text. No quoted text, sender, account key material,
//! account credentials or file paths cross this boundary. A table's
//! [invitation](super::invitation) alone names a gateway and may carry that
//! table's password. Private files carry their own single-file key and access
//! secret inside the sealed message.

use super::{ChatLine, ConvId, LineState, Social, sealing};
use serde::{Deserialize, Serialize};

/// A revocable capability for exactly one gateway and one spectator tape.
/// Only serialise this as part of a sealed message.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayLink {
    /// Independent public revocation id.
    pub id: String,
    /// The digest of the issuing origin. Redemption never follows an address.
    pub origin: [u8; 32],
    /// Never displayed, put on the clipboard, or included in diagnostic output.
    pub secret: [u8; 32],
}

impl std::fmt::Debug for ReplayLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ReplayLink(..)")
    }
}

/// A short reaction, rendered with the client's bundled icon font.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reaction {
    /// A heart.
    Heart,
    /// A good game.
    GoodGame,
    /// Approval.
    Yes,
    /// A brilliant play.
    Star,
    /// A Unicode sign and optional skin tone, checked against the picker.
    Face {
        /// A single supported base sign.
        sign: char,
        /// Zero for default, one through five for a hand.
        tone: u8,
    },
}

impl Reaction {
    /// A readable fallback in old clients and in notifications.
    pub fn text(self) -> String {
        match self {
            Self::Heart => "♥".into(),
            Self::GoodGame => "GG".into(),
            Self::Yes => "✓".into(),
            Self::Star => "★".into(),
            Self::Face { sign, tone } => super::compose::faces::show(sign, tone),
        }
    }
}

/// Additional context. References are only resolved in the same conversation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Attachment {
    /// Only card identities and quantities. No owner, deck ID, private notes
    /// or URLs can appear in the deck payload.
    Deck {
        /// A title only when its author chose to include it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// The canonical library format, absent on older messages.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        format: Option<String>,
        /// Main deck, including commanders.
        main: Vec<(u32, u16)>,
        /// Sideboard cards.
        side: Vec<(u32, u16)>,
        /// Commanders within the main deck.
        commanders: Vec<u32>,
    },
    /// A seated reference unless a sealed message also carries a spectator link.
    Replay {
        /// Hosted game ID.
        game: String,
        /// Jump to this turn once the local timeline exists.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        turn: Option<u32>,
        /// A visitor may only request the public projection.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        link: Option<Box<ReplayLink>>,
    },
    /// The original message's id. Its sender and text always come from local history.
    Reply {
        /// A message id.
        id: String,
    },
    /// A reaction to another visible message in this conversation.
    Reaction {
        /// A message id.
        id: String,
        /// The mark chosen by the author.
        mark: Reaction,
    },
    /// A table or a draft the author invites this reader to.
    Table(super::Invitation),
    /// A picture resolved locally by the reader. No path or image data.
    Card {
        /// Identity in the append-only registry.
        card: u32,
        /// Optional exact edition.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        print: Option<super::BodyPrint>,
    },
    /// An opaque number, never bytes or a file name.
    Sticker {
        /// A local catalogue entry. An unknown number leaves the bracketed word.
        id: u32,
    },
    /// A sealed file carried by Central's private chat.
    Media(Box<super::media::Media>),
    /// Its author rang in this conversation and nobody took the call
    /// ([`super::missed`]).
    MissedCall {
        /// It was a video call.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        film: bool,
    },
}

impl Attachment {
    /// Resolve a quote only if the player can read the original. Never copy
    /// a sender or excerpt from the referring message's untrusted body.
    pub fn original<'a>(&self, machine: &'a Social, conv: &ConvId) -> Option<&'a ChatLine> {
        let id = match self {
            Self::Deck { .. }
            | Self::Replay { .. }
            | Self::Table(_)
            | Self::Card { .. }
            | Self::Sticker { .. }
            | Self::Media(_)
            | Self::MissedCall { .. } => {
                return None;
            }
            Self::Reply { id } | Self::Reaction { id, .. } => id,
        };
        machine
            .conversation(conv)?
            .line(id)
            .filter(|line| !line.hidden && line.body().is_some() && line.state == LineState::Final)
    }

    pub(super) fn valid(&self) -> bool {
        match self {
            Self::Replay { game, turn, link } => {
                baylee_protocol::social::valid_uuid(game)
                    && turn.is_none_or(|t| (1..=9999).contains(&t))
                    && link
                        .as_ref()
                        .is_none_or(|l| sealing::uuid_ms(&l.id).is_some())
            }
            Self::Deck {
                name,
                format,
                main,
                side,
                commanders,
            } => {
                !main.is_empty()
                    && name.as_deref().is_none_or(|s| {
                        !s.trim().is_empty()
                            && s.chars().count() <= 60
                            && !super::text::needs_cleaning(s)
                            && !s.chars().any(char::is_control)
                    })
                    && format.as_deref().is_none_or(|s| {
                        !s.is_empty()
                            && s.len() <= 32
                            && s.bytes()
                                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
                    })
                    && main.len() + side.len() <= 240
                    && main.iter().chain(side).all(|(_, n)| (1..=999).contains(n))
                    && commanders.len() <= 2
                    && (commanders.len() < 2 || commanders[0] != commanders[1])
                    && commanders
                        .iter()
                        .all(|commander| main.iter().any(|(id, _)| id == commander))
            }
            Self::Reaction {
                id,
                mark: Reaction::Face { sign, tone },
            } => sealing::uuid_ms(id).is_some() && super::compose::faces::valid(*sign, *tone),
            Self::Reply { id } | Self::Reaction { id, .. } => sealing::uuid_ms(id).is_some(),
            Self::Table(to) => to.valid(),
            Self::Media(file) => file.valid(),
            Self::MissedCall { .. } => true,
            Self::Sticker { id } => (1..=0x00ff_ffff).contains(id),
            Self::Card { card, print } => {
                baylee_cards::by_index(baylee_core::ids::CardIndex::new(*card)).is_some()
                    && print.as_ref().is_none_or(super::BodyPrint::valid)
            }
        }
    }
}

/// Ignore unknown extensions, preserving ordinary text for forward compatibility.
pub(super) fn decode<'de, D: serde::Deserializer<'de>>(
    de: D,
) -> Result<Option<Attachment>, D::Error> {
    let value = serde_json::Value::deserialize(de)?;
    Ok(serde_json::from_value::<Attachment>(value)
        .ok()
        .filter(Attachment::valid))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::social::Body;

    #[test]
    fn older_deck_metadata_and_every_snapshot_bound() {
        let value = serde_json::json!({"text":"list","attachment":{"kind":"deck","main":[[17,1]],"side":[],"commanders":[]}});
        let old: Body = serde_json::from_value(value).unwrap();
        assert!(matches!(
            old.attachment,
            Some(Attachment::Deck {
                name: None,
                format: None,
                ..
            })
        ));
        let deck = |rows, n, title: usize, format: &str| Attachment::Deck {
            name: Some("猫".repeat(title)),
            format: Some(format.to_owned()),
            main: vec![(17, n); rows],
            side: Vec::new(),
            commanders: vec![],
        };
        assert!(deck(240, 999, 60, "modern").valid());
        assert!(!deck(241, 1, 1, "modern").valid());
        assert!(!deck(240, 1000, 1, "modern").valid());
        assert!(!deck(0, 1, 1, "modern").valid());
        assert!(!deck(1, 1, 61, "modern").valid());
        assert!(!deck(1, 1, 1, "../record").valid());
        assert!(!deck(1, 1, 1, &"a".repeat(33)).valid());
        let mut b = Body {
            attachment: Some(deck(240, 999, 60, "modern")),
            ..Body::default()
        };
        let spare = baylee_protocol::social::MAX_BODY_BYTES - serde_json::to_vec(&b).unwrap().len();
        b.text = "a".repeat(spare);
        assert!(b.fits_chat());
        b.text.push('b');
        assert!(!b.fits_chat());
    }

    #[test]
    fn an_older_reader_keeps_a_card_caption_and_ignores_the_unknown_kind() {
        #[derive(Deserialize)]
        struct PreviousBody {
            text: String,
            attachment: serde_json::Value,
        }
        #[derive(Deserialize)]
        #[serde(tag = "kind", rename_all = "snake_case")]
        enum Previous {
            Deck,
            Replay,
            Reaction,
            Reply,
            Table,
        }
        let card = baylee_cards::all().next().unwrap();
        let b = Body {
            text: format!("[{}]", card.name()),
            attachment: Some(Attachment::Card {
                card: card.index.get(),
                print: None,
            }),
            ..Body::default()
        };
        let old: PreviousBody = serde_json::from_value(serde_json::to_value(&b).unwrap()).unwrap();
        assert_eq!(old.text, b.text);
        assert!(serde_json::from_value::<Previous>(old.attachment).is_err());
    }

    #[test]
    fn replay_links_require_an_exact_secret_size_and_bounded_turn() {
        #[derive(Deserialize)]
        struct Previous {
            game: String,
        }
        let game = "01901234-abcd-7abc-8000-0123456789ab";
        let make = |turn: u32, n: usize| {
            let body:Body=serde_json::from_value(serde_json::json!({"text":"replay","attachment":{
                "kind":"replay","game":game,"turn":turn,"link":{"id":game,"origin":vec![4;32],"secret":vec![3;n]}}})).unwrap();
            body.attachment
        };
        for n in [0, 31, 33, 128] {
            assert!(make(1, n).is_none());
        }
        assert!(make(0, 32).is_none());
        assert!(make(10_000, 32).is_none());
        assert!(make(u32::MAX, 32).is_none());
        assert!(make(9999, 32).is_some());
        let new = make(1, 32).unwrap();
        assert!(!format!("{new:?}").contains("3, 3"));
        let previous: Previous =
            serde_json::from_value(serde_json::to_value(new).unwrap()).unwrap();
        assert_eq!(previous.game, game);
        let old: Attachment =
            serde_json::from_value(serde_json::json!({"kind":"replay","game":game})).unwrap();
        assert!(matches!(
            old,
            Attachment::Replay {
                turn: None,
                link: None,
                ..
            }
        ));
    }

    #[test]
    fn invalid_shares_never_reach_the_presenter() {
        for value in [
            serde_json::json!({"kind":"replay","game":"https://example.invalid"}),
            serde_json::json!({"kind":"replay","game":"../record"}),
            serde_json::json!({"kind":"card","card":u32::MAX}),
            serde_json::json!({"kind":"card","card":7,"print":{"scryfall_id":"../path","lang":"en"}}),
            serde_json::json!({"kind":"card","card":7,"print":{"scryfall_id":"2f40613b-1bde-4939-86ad-6bd40f9db0d6","lang":"en/../"}}),
            serde_json::json!({"kind":"deck","main":[[17,0]],"side":[],"commanders":[]}),
            serde_json::json!({"kind":"deck","main":[[17,1]],"side":[],"commanders":[22]}),
        ] {
            let body: Body =
                serde_json::from_value(serde_json::json!({"text":"test","attachment":value}))
                    .expect("text still readable");
            assert!(body.attachment.is_none());
        }
    }

    #[test]
    fn a_new_mark_keeps_the_sign_when_a_reader_only_knows_four_marks() {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum OldMark {
            Heart,
            GoodGame,
            Yes,
            Star,
        }
        let id = "01901234-abcd-7abc-8000-0123456789ab";
        let mark = Reaction::Face {
            sign: '👍',
            tone: 3,
        };
        let sent = Body {
            text: mark.text(),
            attachment: Some(Attachment::Reaction {
                id: id.to_owned(),
                mark,
            }),
            ..Body::default()
        };
        let json = serde_json::to_value(&sent).unwrap();
        assert!(serde_json::from_value::<OldMark>(json["attachment"]["mark"].clone()).is_err());
        assert_eq!(json["text"], "👍🏽");
        let before: Body = serde_json::from_value(
            serde_json::json!({"text":"♥","attachment":{"kind":"reaction","id":id,"mark":"heart"}}),
        )
        .unwrap();
        assert!(matches!(
            before.attachment,
            Some(Attachment::Reaction {
                mark: Reaction::Heart,
                ..
            })
        ));
        for (sign, tone) in [('👍', 6), ('a', 0), ('🐱', 2), ('\n', 0)] {
            let bad = serde_json::json!({"text":"?","attachment":{"kind":"reaction","id":id,"mark":{"face":{"sign":sign,"tone":tone}}}});
            assert!(
                serde_json::from_value::<Body>(bad)
                    .unwrap()
                    .attachment
                    .is_none()
            );
        }
    }

    #[test]
    fn a_sticker_never_selects_bytes_or_requires_a_new_reader() {
        #[derive(Deserialize)]
        struct Old {
            text: String,
        }
        let body = Body {
            text: "[Sun]".to_owned(),
            attachment: Some(Attachment::Sticker { id: 42 }),
            ..Body::default()
        };
        let value = serde_json::to_value(body).unwrap();
        assert_eq!(
            value["attachment"],
            serde_json::json!({"kind":"sticker","id":42})
        );
        assert_eq!(serde_json::from_value::<Old>(value).unwrap().text, "[Sun]");
        for id in [0, 0x0100_0000, u32::MAX] {
            let b: Body = serde_json::from_value(
                serde_json::json!({"text":"[Sun]","attachment":{"kind":"sticker","id":id}}),
            )
            .unwrap();
            assert!(b.attachment.is_none());
            assert_eq!(b.text, "[Sun]");
        }
    }

    #[test]
    fn unrecognised_or_malformed_context_is_plain_text() {
        for value in [
            serde_json::json!({"kind": "new_extension"}),
            serde_json::json!({"kind": "reply", "id": "local-5"}),
            serde_json::json!({"kind": "reaction", "mark": "other", "id": "garbage"}),
        ] {
            let body: Body = serde_json::from_value(serde_json::json!({
                "text": "fallback", "attachment": value,
            }))
            .unwrap();
            assert!(body.attachment.is_none());
            assert_eq!(body.text, "fallback");
        }
        assert_eq!(Reaction::Heart.text(), "♥");
    }
}
