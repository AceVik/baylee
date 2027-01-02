//! A message with something attached: the picture first, its words beside or
//! under it. The narrow layouts keep their one line and a smaller picture.
use super::{cards, decks::view as deck, stickers};
use crate::hud::{UiFonts, glyph, icon_tf};
use crate::social::{
    call,
    rows::Inks,
    window::ChatPress,
    zoom::{fpx, z, zpx},
};
use crate::ui_button::UiButton;
use baylee_client_core::social::{Attachment, Body, LineKey};
use bevy::prelude::*;

/// Lay the surface out around the sentence it already holds.
#[allow(clippy::too_many_arguments)] // What the line's own drawing passes on.
pub(in crate::social) fn lay(
    c: &mut Commands,
    row: Entity,
    sentence: Entity,
    body: &Body,
    key: &LineKey,
    mine: bool,
    fonts: &UiFonts,
    inks: &Inks,
    roomy: bool,
) {
    let Some(attached) = &body.attachment else {
        return;
    };
    match attached {
        Attachment::Media(_) => {
            crate::social::media::place(c, row, key);
            c.entity(row).entry::<Node>().and_modify(move |mut n| {
                // A narrow line says who sent it before it shows what.
                n.flex_direction = if roomy {
                    FlexDirection::ColumnReverse
                } else {
                    FlexDirection::Column
                };
                n.align_items = AlignItems::FlexStart;
                n.row_gap = zpx(4.);
            });
            if roomy && crate::social::media::caption(&body.text).is_empty() {
                c.entity(sentence)
                    .entry::<Node>()
                    .and_modify(|mut n| n.display = Display::None);
            }
        }
        Attachment::Card { .. } => {
            cards::picture(c, row, body);
            if roomy {
                c.entity(row).entry::<Node>().and_modify(|mut n| {
                    n.flex_direction = FlexDirection::ColumnReverse;
                    n.align_items = AlignItems::FlexStart;
                    n.row_gap = zpx(4.);
                });
            }
        }
        Attachment::Sticker { id } => {
            stickers::picture(c, row, *id, if roomy { 128. } else { 72. });
            // It stands on the chat itself, as a sticker does.
            if stickers::known(*id) {
                c.entity(row).insert(BackgroundColor(Color::NONE));
            }
        }
        Attachment::Deck { .. } => {
            let size = if roomy {
                Vec2::new(60., 84.)
            } else {
                Vec2::new(28., 40.)
            };
            if let Some(cover) = deck::cover(c, attached, key, inks, size) {
                c.entity(row).insert_children(0, &[cover]);
            }
            if roomy {
                let figures = deck::figures(c, attached, inks);
                beside(c, row, sentence, Some(figures));
            }
        }
        Attachment::Replay { .. } => {
            let side = if roomy { 44. } else { 28. };
            let play = c
                .spawn((
                    UiButton,
                    ChatPress::WatchReplay(key.clone()),
                    Node {
                        width: fpx(side),
                        height: fpx(side),
                        flex_shrink: 0.,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(inks.accent.with_alpha(0.2)),
                    crate::ambience::Feel::tinting_to(
                        inks.accent.with_alpha(0.2),
                        inks.accent.with_alpha(0.45),
                    ),
                    children![(
                        Text::new(glyph::PLAY.to_string()),
                        icon_tf(fonts, z(side * 0.36)),
                        TextColor(inks.accent),
                        Pickable::IGNORE
                    )],
                ))
                .id();
            c.entity(row).insert_children(0, &[play]);
            if roomy {
                beside(c, row, sentence, None);
            }
        }
        Attachment::MissedCall { film } => {
            let size = if roomy { (16., 34.) } else { (12., 24.) };
            let (sign, back) = call::entry::line(c, fonts, key, (*film, mine), inks.accent, size);
            c.entity(row).insert_children(0, &[sign]);
            c.entity(row).add_child(back);
            c.entity(row).entry::<Node>().and_modify(move |mut n| {
                n.align_items = AlignItems::Center;
                n.column_gap = zpx(if roomy { 10. } else { 7. });
            });
        }
        _ => {}
    }
}

fn beside(c: &mut Commands, row: Entity, sentence: Entity, under: Option<Entity>) {
    let column = c
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                min_width: px(0),
                flex_shrink: 1.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(column).add_child(sentence);
    if let Some(under) = under {
        c.entity(column).add_child(under);
    }
    c.entity(row)
        .add_child(column)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.align_items = AlignItems::Center;
            n.column_gap = zpx(10.);
        });
}
