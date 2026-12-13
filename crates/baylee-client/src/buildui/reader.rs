//! A deliberate tap opens the resolved print and the same Oracle panel as
//! the editor. The deck, replacement choice and search stay out of reach.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::{preview::editions, print_mark, thumbnails};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use baylee_client_core::deckbuilder::transfer::CardRead;
use baylee_client_core::{Screen, deckbuilder::Door};

/// In the room, the row door only inspects a card. Applying a printing
/// to an existing permanent always uses the picture door.
pub(crate) fn room_slot(state: &LobbyState) -> Option<usize> {
    let picker = state.lobby.builder().picker()?;
    (matches!(state.lobby.screen(), Screen::Table) && picker.door() == Door::Row)
        .then(|| picker.slot())
}

pub(super) fn show(c: &mut Commands, parent: Entity, env: &Env, reading: CardRead) {
    draw(c, parent, env, reading.slot, Some(reading));
}

pub(crate) fn preset(c: &mut Commands, parent: Entity, env: &Env, slot: usize) {
    draw(c, parent, env, slot, None);
}

fn picture(c: &mut Commands, kit: Kit, art: &crate::lobby::HoverCard, back: bool) -> Entity {
    let width = if kit.m.frame == Frame::Phone {
        170.0
    } else {
        246.0
    };
    let panel = c
        .spawn((
            Node {
                width: px_fixed(width),
                height: px_fixed(width / baylee_client_core::layout::CARD_ASPECT),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(px_fixed(10.0)),
                ..default()
            },
            art.clone(),
            surfaces::elevation_card(),
            Pickable::IGNORE,
        ))
        .id();
    thumbnails::reading(c, panel, art, back);
    panel
}

fn draw(c: &mut Commands, parent: Entity, env: &Env, slot: usize, import: Option<CardRead>) {
    let kit = crate::lobby::table_sheet(crate::lobby::table_controls(env.kit));
    let lang = env.lang();
    let deck = env.deck();
    let (back, close, flip, title) = if let Some(reading) = import {
        (
            reading.back,
            BuildPress::ImportReadClose,
            BuildPress::ImportFlip,
            Phrase::ImportTitle,
        )
    } else {
        (
            env.ui().window_back,
            BuildPress::PickerClose,
            BuildPress::WindowFlip,
            Phrase::RoomBoard,
        )
    };
    let close = Press::Build(close);
    let mut header = SheetHeader::new(title.text(lang)).close(close);
    let mut body = Vec::new();
    let mut foot = Vec::new();
    let label;
    if let Some(card) = deck.card(slot) {
        header = SheetHeader::new(&card.name).icon('\u{f00e}').close(close);
        let print = import
            .and_then(|reading| reading.row)
            .and_then(|at| deck.import_review()?.rows().get(at))
            .filter(|row| row.slot == Some(slot))
            .map(|row| row.card.row().print)
            .filter(|choice| !choice.is_empty());
        if let Some(choice) = &print {
            label = print_mark(choice);
            if !label.is_empty() {
                header = header.meta(&label);
            }
        }
        let art = print_hover(deck, card, print.as_ref(), lang);
        let oracle = cardwindow::oracle(c, kit, card);
        if art.url.is_some() && !env.ui().reads_text {
            let picture = picture(c, kit, &art, back);
            if let Some(choice) = &print {
                editions::track_reader(c, picture, slot, choice, back);
            }
            if art.back_url.is_some() {
                foot.push(controls::button(
                    c,
                    kit,
                    Phrase::CardFlip.text(lang),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    Press::Build(flip),
                ));
            }
            c.entity(oracle).entry::<Node>().and_modify(|mut node| {
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
                node.min_width = px(0);
            });
            let pane = line(c, kit, &[picture, oracle]);
            c.entity(pane)
                .entry::<Node>()
                .and_modify(|mut node| node.align_items = AlignItems::FlexStart);
            body.push(pane);
        } else {
            body.push(oracle);
        }
    }
    foot.push(controls::button(
        c,
        kit,
        Phrase::Back.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        close,
    ));
    let sheet = surfaces::sheet_box_headed(c, kit, SheetWidth::Large, header, &body, &foot, ());
    c.entity(sheet)
        .insert(Press::Build(BuildPress::TransferNothing));
    let shade = surfaces::scrim(c, kit, tokens::z::SHEET + 1, close, sheet);
    c.entity(parent).add_child(shade);
}
