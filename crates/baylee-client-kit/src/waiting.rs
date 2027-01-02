//! The red sign of a card no game takes yet.
//!
//! A player finds every real card and may keep it in a deck, so a card that
//! cannot be played has to say so wherever it is drawn, on a thumbnail as on
//! a whole card. It says it three ways, since a colour alone says nothing to
//! many people: a red frame, a sign with its own shape (an hourglass for a
//! card that is still to come, a barred circle for one that is not), and the
//! words, on the picture where it is wide enough and in the sign's tooltip
//! always.
//!
//! The marks keep to the edge and the lower part of the art. The name, the
//! artist and the copyright line of the print stay readable.

use crate::controls::Kit;
use crate::fonts::{UiFonts, icon_tf, tf, tf_bold};
use crate::hint::HoverHint;
use crate::metrics::px_fixed;
use crate::tokens;
use baylee_client_core::deckbuilder::Waiting;
use baylee_client_core::i18n::Lang;
use bevy::prelude::*;

/// A barred circle: the card will not come.
pub const NEVER: char = '\u{f05e}';

/// A picture at least this wide has room for the words in every language.
pub const WORDS_FROM: f32 = 136.0;

/// The ground of a row, a strip or a panel about such a card. Thin: a deck may
/// have a page of them, and the sign and the words are what says it.
pub const GROUND: Color = Color::srgba(0.76, 0.16, 0.15, 0.05);
/// The same under the pointer.
pub const GROUND_HOT: Color = Color::srgba(0.76, 0.16, 0.15, 0.11);

/// The band with the words on a picture that changes its size, as on the deck
/// board: [`fit_bands`] takes it away while the picture is too narrow.
#[derive(Component)]
pub struct Band;

/// Shows a picture's band only while its words have room.
pub fn fit_bands(
    mut bands: Query<(&ChildOf, &mut Node), With<Band>>,
    pictures: Query<&ComputedNode, Changed<ComputedNode>>,
) {
    for (picture, mut band) in &mut bands {
        let Ok(picture) = pictures.get(picture.parent()) else {
            continue;
        };
        let wide = picture.size().x * picture.inverse_scale_factor();
        let shown = if wide >= WORDS_FROM {
            Display::Flex
        } else {
            Display::None
        };
        if band.display != shown {
            band.display = shown;
        }
    }
}

/// The sign's shape for a reason.
#[must_use]
pub const fn mark(why: Waiting) -> char {
    match why {
        Waiting::Yet | Waiting::InPart => crate::glyph::HOURGLASS,
        Waiting::Never(_) => NEVER,
    }
}

/// The sign and its word in a row of text: what stands beside a card's name.
pub fn tag(commands: &mut Commands, kit: Kit, why: Waiting, size: f32) -> Entity {
    let sign = commands
        .spawn((
            Text::new(mark(why).to_string()),
            icon_tf(kit.fonts, size * 0.9),
            TextColor(tokens::DANGER),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    let word = commands
        .spawn((
            Text::new(why.badge().text(kit.lang())),
            tf_bold(kit.fonts, size),
            TextColor(tokens::DANGER),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(4.0),
                flex_shrink: 0.0,
                ..default()
            },
            HoverHint(why.tip(kit.lang())),
            Pickable::default(),
        ))
        .add_children(&[sign, word])
        .id()
}

/// The sign alone, where a row has no room for its word; the tooltip has it.
pub fn sign(commands: &mut Commands, kit: Kit, why: Waiting, size: f32) -> Entity {
    commands
        .spawn((
            Text::new(mark(why).to_string()),
            icon_tf(kit.fonts, size),
            TextColor(tokens::DANGER),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            HoverHint(why.tip(kit.lang())),
            Pickable::default(),
        ))
        .id()
}

/// The marks on a picture, to be its children: the frame, the sign and, with
/// `words`, the band over the lower part of the art. The sign of such a large
/// picture hangs at the edge under the name, which a stacked card still shows
/// and which stays readable; a thumbnail has it in the corner.
pub fn on_picture(
    fonts: &UiFonts,
    lang: Lang,
    why: Waiting,
    radius: Val,
    words: bool,
) -> impl FnOnce(&mut ChildSpawnerCommands) + use<> {
    let sign = icon_tf(fonts, if words { 10.0 } else { 8.0 });
    let word = words.then(|| tf_bold(fonts, 11.0));
    let side = if words { 20.0 } else { 15.0 };
    move |picture| {
        picture.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border: UiRect::all(px_fixed(2.0)),
                border_radius: BorderRadius::all(radius),
                ..default()
            },
            BorderColor::all(tokens::MISSING),
            Pickable::IGNORE,
        ));
        if let Some(word) = word {
            picture
                .spawn((
                    Band,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px_fixed(0.0),
                        top: Val::Percent(44.0),
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(px_fixed(3.0), px_fixed(2.0)),
                        justify_content: JustifyContent::Center,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(tokens::MISSING_GROUND),
                    Pickable::IGNORE,
                ))
                .with_child((
                    Text::new(why.badge().text(lang)),
                    word,
                    TextColor(tokens::MISSING_INK),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ));
        }
        picture
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(0.0),
                    top: if words {
                        Val::Percent(11.5)
                    } else {
                        px_fixed(0.0)
                    },
                    width: px_fixed(side),
                    height: px_fixed(side),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: if words {
                        BorderRadius::right(px_fixed(6.0))
                    } else {
                        BorderRadius::top_left(radius).with_bottom_right(px_fixed(6.0))
                    },
                    ..default()
                },
                BackgroundColor(tokens::MISSING),
                HoverHint(why.tip(lang)),
                Pickable::default(),
            ))
            .with_child((
                Text::new(mark(why).to_string()),
                sign,
                TextColor(tokens::MISSING_INK),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            ));
    }
}

/// On whatever says that the cards in decks are written first. A screen says it
/// once, so a preview over it leaves it out.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Soon;

/// The marks on the large preview of a card: the frame, and a panel that says
/// the sign's word and its whole sentence, and where `soon`, that a card in a
/// deck is written first. It covers the lower part of the
/// art, or the card's foot where the card is drawn as text and has no art.
pub fn on_preview(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    why: Waiting,
    art: bool,
    soon: bool,
) -> Entity {
    let head = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px_fixed(7.0),
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    Text::new(mark(why).to_string()),
                    icon_tf(fonts, 14.0),
                    TextColor(tokens::MISSING_INK),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(why.badge().text(lang)),
                    tf_bold(fonts, 16.0),
                    TextColor(tokens::MISSING_INK),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    let soon = why.soon().filter(|_| soon);
    let said: Vec<Entity> = std::iter::once(why.phrase())
        .chain(soon)
        .map(|phrase| {
            commands
                .spawn((
                    Text::new(phrase.text(lang)),
                    tf(fonts, 13.0),
                    TextColor(tokens::MISSING_INK),
                    TextLayout::justify(Justify::Center),
                    Pickable::IGNORE,
                ))
                .id()
        })
        .collect();
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                bottom: if art {
                    Val::Percent(45.0)
                } else {
                    px_fixed(0.0)
                },
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px_fixed(3.0),
                padding: UiRect::axes(px_fixed(14.0), px_fixed(8.0)),
                border_radius: if art {
                    BorderRadius::ZERO
                } else {
                    BorderRadius::bottom(px_fixed(10.0))
                },
                ..default()
            },
            BackgroundColor(tokens::MISSING_GROUND),
            Pickable::IGNORE,
        ))
        .add_child(head)
        .add_children(&said)
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                top: px_fixed(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border: UiRect::all(px_fixed(3.0)),
                border_radius: BorderRadius::all(px_fixed(12.0)),
                ..default()
            },
            BorderColor::all(tokens::MISSING),
            Pickable::IGNORE,
        ))
        .add_child(panel)
        .id()
}
