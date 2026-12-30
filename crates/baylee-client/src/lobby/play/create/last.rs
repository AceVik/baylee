//! "Same as last time": the table this device opened last, kept in its
//! settings, and the press in the page's head that brings it back.
#[allow(clippy::wildcard_imports)]
use super::*;

/// The press, on a new table that is not yet that one.
pub(super) fn button(
    commands: &mut Commands,
    kit: Kit,
    state: &LobbyState,
    draft: &TableDraft,
) -> Option<Entity> {
    let last = state.play.last_table.as_ref()?;
    let same = |now: &TableDraft| TableDraft {
        wished: client_core::lobby::play::Wished::default(),
        ..now.clone()
    };
    if state.lobby.like_last(last) == same(draft) {
        return None;
    }
    let button = controls::button_with_icon(
        commands,
        kit,
        crate::hud::glyph::HISTORY,
        Phrase::CreateAgain.text(kit.lang()),
        Weight::Ghost,
        Live::Yes,
        None,
        Press::Play(PlayPress::Again),
    );
    orders::stop(commands, button, &orders::CREATE, "again");
    Some(button)
}

/// Reads the last table from the settings once, and writes every later one
/// there.
pub(in crate::lobby) fn keep(
    mut state: ResMut<LobbyState>,
    settings: Option<ResMut<crate::settings::ClientSettings>>,
    mut read: Local<bool>,
) {
    let Some(mut settings) = settings else {
        return;
    };
    if !std::mem::replace(&mut *read, true) {
        let play = &mut state.bypass_change_detection().play;
        if play.last_table.is_none() {
            play.last_table.clone_from(&settings.last_table);
        }
    }
    if state.play.last_table.is_some() && state.play.last_table != settings.last_table {
        settings.last_table.clone_from(&state.play.last_table);
        settings.save();
    }
}
