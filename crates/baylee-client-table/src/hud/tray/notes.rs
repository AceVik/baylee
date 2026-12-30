//! What is said of a card beside its name, its cost and its type.

#[allow(clippy::wildcard_imports)] // the tray's own vocabulary
use super::*;

/// What only an administrator reads on a row: a card's place in its library
/// from the top, or that it lies face down.
pub(super) fn secret_words(lang: Lang, row: &BrowseRow) -> Option<String> {
    let secret = row.secret?;
    match secret.depth {
        Some(depth) => Some(format!("#{depth}")),
        None => secret
            .face_down
            .then(|| Phrase::CardFaceDown.text(lang).to_string()),
    }
}

/// How often a card was found before: "3×", in every language.
pub(super) fn often_words(times: u16) -> String {
    format!("{times}×")
}

/// What is said of a card beside its name, cost and type.
pub(super) struct Note {
    words: String,
    /// The symbol the words count.
    symbol: Option<baylee_client_core::manapip::Pip>,
}

/// The one thing to be said of a card that its pile's heading, its name and
/// its type line do not say: how often it was found before, how deep it lies,
/// what it is worth to a price paid in symbols, how long it stays suspended.
///
/// A token says that it is one: a graveyard holds cards and tokens together,
/// and a token ceases to exist the next time state-based actions are checked
/// (CR 111.7), so a row that looked like a card would invite a player to plan
/// around something already gone.
///
/// The pile is not said here. A list of several is headed pile by pile
/// ([`super::rows::spawn_run_head`]), and one alone is named in the dialog's head.
pub(super) fn note_of(lang: Lang, row: &BrowseRow) -> Option<Note> {
    let plain = |words| Note {
        words,
        symbol: None,
    };
    if let Some(times) = row.often {
        return Some(plain(often_words(times)));
    }
    if let Some(words) = secret_words(lang, row) {
        return Some(plain(words));
    }
    if row.token {
        return Some(plain(Phrase::IsToken.text(lang).to_string()));
    }
    if let Some((color, symbols)) = row.symbols {
        return Some(Note {
            words: symbols.to_string(),
            symbol: Some(baylee_client_core::manapip::of_color(color)),
        });
    }
    let time = row.time?;
    Some(plain(
        Phrase::TraySuspended.fill(lang, &[&time.to_string()]),
    ))
}

/// A row's note as a bordered word, or the room it would take, so that the
/// type lines stand in one column.
pub(super) fn spawn_note(commands: &mut Commands, fonts: &UiFonts, note: Option<Note>) -> Entity {
    let badge = commands
        .spawn((
            Node {
                width: px(TRAY_BADGE_W * super::letters(TRAY_BADGE_SIZE) / TRAY_BADGE_SIZE),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(3),
                padding: UiRect::horizontal(px(5)),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                flex_shrink: 0.0,
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(if note.is_some() {
                palette::DIALOG_LINE
            } else {
                Color::NONE
            }),
            Pickable::IGNORE,
        ))
        .id();
    let Some(note) = note else { return badge };
    let (size, ink) = if note.symbol.is_some() {
        (super::letters(TRAY_TYPE_SIZE), palette::DIALOG_INK)
    } else {
        (super::letters(TRAY_BADGE_SIZE), palette::DIALOG_SOFT)
    };
    let text = dialog_text(commands, fonts, &note.words, size, ink);
    commands.entity(badge).add_child(text);
    if let Some(symbol) = note.symbol {
        let pip = crate::manaui::spawn_pip(commands, fonts, symbol, super::letters(TRAY_TYPE_SIZE));
        commands.entity(badge).add_child(pip);
    }
    badge
}
