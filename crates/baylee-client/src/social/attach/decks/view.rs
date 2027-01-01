//! The deck's cover opens the read-only list. Derive colour and curve
//! from the local registry, without expanding an untrusted quantity.
use super::{Attachment, LineKey, snapshot};
use crate::{
    lobby,
    social::{
        rows::Inks,
        window::ChatPress,
        zoom::{fpx, zpx},
    },
    ui_button::UiButton,
};
use bevy::prelude::*;
use std::collections::BTreeMap;

/// The cover, which opens the list.
pub(in crate::social::attach) fn cover(
    c: &mut Commands,
    deck: &Attachment,
    key: &LineKey,
    inks: &Inks,
    size: Vec2,
) -> Option<Entity> {
    let art = lobby::hover_of_index(snapshot::cover(deck)?);
    let thumb = lobby::thumbnails::spawn_sized(c, &art, zpx(size.x), zpx(size.y), zpx(4.));
    let button = c
        .spawn((
            UiButton,
            ChatPress::ReadDeck(key.clone()),
            Node {
                min_width: fpx(size.x + 4.),
                min_height: fpx(size.y + 4.),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(zpx(6.)),
                ..default()
            },
            BackgroundColor(inks.field),
            crate::ambience::Feel::tinting_to(inks.field, inks.accent.with_alpha(0.4)),
        ))
        .id();
    c.entity(button).add_child(thumb);
    Some(button)
}

/// The colours and the curve under the deck's name.
pub(in crate::social::attach) fn figures(
    c: &mut Commands,
    deck: &Attachment,
    inks: &Inks,
) -> Entity {
    let line = c
        .spawn((
            Node {
                align_items: AlignItems::End,
                column_gap: zpx(8.),
                margin: UiRect::top(zpx(4.)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Attachment::Deck { main, .. } = deck {
        stats(c, line, main, inks);
    }
    line
}

fn stats(c: &mut Commands, button: Entity, main: &[(u32, u16)], inks: &Inks) {
    let mut counts = BTreeMap::<u32, u32>::new();
    for &(id, n) in main {
        *counts.entry(id).or_default() += u32::from(n);
    }
    let mut curve = [0_u32; 8];
    let mut identity = String::new();
    for r in baylee_cards::pool::rows() {
        let Some(n) = counts.get(&r.index) else {
            continue;
        };
        let card = baylee_client_core::PoolCard::from_registry(r);
        if let Some(bucket) = card.bucket()
            && let Some(bin) = curve.get_mut(bucket)
        {
            *bin += *n;
        }
        identity.push_str(&card.identity);
    }
    let peak = curve.into_iter().max().unwrap_or(1).max(1);
    let graph = c
        .spawn((
            Node {
                height: zpx(18.),
                align_items: AlignItems::End,
                column_gap: zpx(1.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(button).add_child(graph);
    for n in curve {
        let height = u16::try_from(n * 17 / peak).unwrap_or_default();
        let bar = c
            .spawn((
                Node {
                    width: zpx(5.),
                    height: zpx(f32::from(height) + 1.),
                    ..default()
                },
                BackgroundColor(inks.accent),
                Pickable::IGNORE,
            ))
            .id();
        c.entity(graph).add_child(bar);
    }
    let colors = c
        .spawn((
            Node {
                column_gap: zpx(2.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(button).add_child(colors);
    for letter in "WUBRG".chars() {
        if identity.contains(letter) {
            let ink = crate::shellkit::surfaces::identity_colours(letter).0;
            let dot = c
                .spawn((
                    Node {
                        width: zpx(7.),
                        height: zpx(7.),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(ink),
                    Pickable::IGNORE,
                ))
                .id();
            c.entity(colors).add_child(dot);
        }
    }
}
