//! A deliberate tap opens the resolved print and the same Oracle panel as
//! the editor. The deck, replacement choice and search stay out of reach.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::{preview::editions, print_mark, thumbnails};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use baylee_client_core::deckbuilder::transfer::CardRead;

pub(super) fn show(c: &mut Commands, parent: Entity, env: &Env, reading: CardRead) {
    let kit = env.kit;
    let lang = env.lang();
    let deck = env.deck();
    let close = Press::Build(BuildPress::ImportReadClose);
    let mut header = SheetHeader::new(Phrase::ImportTitle.text(lang)).close(close);
    let mut body = Vec::new();
    let mut foot = Vec::new();
    let label;
    if let Some(card) = deck.card(reading.slot) {
        header = SheetHeader::new(&card.name).icon('\u{f00e}').close(close);
        let print = reading
            .row
            .and_then(|at| deck.import_review()?.rows().get(at))
            .filter(|row| row.slot == Some(reading.slot))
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
            let width = if kit.m.frame == Frame::Phone {
                170.0
            } else {
                246.0
            };
            let picture = c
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
            thumbnails::reading(c, picture, &art, reading.back);
            if let Some(choice) = &print {
                editions::track_reader(c, picture, reading.slot, choice, reading.back);
            }
            if art.back_url.is_some() {
                foot.push(controls::button(
                    c,
                    kit,
                    Phrase::CardFlip.text(lang),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    Press::Build(BuildPress::ImportFlip),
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
    let shade = surfaces::sheet(c, sheet);
    c.entity(shade).insert(close);
    c.entity(parent).add_child(shade);
}
