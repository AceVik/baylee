//! What the seat's own library still holds, and how likely a draw brings it
//! ([`baylee_client_core::browser::figures::odds`]).

use super::Pen;
use crate::hud::tray::chips::TrayAct;
use crate::hud::tray::spawn::Drawing;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use crate::hud::tray::*;
use baylee_client_core::browser::figures::odds::{Chance, Library};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_core::types::TypeSet;
use baylee_view::Step;

/// The seat's own library as far as it can know it, where the seat plays and
/// its list is known to the client.
fn own_library(d: &Drawing<'_>) -> Option<Result<Library, ()>> {
    let view = d.view;
    if d.deck.is_empty() {
        return None;
    }
    let seat = view.seats.iter().find(|seat| seat.player == view.seat)?;
    let me = view.seat;
    let at = me.get() as usize;
    let elsewhere: Vec<CardIndex> = view
        .battlefield
        .iter()
        .chain(&view.stack)
        .chain(view.graveyards.iter().flatten())
        .chain(view.exile.iter().flatten())
        .chain(view.command.get(at).into_iter().flatten())
        .filter(|object| object.owner == me)
        .filter_map(|object| object.card)
        .map(|card| card.index)
        .chain(view.hand.iter().map(|card| card.card.index))
        .collect();
    let top: Vec<CardIndex> = view
        .library_tops
        .iter()
        .filter(|object| object.owner == me)
        .filter_map(|object| object.card)
        .map(|card| card.index)
        .take(1)
        .collect();
    Some(Library::unseen(d.deck, &elsewhere, &top, seat.library_count as usize).ok_or(()))
}

/// Whether the pile that is looked at says something about the own library:
/// another player's does not.
fn own_library_belongs_here(d: &Drawing<'_>) -> bool {
    d.browser
        .pointed_pile(d.view)
        .and_then(BrowseZone::seat)
        .is_none_or(|seat| seat == d.view.seat)
}

fn is_land(card: CardIndex) -> bool {
    baylee_cards::by_index(card).is_some_and(|def| {
        def.faces
            .first()
            .is_some_and(|face| face.types.contains(TypeSet::LAND))
    })
}

/// The turn the seat draws its `ahead`th card from now in.
fn turn_after(view: &PlayerView, ahead: usize) -> u32 {
    let order: Vec<PlayerId> = view
        .seats
        .iter()
        .filter(|seat| seat.loss.is_none())
        .map(|seat| seat.player)
        .collect();
    let place = |player: PlayerId| order.iter().position(|it| *it == player).unwrap_or(0);
    let seats = order.len().max(1);
    let until = (place(view.seat) + seats - place(view.active)) % seats;
    let drawn = !matches!(view.step, Step::Untap | Step::Upkeep);
    // An own turn that has drawn its card is over for this.
    let first = if until == 0 && drawn { seats } else { until };
    view.turn + (first + (ahead.max(1) - 1) * seats) as u32
}

/// "28 %", or what stands for a number too small or too large to say.
fn percent_words(chance: Chance) -> String {
    match chance {
        Chance::Never => "0 %".to_owned(),
        Chance::Hardly => "< 1 %".to_owned(),
        Chance::Percent(percent) => format!("{percent} %"),
        Chance::Nearly => "> 99 %".to_owned(),
        Chance::Certain => "100 %".to_owned(),
    }
}

const fn part_of(chance: Chance) -> f32 {
    match chance {
        Chance::Never => 0.0,
        Chance::Hardly => 0.01,
        Chance::Percent(percent) => percent as f32 / 100.0,
        Chance::Nearly => 0.99,
        Chance::Certain => 1.0,
    }
}

pub(super) fn library(pen: &mut Pen<'_, '_, '_, '_>) -> Vec<Entity> {
    let Some(d) = pen.drawing else {
        return Vec::new();
    };
    if !own_library_belongs_here(d) {
        return Vec::new();
    }
    let Some(library) = own_library(d) else {
        return Vec::new();
    };
    let block = pen.column(9.0);
    let rule = pen
        .commands
        .spawn((
            Node {
                height: px(1),
                width: percent(100),
                ..default()
            },
            looks::rule(palette::CANDLE),
            Pickable::IGNORE,
        ))
        .id();
    let heading = pen.heading(Phrase::OddsLibrary.text(d.lang));
    pen.put(block, &[rule, heading]);
    let Ok(library) = library else {
        let words = pen.says(Phrase::OddsForeign.text(d.lang), palette::LEDGE_SOFT);
        pen.put(block, &[words]);
        return vec![block];
    };
    let lands = library.left(&is_land);
    let left = if library.some_lie_elsewhere() {
        Phrase::OddsUnseen
    } else {
        Phrase::OddsLands
    };
    let left = left.fill_count(
        d.lang,
        lands,
        &[&lands.to_string(), &library.counted().to_string()],
    );
    let left = pen.says(&left, palette::DIALOG_INK);
    pen.put(block, &[left]);
    if let Some(card) = library.top().first() {
        let name = crate::searched::name(*card, Some(d.faces.texts)).unwrap_or_default();
        let known = Phrase::OddsKnown.fill(d.lang, &[&name]);
        let known = pen.says(&known, palette::LEDGE_SOFT);
        pen.put(block, &[known]);
    }
    if lands > 0 {
        let chances = chances(pen, &library, &is_land, Phrase::OddsLand.text(d.lang));
        pen.put(block, &[chances]);
    }
    if let Some(card) = pointed_out(d) {
        let name = crate::searched::name(card, Some(d.faces.texts)).unwrap_or_default();
        let copies = library.left(&|it| it == card);
        let words = if copies == 0 {
            format!("{name}: {}", Phrase::OddsNone.text(d.lang))
        } else {
            Phrase::OddsCard.fill(d.lang, &[&name, &copies.to_string()])
        };
        let words = pen.says(&words, palette::DIALOG_INK);
        pen.put(block, &[words]);
        if copies > 0 {
            let title = Phrase::OddsOneCard.fill(d.lang, &[&name]);
            let chances = chances(pen, &library, &|it| it == card, &title);
            pen.put(block, &[chances]);
        }
    }
    let plain = dialog_text(
        pen.commands,
        d.fonts,
        Phrase::OddsPlain.text(d.lang),
        11.0,
        palette::DIALOG_SOFT,
    );
    pen.put(block, &[plain]);
    vec![block]
}

/// The card of the own list the player pressed or stands on.
fn pointed_out(d: &Drawing<'_>) -> Option<CardIndex> {
    let card = d.view.object(d.browser.pointed_out()?)?.card?.index;
    d.deck.contains(&card).then_some(card)
}

/// The three chances of one wish: the next card, the next three, and by the
/// draw of a turn the player can move.
fn chances(
    pen: &mut Pen<'_, '_, '_, '_>,
    library: &Library,
    wished: &dyn Fn(CardIndex) -> bool,
    title: &str,
) -> Entity {
    let d = pen
        .drawing
        .expect("library chances belong to the zone dialog");
    let ahead = usize::from(d.browser.figures().unwrap_or(1));
    let turn = turn_after(d.view, ahead).to_string();
    let block = pen.column(6.0);
    let title = dialog_label(
        pen.commands,
        d.fonts,
        title,
        letters(12.0),
        palette::LEDGE_SOFT,
    );
    pen.put(block, &[title]);
    let rows = [
        (Phrase::OddsNext.text(d.lang).to_owned(), 1, false),
        (Phrase::OddsNextThree.text(d.lang).to_owned(), 3, false),
        (Phrase::OddsByTurn.fill(d.lang, &[&turn]), ahead, true),
    ];
    for (words, next, moves) in rows {
        let chance = library.chance(wished, next);
        let line = pen
            .commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    width: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let name = pen
            .commands
            .spawn((
                Node {
                    width: percent(if FINGER.get().phone { 60 } else { 50 }),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(4),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let words = elided(
            pen.commands,
            tf(d.fonts, letters(12.0)),
            &words,
            palette::DIALOG_INK,
        );
        pen.put(name, &[words]);
        if moves {
            let steps = [(glyph::CHEVRON_LEFT, false), (glyph::CHEVRON_RIGHT, true)]
                .map(|(mark, later)| spawn_turn(pen, mark, later));
            let both = pen
                .commands
                .spawn((
                    Node {
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            pen.put(both, &steps);
            pen.put(name, &[both]);
        }
        let bar = pen.bar((part_of(chance), palette::CANDLE), None, 7.0);
        let said = dialog_label(
            pen.commands,
            d.fonts,
            &percent_words(chance),
            letters(12.5),
            palette::DIALOG_INK,
        );
        let said = pen
            .commands
            .spawn((
                Node {
                    width: px(46),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .add_child(said)
            .id();
        pen.put(line, &[name, bar, said]);
        pen.put(block, &[line]);
    }
    block
}

/// Moves the turn the chances look ahead to.
fn spawn_turn(pen: &mut Pen<'_, '_, '_, '_>, mark: char, later: bool) -> Entity {
    let side = tall(20.0);
    pen.commands
        .spawn((
            TrayAct::Turn(later),
            UiButton,
            Node {
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::tinting_to(Color::NONE, palette::CANDLE_WASH_LIT),
            children![(
                Text::new(mark.to_string()),
                icon_tf(pen.d.fonts, 8.5),
                TextColor(palette::LEDGE_SOFT),
                Pickable::IGNORE,
            )],
        ))
        .id()
}
