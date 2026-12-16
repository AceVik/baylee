//! Ephemeral Adventure messages. The sender is authenticated by the gateway.
//! A private message addresses a public character ID.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Maximum number of Unicode scalar values in one single-line message.
pub const CHAT_LIMIT: usize = 240;

/// Audiences are evaluated at send time. There is no history service.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatChannel {
    /// Currently exploring the sender's region.
    #[default]
    Zone,
    /// Current party, even across a region boundary.
    Party,
    /// Online members of this character's persistent guild.
    Guild,
    /// One other active character in the same realm, across regions.
    Whisper(Uuid),
}

impl ChatChannel {
    /// Private destinations are character IDs, which are always `UUIDv7`.
    #[must_use]
    pub fn valid(self) -> bool {
        match self {
            Self::Whisper(target) => target.get_version_num() == 7,
            _ => true,
        }
    }
}

/// Plain text only. Reject hard line breaks, directional overrides, invisible
/// separators and controls that could make one line look like multiple authors.
#[must_use]
pub fn valid_chat(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= CHAT_LIMIT * 4
        && text.trim() == text
        && text.chars().count() <= CHAT_LIMIT
        && !text.chars().any(|c| {
            c.is_control()
                || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
}

/// Live projection. The public tag distinguishes duplicate display names and
/// lets the desktop apply Central blocks without disclosing them to a realm.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatMessage {
    /// Audience selected by the sender.
    pub channel: ChatChannel,
    /// Public avatar ID in the current roster.
    pub author: Uuid,
    /// Display name at admission.
    pub name: String,
    /// Canonical public discriminator, without the leading hash.
    pub tag: String,
    /// Render as text only.
    pub text: String,
}

impl ChatMessage {
    /// Validate before the message can enter a client transcript.
    #[must_use]
    pub fn valid(&self) -> bool {
        self.author.get_version_num() == 7
            && self.channel.valid()
            && self.channel != ChatChannel::Whisper(self.author)
            && self.name.len() <= 128
            && !self.name.contains('#')
            && valid_chat(&self.name)
            && (4..=8).contains(&self.tag.len())
            && i32::from_str_radix(&self.tag, 16)
                .is_ok_and(|tag| tag > 0 && format!("{tag:04x}") == self.tag)
            && valid_chat(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, Event, MAX_CLIENT};

    #[test]
    fn chat_is_single_line_and_does_not_accept_an_author() {
        for text in [
            "",
            " ",
            " x",
            "x ",
            "a\nb",
            "a\rb",
            "a\u{2028}b",
            "\u{202e}X",
            "\u{0}",
        ] {
            assert!(!valid_chat(text));
        }
        assert!(!valid_chat(&"ä".repeat(CHAT_LIMIT + 1)));
        let text = "🍎".repeat(CHAT_LIMIT);
        assert!(valid_chat(&text));
        let command = Command::Chat {
            channel: ChatChannel::Zone,
            text: text.clone(),
        };
        assert!(serde_json::to_vec(&command).unwrap().len() <= MAX_CLIENT);
        let forged = r#"{"Chat":{"channel":"Party","text":"Halt","name":"Admin"}}"#;
        assert!(serde_json::from_str::<Command>(forged).is_err());
        let mut message = ChatMessage {
            channel: ChatChannel::Party,
            author: Uuid::now_v7(),
            name: "Jan".into(),
            tag: "00a1".into(),
            text,
        };
        assert!(Event::Chat(message.clone()).valid());
        for tag in ["00A1", "000a1", "0000", "0001\n", "a1"] {
            message.tag = tag.into();
            assert!(!Event::Chat(message.clone()).valid());
        }
    }

    #[test]
    fn whisper_has_a_public_character_destination_and_cannot_address_itself() {
        let destination = Uuid::now_v7();
        let mut line = ChatMessage {
            channel: ChatChannel::Whisper(destination),
            author: Uuid::now_v7(),
            name: "Jan".into(),
            tag: "00a1".into(),
            text: "Hello".into(),
        };
        assert!(line.valid());
        line.channel = ChatChannel::Whisper(line.author);
        assert!(!line.valid());
        line.channel = ChatChannel::Whisper(Uuid::nil());
        assert!(!line.valid());
    }
}
