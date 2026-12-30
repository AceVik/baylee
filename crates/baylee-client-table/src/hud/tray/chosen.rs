//! What is chosen, over the answers: every card the answer holds, to be put
//! back one by one, how many that is, and what is still missing.

use super::drag::{TakenGap, TakenTray};
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::browser::frame::Frame;
use baylee_client_core::interaction::Pick;

/// A card of the answer: a press puts it back.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TrayTaken {
    /// The card.
    pub object: ObjectId,
}

/// The picture of a chosen card, and the least of it that shows under the
/// next one.
const CARD: (f32, f32) = (44.0, 44.0 * 88.0 / 63.0);
const GAP: f32 = 6.0;
const PEEKS: f32 = 14.0;

/// How far the answer has come, and what it still needs.
pub(super) fn tally(d: &Drawing<'_>, it: &Interaction) -> (String, Option<String>) {
    let Some((min, max)) = it.bounds().filter(|(_, max)| *max > 0) else {
        return (String::new(), None);
    };
    let chosen = it.declared();
    // Where the answer has to reach a sum, how many cards it takes is no
    // help: the sum is what is counted.
    if let Some(sum) = it.sum_tally() {
        return (sum.said(d.lang), sum.missing(d.lang));
    }
    let said = if min == max {
        Phrase::BrowseTallyExact
    } else {
        Phrase::BrowseTallyUpTo
    };
    let missing = min
        .checked_sub(chosen)
        .filter(|missing| *missing > 0)
        .map(|missing| Phrase::BrowseStillMissing.fill(d.lang, &[&missing.to_string()]));
    (
        said.fill(d.lang, &[&chosen.to_string(), &max.to_string()]),
        missing,
    )
}

/// What is chosen in one line of the foot, for a dialog along the lower edge.
pub(super) fn spawn_inline(
    commands: &mut Commands,
    d: &Drawing<'_>,
    it: &Interaction,
    taken: &[BrowseRow],
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    const WIDE: f32 = 24.0;
    let line = commands
        .spawn((
            Node {
                min_height: px(38),
                align_items: AlignItems::Center,
                column_gap: px(6),
                padding: UiRect::horizontal(px(8)),
                border: UiRect::all(px(1)),
                border_radius: btn_radius(),
                ..default()
            },
            takes_carried(Color::NONE, Color::NONE),
            Pickable::IGNORE,
        ))
        .id();
    for card in taken {
        let card = spawn_taken(commands, d, card, WIDE, stores);
        commands.entity(line).add_child(card);
    }
    let gap = spawn_gap(commands, WIDE);
    commands.entity(line).add_child(gap);
    let (said, missing) = tally(d, it);
    let words = [(said, palette::DIALOG_INK)]
        .into_iter()
        .chain(missing.map(|missing| (missing, palette::CANDLE)));
    for (words, ink) in words {
        let words = dialog_label(commands, d.fonts, &words, 12.0, ink);
        commands.entity(words).insert(Node {
            margin: UiRect::left(px(8)),
            flex_shrink: 0.0,
            ..default()
        });
        commands.entity(line).add_child(words);
    }
    line
}

/// The band over the foot.
pub(super) fn spawn_chosen(
    commands: &mut Commands,
    d: &Drawing<'_>,
    it: &Interaction,
    taken: &[BrowseRow],
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    let band = commands
        .spawn((
            Node {
                height: px(Frame::TRAY),
                align_items: AlignItems::Center,
                column_gap: px(12),
                padding: UiRect::horizontal(px(TRAY_SIDE)),
                border: UiRect::top(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            takes_carried(Color::NONE, palette::DIALOG_LINE),
            Pickable::IGNORE,
        ))
        .id();
    let (said, missing) = tally(d, it);
    // As wide as what it says; a long one takes room from the cards, which
    // can stand closer.
    let wide = |words: &str| crate::hud::text_width(words, 12.0, true) + 6.0;
    let words_w = missing
        .as_deref()
        .map_or(0.0, wide)
        .max(wide(&said))
        .max(150.0)
        .min(d.frame().list * 0.5);
    let room = d.frame().list - 2.0 * TRAY_SIDE - 12.0 - words_w;
    let row = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let players = players(d, it);
    if taken.is_empty() && players.is_empty() {
        let none = Phrase::BrowseTakenNone.text(d.lang);
        let none = dialog_text(commands, d.fonts, none, 12.0, palette::DIALOG_SOFT);
        commands.entity(row).add_child(none);
    }
    let step = step(room, taken.len());
    for (at, card) in taken.iter().enumerate() {
        let last = at + 1 == taken.len();
        let node = spawn_taken(commands, d, card, CARD.0, stores);
        commands
            .entity(node)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.margin = UiRect::right(px(if last { 0.0 } else { step - CARD.0 }));
            });
        commands.entity(row).add_child(node);
    }
    let gap = spawn_gap(commands, CARD.0);
    commands.entity(row).add_child(gap);
    for who in players {
        let who = dialog_label(commands, d.fonts, &who, 12.0, palette::DIALOG_INK);
        commands.entity(who).insert(Node {
            margin: UiRect::left(px(8)),
            ..default()
        });
        commands.entity(row).add_child(who);
    }
    let words = commands
        .spawn((
            Node {
                width: px(words_w),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(2),
                flex_shrink: 0.0,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let said = dialog_label(commands, d.fonts, &said, 12.0, palette::DIALOG_INK);
    commands.entity(words).add_child(said);
    if let Some(missing) = missing {
        let missing = dialog_text(commands, d.fonts, &missing, 12.0, palette::CANDLE);
        commands.entity(words).add_child(missing);
    }
    commands.entity(band).add_children(&[row, words]);
    band
}

/// What makes a node the tray a card is carried into: its ground and its rim
/// while none is.
pub(super) fn takes_carried(
    ground: Color,
    rim: Color,
) -> (TakenTray, BackgroundColor, BorderColor) {
    (
        TakenTray { ground, rim },
        BackgroundColor(ground),
        BorderColor::all(rim),
    )
}

/// The place behind the chosen cards that one carried over them would take.
/// Not there until then.
pub(super) fn spawn_gap(commands: &mut Commands, width: f32) -> Entity {
    commands
        .spawn((
            TakenGap,
            Node {
                display: Display::None,
                width: px(width),
                height: px(width * 88.0 / 63.0),
                margin: UiRect::left(px(GAP)),
                border: UiRect::all(px(1)),
                border_radius: card_radius(width),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(palette::CANDLE),
            BackgroundColor(palette::CANDLE_WASH),
            Pickable::IGNORE,
        ))
        .id()
}

/// The players an answer names beside its cards.
fn players(d: &Drawing<'_>, it: &Interaction) -> Vec<String> {
    it.picks()
        .iter()
        .filter_map(|pick| match pick {
            Pick::Seat(player) => Some(seat_name(d.lang, Some(d.statics), *player)),
            Pick::Object(_) => None,
        })
        .collect()
}

/// How far apart `count` cards stand in `room`: side by side, or one over the
/// other like a hand.
fn step(room: f32, count: usize) -> f32 {
    let gaps = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(u16::MAX));
    if gaps == 0.0 {
        return CARD.0 + GAP;
    }
    ((room - CARD.0) / gaps).clamp(PEEKS, CARD.0 + GAP)
}

/// One chosen card with its cross.
pub(super) fn spawn_taken(
    commands: &mut Commands,
    d: &Drawing<'_>,
    card: &BrowseRow,
    width: f32,
    stores: &mut Stores<'_, '_, '_>,
) -> Entity {
    let picture = super::rows::spawn_thumb(
        commands,
        d.lang,
        card,
        d.statics,
        stores.textures,
        d.assets,
        d.fonts,
        stores.cards,
        width,
    );
    let side = (width * 0.36).max(16.0);
    let cross = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(-3),
                right: px(-3),
                width: px(side),
                height: px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(palette::DIALOG),
            BorderColor::all(palette::CANDLE_EDGE),
            Pickable::IGNORE,
            children![(
                Text::new(glyph::CLOSE.to_string()),
                icon_tf(d.fonts, side * 0.5),
                TextColor(palette::DIALOG_INK),
                Pickable::IGNORE,
            )],
        ))
        .id();
    commands
        .spawn((
            TrayTaken { object: card.id },
            crate::hud::ChoicePreview { object: card.id },
            crate::hud::Hint(Phrase::BrowsePutBack.text(d.lang).into()),
            UiButton,
            Node {
                width: px(width),
                height: px(width * 88.0 / 63.0),
                flex_shrink: 0.0,
                border_radius: card_radius(width),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::rising_to(Color::NONE, palette::DIALOG_LIT),
        ))
        .add_children(&[picture, cross])
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_chosen_cards_lie_over_each_other_and_stay_in_the_band() {
        let room = 600.0;
        assert_eq!(step(room, 1), CARD.0 + GAP);
        assert_eq!(step(room, 5), CARD.0 + GAP);
        let many = step(room, 20);
        assert!(many < CARD.0 && 19.0 * many + CARD.0 <= room + 0.01);
        assert_eq!(step(room, 400), PEEKS, "a corner of each still shows");
    }
}
