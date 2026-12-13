//! Optional metadata in the existing authenticated message body. Older
//! clients still get ordinary text. No quoted text, sender, key material,
//! private identifiers, file paths or gateway addresses cross this boundary.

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
}

impl Attachment {
    /// Resolve a quote only if the player can read the original. Never copy
    /// a sender or excerpt from the referring message's untrusted body.
    pub fn original<'a>(&self, machine: &'a Social, conv: &ConvId) -> Option<&'a ChatLine> {
        let id = match self {
            Self::Reply { id } | Self::Reaction { id, .. } => id,
        };
        machine
            .conversation(conv)?
            .line(id)
            .filter(|line| !line.hidden && line.body().is_some() && line.state == LineState::Final)
    }

    fn valid(&self) -> bool {
        match self {
            Self::Reply { id } | Self::Reaction { id, .. } => sealing::uuid_ms(id).is_some(),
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
