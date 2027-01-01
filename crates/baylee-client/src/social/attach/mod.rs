//! The composer's panel. What a press names is checked again on release.
pub(super) mod cards;
pub(crate) mod decks;
pub(super) mod faces;
mod loading;
mod panel;
pub(super) mod players;
pub(super) mod replays;
pub(super) mod stickers;
pub(super) mod view;
pub(super) use loading::Loading;
#[cfg(feature = "dev-control")]
pub(crate) mod scene;
pub(super) use panel::{Mounted, install};

use super::{ChatUi, Field, SocialHost, share, window};
use crate::lobby::LobbyState;
use baylee_client_core::social::{ChatPhrase, Intent, Social, SuggestItem, compose::Kind};
use baylee_protocol::social::Shown;
use bevy::input::keyboard::{Key, KeyboardInput};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Pick {
    kind: Kind,
    row: usize,
    label: String,
    stamp: u64,
    action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Action {
    Insert,
    Picture,
    Printing,
    Favorite,
}

/// How a result of a deck or a replay stands in the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Look {
    Row,
    Chip,
    Main,
}

fn offer(m: &Social) -> Option<String> {
    if !m.has_a_chair_to_offer() {
        return None;
    }
    let conv = m.target_conv(m.composer().target())?;
    let tag = conv.partner(&m.me().tag)?;
    let friend = m.contacts().friend(tag)?;
    (friend.presence.status != Shown::Offline).then(|| friend.person.handle.clone())
}

fn result(m: &Social, row: usize) -> Option<Pick> {
    let c = m.composer();
    let s = c.suggestions()?;
    let item = s.items.get(row)?;
    let label = c.suggestion_label(item)?.to_owned();
    let card = if let SuggestItem::Card(i) = item {
        let r = c.candidates().cards.get(*i)?;
        Some((
            r.card.get(),
            r.face,
            r.print.as_ref().map(|p| &p.scryfall_id),
        ))
    } else {
        None
    };
    let stamp = window::key_of(&(
        &m.me().gateway,
        &m.me().tag,
        c.target(),
        item,
        card,
        &s.reacting,
        s.caption.then(|| s.query.text()),
    ));
    Some(Pick {
        kind: s.kind,
        row,
        label,
        stamp,
        action: Action::Insert,
    })
}

pub(super) fn toggle(host: &mut SocialHost, ui: &mut ChatUi, lobby: Option<&LobbyState>) {
    if let Some(machine) = host.machine.as_mut()
        && machine.composer().suggestions().is_some()
        && ui.typing
    {
        machine.composer_mut().dismiss();
        ui.share = None;
    } else {
        open(host, ui, lobby, Kind::Card);
    }
}

pub(super) fn open(host: &mut SocialHost, ui: &mut ChatUi, lobby: Option<&LobbyState>, kind: Kind) {
    let Some(m) = host.machine.as_mut() else {
        return;
    };
    ui.history_find = None;
    ui.links = Loading::default();
    ui.walking = false;
    ui.typing = true;
    ui.field = Field::Composer;
    ui.decks = None;
    ui.stickers = None;
    if kind == Kind::Sticker {
        ui.share = None;
        let shelf = stickers::Shelf::open(
            m,
            lobby.map_or(baylee_client_core::Lang::En, |l| l.lobby.lang()),
        );
        m.composer_mut().browse(kind, Vec::new());
        m.composer_mut().shelve(shelf.choices());
        ui.stickers = Some(shelf);
        return;
    }
    if kind == Kind::Deck
        && let Some(lobby) = lobby
    {
        ui.share = None;
        if let Some(book) = decks::Book::open(m, lobby, None) {
            m.composer_mut().browse(kind, book.labels());
            ui.decks = Some(book);
        } else {
            m.composer_mut().browse(kind, Vec::new());
        }
        return;
    }
    ui.share = lobby
        .filter(|_| kind == Kind::Replay)
        .and_then(|l| share::Selection::open(m, l));
    let choices = if kind == Kind::Invitation {
        offer(m).into_iter().collect()
    } else {
        ui.share
            .as_ref()
            .map_or_else(Vec::new, share::Selection::labels)
    };
    m.composer_mut().browse(kind, choices);
    if ui.share.is_some() {
        ui.links.status = loading::Status::Waiting;
    }
}

pub(super) fn pick(
    host: &mut SocialHost,
    ui: &mut ChatUi,
    lobby: Option<&LobbyState>,
    pick: &Pick,
) {
    let Some(m) = host.machine.as_mut() else {
        return;
    };
    if ui.links.active()
        || result(m, pick.row)
            .map(|p| Pick {
                action: pick.action,
                ..p
            })
            .as_ref()
            != Some(pick)
    {
        return;
    }
    let Some(item) = m
        .composer()
        .suggestions()
        .and_then(|s| s.items.get(pick.row))
        .cloned()
    else {
        return;
    };
    ui.typing = true;
    ui.field = Field::Composer;
    match item {
        SuggestItem::Card(i) if pick.action == Action::Printing => m.composer_mut().cycle_print(i),
        SuggestItem::Card(_) if pick.action == Action::Picture => {
            if let Some(conv) = m.target_conv(m.composer().target())
                && let Some(body) = m.composer_mut().picture(pick.row)
            {
                host.act(Intent::Share(conv, body));
                ui.follow = true;
            } else {
                ui.hint = Some((ChatPhrase::SendNotAllowed, 0.));
            }
        }
        SuggestItem::Card(_) | SuggestItem::Player(_) => {
            if !m.composer_mut().choose(pick.row) {
                ui.hint = Some((ChatPhrase::SendTooLarge, 0.));
            }
        }
        SuggestItem::Choice(_) if pick.kind == Kind::Invitation => {
            if offer(m).as_ref() == Some(&pick.label)
                && let Some(tag) = baylee_client_core::social::tag_of(&pick.label)
            {
                m.composer_mut().dismiss();
                host.act(Intent::InviteToTable {
                    tag: tag.to_owned(),
                });
            } else {
                ui.hint = Some((ChatPhrase::SendStale, 0.));
            }
        }
        SuggestItem::Choice(index) if pick.kind == Kind::Deck => {
            if ui.decks.as_ref().is_some_and(|book| book.inspecting(index)) {
                ui.inspect = Some(pick.clone());
            } else if let Some(lobby) = lobby {
                decks::choose(host, ui, lobby, index);
            }
        }
        SuggestItem::Choice(index) if pick.kind == Kind::Sticker => {
            stickers::choose(host, ui, index, pick);
        }
        SuggestItem::Choice(index) if pick.kind == Kind::Face => {
            let key = m.composer().suggestions().and_then(|s| s.reacting.clone());
            if let Some(key) = key
                && let Some(mark) = m.composer_mut().reaction(index)
            {
                m.composer_mut().dismiss();
                host.act(Intent::React(key, mark));
            } else if !m.composer_mut().choose(pick.row) {
                ui.hint = Some((ChatPhrase::SendTooLarge, 0.));
            }
        }
        SuggestItem::Choice(index) => {
            if let Some(lobby) = lobby {
                replays::choose(index, host, lobby, ui);
            }
        }
    }
}

pub(super) fn key(
    host: &mut SocialHost,
    ui: &mut ChatUi,
    lobby: Option<&LobbyState>,
    key: &KeyboardInput,
    command: bool,
    shift: bool,
) -> bool {
    let Some(m) = host.machine() else {
        return false;
    };
    if key.logical_key == Key::Space && (command || key.text.is_none()) {
        if shift {
            open(host, ui, lobby, Kind::Face);
        } else {
            toggle(host, ui, lobby);
        }
        return true;
    }
    let Some(s) = m.composer().suggestions() else {
        return false;
    };
    match key.logical_key {
        Key::Tab if !command => {
            if s.reacting.is_some() {
                return true;
            }
            let kind = s.kind.next(!shift, offer(m).is_some());
            open(host, ui, lobby, kind);
        }
        Key::Enter => {
            if !key.repeat
                && let Some(mut chosen) = result(m, s.highlight)
            {
                let keep = command && s.kind == Kind::Card;
                let query = s.query.text().to_owned();
                if shift && s.kind == Kind::Card {
                    chosen.action = Action::Picture;
                }
                if command && s.kind == Kind::Sticker {
                    chosen.action = Action::Favorite;
                }
                pick(host, ui, lobby, &chosen);
                if keep
                    && let Some(m) = host
                        .machine
                        .as_mut()
                        .filter(|m| m.composer().suggestions().is_none())
                {
                    let c = m.composer_mut();
                    c.browse(Kind::Card, Vec::new());
                    c.typed(&query);
                }
            }
        }
        Key::ArrowRight if (shift || command) && s.kind == Kind::Card => {
            if let Some(mut chosen) = result(m, s.highlight) {
                chosen.action = Action::Printing;
                pick(host, ui, lobby, &chosen);
            }
        }
        Key::ArrowRight if (shift || command) && s.kind == Kind::Sticker => {
            if let Some(mut chosen) = result(m, s.highlight) {
                chosen.action = Action::Favorite;
                pick(host, ui, lobby, &chosen);
            }
        }
        _ => return false,
    }
    true
}
