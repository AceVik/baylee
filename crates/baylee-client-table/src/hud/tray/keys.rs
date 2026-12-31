//! What the sheet says about its keys.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::prefs::Chord;

/// Which keys take a card, show it large and send the answer. They are the
/// dialog's own and no action of the key map: `Space` passes at the table and
/// `Enter` acts on the card under the pointer, so here both had to be something
/// that sends nothing by a slip (`docs/keyboard-map/zones.md` §"The zone
/// dialog").
#[must_use]
pub fn keys_hint(lang: Lang) -> String {
    let apple = crate::hud::preview_keys::apple_keyboard();
    let send = Chord {
        ctrl: !apple,
        meta: apple,
        ..Chord::key("Enter")
    };
    Phrase::BrowseKeysHint.fill(
        lang,
        &[
            &Chord::key("Enter").display(),
            &Chord::key("Space").display(),
            &send.display(),
        ],
    )
}

/// What a sheet that asks a question says about answering it.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct SaidKeys {
    /// Which keys take, show and send ([`keys_hint`]); none under a finger or
    /// a controller.
    pub hint: Option<String>,
    /// "None of them" was pressed once, and asks whether it is meant.
    pub none_asked: bool,
    /// Why the last press changed nothing, on a phone, where the dialog lies
    /// over the shelf that says it elsewhere.
    pub refused: Option<String>,
}

/// Whether the zone browser's `?` search syntax sheet is open.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct TraySyntax {
    /// Open under the search field, mutually exclusive with the gear's builder.
    pub open: bool,
}

/// Marker on the zone browser's `?` syntax help button.
#[derive(Component)]
pub struct TraySyntaxHelp;
