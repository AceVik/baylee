//! Optional metadata in the existing authenticated message body. Older
//! clients still get ordinary text. No quoted text, sender, key material,
//! account credentials or file paths cross this boundary. A table's invitation
//! alone names a gateway, and may carry that table's password
//! ([`super::invitation`]).

use super::{ChatLine, ConvId, LineState, Social, sealing};
use serde::{Deserialize, Serialize};

/// A short reaction, rendered with the client's bundled icon font.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
}

impl Reaction {
    /// A readable fallback in old clients and in notifications.
    pub fn text(self) -> &'static str {
        match self {
            Self::Heart => "♥",
            Self::GoodGame => "GG",
            Self::Yes => "✓",
            Self::Star => "★",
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
        /// Main deck, including commanders.
        main: Vec<(u32, u16)>,
        /// Sideboard cards.
        side: Vec<(u32, u16)>,
        /// Commanders within the main deck.
        commanders: Vec<u32>,
    },
    /// A reference, not a capability. A viewer still needs the game in
    /// their own authenticated library on the active gateway.
    Replay {
        /// Hosted game ID.
        game: String,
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
}

impl Attachment {
    /// Resolve a quote only if the player can read the original. Never copy
    /// a sender or excerpt from the referring message's untrusted body.
    pub fn original<'a>(&self, machine: &'a Social, conv: &ConvId) -> Option<&'a ChatLine> {
        let id = match self {
            Self::Deck { .. } | Self::Replay { .. } | Self::Table(_) => return None,
            Self::Reply { id } | Self::Reaction { id, .. } => id,
        };
        machine
            .conversation(conv)?
            .line(id)
            .filter(|line| !line.hidden && line.body().is_some() && line.state == LineState::Final)
    }

    pub(super) fn valid(&self) -> bool {
        match self {
            Self::Replay { game } => baylee_protocol::social::valid_uuid(game),
            Self::Deck {
                main,
                side,
                commanders,
            } => {
                !main.is_empty()
                    && main.len() + side.len() <= 240
                    && main.iter().chain(side).all(|(_, n)| (1..=999).contains(n))
                    && commanders.len() <= 2
                    && (commanders.len() < 2 || commanders[0] != commanders[1])
                    && commanders
                        .iter()
                        .all(|commander| main.iter().any(|(id, _)| id == commander))
            }
            Self::Reply { id } | Self::Reaction { id, .. } => sealing::uuid_ms(id).is_some(),
            Self::Table(to) => to.valid(),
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
    fn invalid_shares_never_reach_the_presenter() {
        for value in [
            serde_json::json!({"kind":"replay","game":"https://example.invalid"}),
            serde_json::json!({"kind":"replay","game":"../record"}),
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
