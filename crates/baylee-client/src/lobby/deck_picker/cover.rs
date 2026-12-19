//! A small fan of sleeves for decks without a credited illustration.
use super::{Kit, glyph, icon_tf, parts, px_fixed, surfaces, tokens};
use bevy::prelude::*;

pub(in crate::lobby) fn cover(
    commands: &mut Commands,
    kit: Kit,
    width: f32,
    identity: &str,
    crowned: bool,
    highlander: bool,
) -> Entity {
    let first = surfaces::identity_colours(identity.chars().next().unwrap_or('C')).0;
    let last = surfaces::identity_colours(identity.chars().next_back().unwrap_or('C')).0;
    let mount = commands
        .spawn((
            Node {
                width: kit.m.px(width),
                height: kit.m.px(width * 457. / 626.),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(px_fixed(6.)),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundGradient::from(LinearGradient::to_top_right(vec![
                parts::tinted(first, 0.26).into(),
                tokens::OPAQUE.into(),
                parts::tinted(last, 0.27).into(),
            ])),
            BorderColor::all(first.with_alpha(0.42)),
            Pickable::IGNORE,
        ))
        .id();

    for (offset, colour) in [(-1., first), (1., last), (0., first.mix(&last, 0.5))] {
        let middle = offset == 0.;
        let foil = colour.mix(&tokens::INK, if middle { 0.48 } else { 0.13 });
        let card = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(33.),
                    height: percent(65.),
                    left: percent(33.5 + offset * 14.),
                    top: percent(if middle { 13. } else { 20. }),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(kit.m.px(width * 0.037)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(19. * offset)),
                BorderColor::all(foil),
                BackgroundGradient::from(LinearGradient::to_bottom(vec![
                    parts::tinted(colour, if middle { 0.50 } else { 0.32 }).into(),
                    parts::tinted(colour, 0.06).into(),
                ])),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(mount).add_child(card);
        if middle {
            let emblem = if crowned {
                glyph::CROWN
            } else if highlander {
                glyph::DIAMOND
            } else {
                glyph::LIBRARY
            };
            commands.entity(card).with_child((
                Text::new(emblem.to_string()),
                icon_tf(kit.fonts, kit.m.scaled(width * 0.158)),
                TextColor(foil),
                Pickable::IGNORE,
            ));
        }
    }
    mount
}
