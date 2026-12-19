use baylee_core::mcp::{Icon, Profile};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Empty {}

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Import {
    /// Up to 250 cards. Use one count and English card name per line,
    /// with Commander, Deck and Sideboard section headers as needed.
    /// Baylee, Moxfield text, JSON and YAML exports also work.
    pub document: String,
    /// Optional name overriding the document name. Up to 64 UTF-8 bytes.
    pub name: Option<String>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Select {
    /// An imported deck ID or `template:<name>` from `seat_setup.templates`.
    pub deck_id: String,
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
enum IconInput {
    Diamond,
    Star,
    Circle,
    Triangle,
    Square,
}

#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProfileInput {
    /// Your display name, up to 24 ASCII letters, digits, spaces, dots, underscores or hyphens.
    /// Omit this to use just the assigned seat label.
    name: Option<String>,
    /// Omit this for a text-only seat label.
    icon: Option<IconInput>,
}

impl From<ProfileInput> for Profile {
    fn from(input: ProfileInput) -> Self {
        Self {
            name: input.name,
            icon: input.icon.map(|icon| match icon {
                IconInput::Diamond => Icon::Diamond,
                IconInput::Star => Icon::Star,
                IconInput::Circle => Icon::Circle,
                IconInput::Triangle => Icon::Triangle,
                IconInput::Square => Icon::Square,
            }),
        }
    }
}
