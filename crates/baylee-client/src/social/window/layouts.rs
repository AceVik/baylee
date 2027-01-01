//! How closely the chat is set, chosen from three small pictures of it.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::settings::ChatLayout;

/// The picture's measures: a portrait, a line, the air between two messages
/// and how many of them stand in it.
struct Look {
    face: f32,
    line: f32,
    gap: f32,
    rows: &'static [f32],
}

const fn look(layout: ChatLayout) -> Look {
    match layout {
        ChatLayout::Roomy => Look {
            face: 9.0,
            line: 8.0,
            gap: 5.0,
            rows: &[0.62, 0.86],
        },
        ChatLayout::Compact => Look {
            face: 6.0,
            line: 5.0,
            gap: 3.0,
            rows: &[0.62, 0.86, 0.48],
        },
        ChatLayout::Dense => Look {
            face: 0.0,
            line: 2.0,
            gap: 2.5,
            rows: &[0.9, 0.66, 0.98, 0.54, 0.8, 0.7],
        },
    }
}

const fn name(layout: ChatLayout) -> ChatPhrase {
    match layout {
        ChatLayout::Roomy => ChatPhrase::ChatLayoutRoomy,
        ChatLayout::Compact => ChatPhrase::CompactChat,
        ChatLayout::Dense => ChatPhrase::ChatLayoutDense,
    }
}

/// The three layouts side by side, the one in use lit.
pub(super) fn picker(c: &mut Commands, fonts: &UiFonts, lang: Lang, inks: &Inks) -> Entity {
    let row = c
        .spawn((
            Node {
                width: percent(100),
                column_gap: zpx(6.),
                margin: UiRect::top(zpx(4.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for layout in ChatLayout::ALL {
        let on = layout == super::super::zoom::layout();
        let ground = if on {
            inks.accent.with_alpha(0.12)
        } else {
            Color::NONE
        };
        let edge = if on {
            inks.accent.with_alpha(0.52)
        } else {
            inks.line
        };
        let picture = picture(c, &look(layout), inks);
        let words = c
            .spawn((
                Text::new(name(layout).text(lang)),
                tf(fonts, z(11.5)),
                TextColor(if on { inks.ink } else { inks.soft }),
                TextLayout::new(Justify::Center, LineBreak::WordBoundary),
                Pickable::IGNORE,
            ))
            .id();
        let choice = c
            .spawn((
                UiButton,
                ChatPress::Layout(layout),
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    min_height: super::super::zoom::least(),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: zpx(5.),
                    padding: UiRect::axes(zpx(8.), zpx(8.)),
                    border: UiRect::all(zpx(1.)),
                    border_radius: BorderRadius::all(zpx(crate::shellkit::tokens::RADIUS_CONTROL)),
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(edge),
                Feel::tinting_to(ground, crate::shellkit::tokens::HOVER),
            ))
            .add_children(&[picture, words])
            .id();
        c.entity(row).add_child(choice);
    }
    row
}

fn picture(c: &mut Commands, look: &Look, inks: &Inks) -> Entity {
    let bar = |c: &mut Commands, width: Val, height: f32, radius: f32, ink: Color| {
        c.spawn((
            Node {
                width,
                height: zpx(height),
                flex_shrink: 0.,
                border_radius: BorderRadius::all(zpx(radius)),
                ..default()
            },
            BackgroundColor(ink),
            Pickable::IGNORE,
        ))
        .id()
    };
    let frame = c
        .spawn((
            Node {
                width: percent(100),
                max_width: zpx(84.),
                height: zpx(28.),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: zpx(look.gap),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for &long in look.rows {
        let line = c
            .spawn((
                Node {
                    width: percent(100),
                    align_items: AlignItems::Center,
                    column_gap: zpx(4.),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        if look.face > 0. {
            let face = bar(
                c,
                zpx(look.face),
                look.face,
                look.face / 2.,
                inks.accent.with_alpha(0.7),
            );
            c.entity(line).add_child(face);
        }
        let words = bar(
            c,
            percent(long * 82.),
            look.line,
            look.line.min(3.),
            inks.ink.with_alpha(0.34),
        );
        c.entity(line).add_child(words);
        c.entity(frame).add_child(line);
    }
    frame
}
