//! Play adds a second section of copyable house decks to the common picker.
use super::{
    DecksPress, Field, Kit, LobbyState, Phrase, PlayPress, Press, Scrolled, orders, parts,
};
use crate::lobby::deck_picker::{self, Dialog};
use baylee_client_core::lobby::{DeckSummary, library::HouseDeck};
use bevy::prelude::*;

pub(super) fn picker(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    let lobby = &state.lobby;
    let query = lobby.field(Field::DeckSearch);
    let personal = deck_picker::filter_and_sort(
        lobby.decks(),
        lobby.staged_delete(),
        None,
        query,
        &state.deck_picker,
    );
    let mut tiles = Vec::with_capacity(personal.len());
    for index in personal {
        let tile = deck_picker::choice_card(
            commands,
            kit,
            &lobby.decks()[index],
            deck_picker::LeagueMark::recorded(state, &lobby.decks()[index], kit.lang()),
            lobby.selected() == Some(index),
            Press::Play(PlayPress::PickDeck(index)),
        );
        orders::item(commands, tile, &orders::PICKER, "tiles", tiles.len());
        tiles.push(tile);
    }

    // House decks honour the same query and colours. They are not selectable
    // ranked registrations and never enter the ranked picker.
    let house = lobby
        .library()
        .house
        .iter()
        .map(summary)
        .collect::<Vec<_>>();
    let mut shared = Vec::new();
    for index in deck_picker::filter_and_sort(&house, None, None, query, &state.deck_picker) {
        let tile = deck_picker::choice_card(
            commands,
            kit,
            &house[index],
            None,
            false,
            Press::Decks(DecksPress::AddAndUse(index)),
        );
        orders::item(
            commands,
            tile,
            &orders::PICKER,
            "tiles",
            tiles.len() + shared.len(),
        );
        shared.push(tile);
    }
    let mut extra = Vec::new();
    if !shared.is_empty() {
        extra.push(parts::caption(
            commands,
            kit,
            Phrase::ShellHouseDecks.text(kit.lang()),
        ));
        extra.push(deck_picker::choice_grid(commands, kit, &shared));
    }
    deck_picker::dialog(
        commands,
        root,
        state,
        kit,
        scrolled,
        Dialog {
            format: None,
            close: Press::Play(PlayPress::CloseSheet),
            tiles: &tiles,
            matches: tiles.len() + shared.len(),
            extra: &extra,
            footer: &[],
        },
    );
}

fn summary(deck: &HouseDeck) -> DeckSummary {
    DeckSummary {
        id: deck.id.clone(),
        name: deck.name.clone(),
        format: deck.format.clone(),
        copies: deck.copies,
        cards: deck.cards,
        identity: deck.identity.clone(),
        commanders: deck.commanders.clone(),
        leaders: deck.leaders.clone(),
        signature: deck.signature.clone(),
        blocked: deck.blocked.clone(),
        unplayable: deck.unplayable,
        ..default()
    }
}
