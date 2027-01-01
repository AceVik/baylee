//! The deck's cover opens the read-only list. Derive colour and curve
//! from the local registry, without expanding an untrusted quantity.
use super::{Attachment, Body, LineKey, snapshot};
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

pub(in crate::social) fn draw(
    c: &mut Commands,
    parent: Entity,
    body: &Body,
    key: &LineKey,
    inks: &Inks,
) {
    let Some(deck @ Attachment::Deck { main, .. }) = body.attachment.as_ref() else {
        return;
    };
    let Some(cover) = snapshot::cover(deck) else {
        return;
    };
    let art = lobby::hover_of_index(cover);
    let thumb = lobby::thumbnails::spawn_sized(c, &art, zpx(48.), zpx(67.), zpx(4.));
    let button = c
        .spawn((
            UiButton,
            ChatPress::ReadDeck(key.clone()),
            Node {
                min_width: fpx(52.),
                min_height: fpx(70.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: zpx(3.),
                border_radius: BorderRadius::all(zpx(6.)),
                ..default()
            },
            BackgroundColor(inks.field),
            crate::ambience::Feel::tinting_to(inks.field, inks.lit),
        ))
        .id();
    c.entity(button).add_child(thumb);
    c.entity(parent).add_child(button);
    stats(c, button, main, inks);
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
