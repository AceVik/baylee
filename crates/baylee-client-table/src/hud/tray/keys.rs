//! What the sheet says about its keys.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// What the footer of a sheet holding a question says about its keys, from
/// the player's own key map: the confirm key ticks the focused row and the
/// primary key sends what is ticked (`docs/keyboard-map.md` §"The sheet a
/// question opened"). A library search un-ticked Sol Ring on `Space` where
/// the player meant to confirm it, and nothing on the dialog had said which
/// key does which (QA 06.12.2026, #4). `None` with either key unbound.
#[must_use]
pub fn keys_hint(prefs: &crate::prefs::Prefs, lang: Lang) -> Option<String> {
    let cap = |action| {
        prefs
            .keymap()
            .chords(action)
            .first()
            .map(baylee_client_core::prefs::Chord::display)
    };
    let tick = cap(baylee_client_core::prefs::Action::Confirm)?;
    let send = cap(baylee_client_core::prefs::Action::Primary)?;
    Some(Phrase::BrowseKeysHint.fill(lang, &[&tick, &send]))
}

/// The keys a sheet that asks a question names in its footer.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct SaidKeys {
    /// Which key ticks and which sends ([`keys_hint`]).
    pub hint: Option<String>,
    /// What takes none of the cards ([`none_keys`]).
    pub none: Option<String>,
    /// That button was pressed once, and asks whether it is meant.
    pub none_asked: bool,
}

/// The key on the button that takes none of the cards. While the filter box
/// holds the caret that key is a letter of a card's name, so the one that
/// leaves the box is named before it: a player who pressed `N` had an `n` in
/// the box and a question that stood. With a card ticked that key sends it,
/// so there the button names none.
#[must_use]
pub fn none_keys(prefs: &crate::prefs::Prefs, typing: bool, ticked: bool) -> Option<String> {
    let cap = |action| {
        prefs
            .keymap()
            .chords(action)
            .first()
            .map(baylee_client_core::prefs::Chord::display)
    };
    let none = cap(baylee_client_core::prefs::Action::AnswerNo)?;
    if !typing {
        return Some(none);
    }
    if ticked {
        return None;
    }
    // The box is left with `Enter`, whatever the primary key is bound to.
    let leave = baylee_client_core::prefs::Chord::key("Enter").display();
    Some(format!("{leave}, {none}"))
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
