use super::{Action, Batch, BuildField, BuildPress, LobbyState, Nav, Zone, act, move_nav};
use crate::lobby::{Mailbox, http};
use baylee_client_core::deckbuilder::board::Direction;
use bevy::{input::keyboard::KeyboardInput, prelude::*};

pub(crate) fn key_press(
    state: &mut ResMut<LobbyState>,
    codes: &ButtonInput<KeyCode>,
    key: &KeyboardInput,
    mailbox: &Mailbox,
) -> bool {
    if state.lobby.builder().limited().is_some() || state.lobby.builder().transfer().is_some() {
        return false;
    }
    let ctrl = codes.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    let shift = codes.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let board = &state.build.board;
    let action = match key.key_code {
        KeyCode::KeyZ if ctrl => Action::History(shift),
        KeyCode::KeyY if ctrl => Action::History(true),
        _ if state.build.nav == Nav::Field && !(ctrl && key.key_code == KeyCode::KeyF) => {
            return false;
        }
        KeyCode::KeyV if !ctrl => Action::View(!board.active),
        KeyCode::KeyA if board.active && !ctrl => Action::Tray,
        _ if !board.active => return false,
        KeyCode::KeyF if ctrl => {
            state.lobby.builder_mut().focus_on(BuildField::DeckSearch);
            move_nav(state, Nav::Field);
            return true;
        }
        _ if !matches!(state.build.nav, Nav::Deck(_)) => return false,
        code => {
            let Some(action) = on_card(state, code, shift) else {
                return true;
            };
            action
        }
    };
    if key.repeat && !matches!(action, Action::More(_) | Action::Less(_)) {
        return true;
    }
    match act(state, action) {
        Some(BuildPress::InspectRow(row)) => {
            state.build.window_back = false;
            let zone = state.lobby.builder().zone();
            let request = state.lobby.builder_mut().inspect_row(row, zone);
            http::dispatch(state, mailbox, request);
        }
        Some(BuildPress::FocusBuild(field)) => {
            state.lobby.builder_mut().focus_on(field);
            move_nav(state, Nav::Field);
        }
        Some(BuildPress::AddRow(row)) => {
            let deck = state.lobby.builder_mut();
            let zone = deck.zone();
            if let Some(entry) = deck.entries(zone).get(row).cloned() {
                deck.add_print(entry.slot, zone, entry.print);
            }
        }
        Some(BuildPress::RemoveRow(row)) => {
            let deck = state.lobby.builder_mut();
            deck.remove_at(row, deck.zone());
        }
        _ => {}
    }
    true
}
fn on_card(state: &mut ResMut<LobbyState>, code: KeyCode, shift: bool) -> Option<Action> {
    let board = &state.build.board;
    let from = board.selection.cursor;
    let layout = if from.is_some_and(|c| c.zone == Zone::Side) && board.side {
        &board.side_layout
    } else {
        &board.main_layout
    };
    let first = layout.places.first()?.card;
    let card = from
        .filter(|c| layout.places.iter().any(|p| p.card == *c))
        .unwrap_or(first);
    let dir = match code {
        KeyCode::ArrowLeft => Some(Direction::Left),
        KeyCode::ArrowRight => Some(Direction::Right),
        KeyCode::ArrowDown => Some(Direction::Down),
        KeyCode::ArrowUp => Some(Direction::Up),
        _ => None,
    };
    if let Some(dir) = dir {
        let to = if from.is_none() {
            Some(first)
        } else {
            layout.neighbour(card, dir)
        }
        .or_else(|| match (dir, card.zone) {
            (Direction::Down, Zone::Main) if board.side => {
                board.side_layout.places.first().map(|p| p.card)
            }
            (Direction::Up, Zone::Side) => board.main_layout.places.first().map(|p| p.card),
            _ => None,
        });
        if let Some(to) = to {
            if board.multi {
                state.build.board.selection.cursor = Some(to);
                let i = state
                    .build
                    .board
                    .main_layout
                    .places
                    .iter()
                    .chain(&state.build.board.side_layout.places)
                    .position(|p| p.card == to)
                    .unwrap_or_default();
                move_nav(state, Nav::Deck(i));
            } else {
                act(
                    state,
                    if shift {
                        Action::Range(to)
                    } else {
                        Action::Select(to)
                    },
                );
            }
            state.build.board.reveal = Some(to);
        }
        return None;
    }
    Some(match code {
        KeyCode::Enter | KeyCode::F10 if shift => Action::Menu(card),
        KeyCode::Enter if board.multi => Action::Toggle(card),
        KeyCode::Enter | KeyCode::Space => Action::Open(card),
        KeyCode::Delete if shift || board.selection.cards.len() > 1 => {
            if board.selection.cards.is_empty() {
                state.build.board.selection.press(&[], card, false, false);
            }
            Action::Batch(Batch::Remove)
        }
        KeyCode::Delete | KeyCode::Minus | KeyCode::NumpadSubtract => Action::Less(card),
        KeyCode::Equal | KeyCode::NumpadAdd => Action::More(card),
        KeyCode::ContextMenu => Action::Menu(card),
        _ => return None,
    })
}
