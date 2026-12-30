//! How far a graveyard is on the way to what the cards in sight ask of it
//! ([`baylee_client_core::browser::figures::gauges`]).

use super::Pen;
use crate::hud::tray::spawn::Drawing;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use crate::hud::tray::*;
use baylee_client_core::browser::figures::gauges::{self, Gauge, Wants};
use baylee_core::ids::{CardIndex, PlayerId};

/// Whose graveyard is shown alone.
fn graveyard_of(d: &Drawing<'_>) -> Option<PlayerId> {
    match d.browser.pointed_pile(d.view)? {
        BrowseZone::Graveyard(player) => Some(player),
        _ => None,
    }
}

/// A gauge, and the card that asks for it.
struct Asked {
    gauge: Gauge,
    card: String,
    itself_there: bool,
}

/// What the cards in sight ask of `player`'s graveyard: those that player
/// controls or has lying open, and for the seat that looks its own hand and
/// list as well.
fn asked_of(d: &Drawing<'_>, player: PlayerId) -> Vec<Asked> {
    let view = d.view;
    let mine = player == view.seat;
    let mut cards: Vec<(CardIndex, u8, bool)> = Vec::new();
    let mut add = |index: CardIndex, face: u8, there: bool| {
        if let Some(known) = cards.iter_mut().find(|(it, ..)| *it == index) {
            known.2 |= there;
        } else {
            cards.push((index, face, there));
        }
    };
    let seat = player.get() as usize;
    for object in view.graveyards.get(seat).into_iter().flatten() {
        if let Some(card) = object.card {
            add(card.index, card.face, true);
        }
    }
    let controlled = view
        .battlefield
        .iter()
        .chain(&view.stack)
        .filter(|object| object.controller == player);
    let commanders = view.command.get(seat).into_iter().flatten();
    for card in controlled.chain(commanders).filter_map(|it| it.card) {
        add(card.index, card.face, false);
    }
    if mine {
        for card in &view.hand {
            add(card.card.index, card.card.face, false);
        }
        for card in d.deck {
            add(*card, 0, false);
        }
    }
    let mut asked: Vec<Asked> = Vec::new();
    for (index, face, itself_there) in cards {
        let Some(english) = crate::cardtext::english(index, usize::from(face)) else {
            continue;
        };
        let shown = d.faces.texts.face(index, face);
        let text = shown.as_ref().unwrap_or(&english);
        for gauge in gauges::asked_by(&english.oracle_text, &text.oracle_text) {
            // An escaping card is worth a gauge only where it lies.
            if matches!(gauge.wants, Wants::Others(_)) && !itself_there {
                continue;
            }
            let by_card = matches!(gauge.wants, Wants::Others(_) | Wants::Fuel);
            let known = asked
                .iter()
                .any(|it| it.gauge.wants == gauge.wants && !by_card);
            if !known {
                asked.push(Asked {
                    gauge,
                    card: text.name.clone(),
                    itself_there,
                });
            }
        }
    }
    asked.sort_by_key(|it| it.gauge.wants);
    asked.truncate(MOST_GAUGES);
    asked
}

/// More gauges than this are a list of their own and no overview.
const MOST_GAUGES: usize = 5;

pub(super) fn spawn_gauges(pen: &mut Pen<'_, '_, '_, '_>) -> Option<Entity> {
    let d = pen.drawing?;
    let player = graveyard_of(d)?;
    let pile = d.view.graveyards.get(player.get() as usize)?;
    let asked = asked_of(d, player);
    if asked.is_empty() {
        return None;
    }
    let block = pen.column(11.0);
    for it in asked {
        let have = gauges::have(it.gauge.wants, pile, it.itself_there);
        let need = it.gauge.wants.need();
        let number = have.to_string();
        let needs = need.unwrap_or_default().to_string();
        let name = it.gauge.name.as_str();
        let words = match it.gauge.wants {
            Wants::Cards(_) => Phrase::GaugeCards.fill(d.lang, &[name, &number, &needs]),
            Wants::Types(_) => Phrase::GaugeTypes.fill(d.lang, &[name, &number, &needs]),
            Wants::Permanents(_) => Phrase::GaugePermanents.fill(d.lang, &[name, &number, &needs]),
            Wants::Spells(_) => Phrase::GaugeSpells.fill(d.lang, &[name, &number, &needs]),
            Wants::Fuel => Phrase::GaugeFuel.fill(d.lang, &[name, &it.card, &number]),
            Wants::Others(_) => {
                Phrase::GaugeOthers.fill(d.lang, &[name, &it.card, &needs, &number])
            }
        };
        let gauge = pen.column(5.0);
        let reached = need.is_none_or(|need| have >= need);
        let ink = if reached {
            palette::DIALOG_INK
        } else {
            palette::LEDGE_SOFT
        };
        let words = pen.says(&words, ink);
        pen.put(gauge, &[words]);
        if let Some(need) = need {
            let whole = have.max(need).max(1) as f32;
            let tint = if reached {
                palette::CANDLE
            } else {
                palette::DIALOG_SOFT
            };
            let bar = pen.line(0.0);
            let fill = pen.bar((have as f32 / whole, tint), Some(need as f32 / whole), 8.0);
            pen.put(bar, &[fill]);
            pen.put(gauge, &[bar]);
        }
        pen.put(block, &[gauge]);
    }
    Some(block)
}
