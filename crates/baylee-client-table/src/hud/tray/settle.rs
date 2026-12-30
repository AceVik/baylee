//! A chosen card settles into its tray from where it lay in the list, and a
//! card of an order that was put elsewhere glides there.
//!
//! The dialog is drawn anew with every press, so a card in motion is a new
//! node that starts where the old one stood. Its own place is known only once
//! it was laid out: for that one frame it is not seen. With motion turned down
//! nothing here moves.

use super::drag::OVER_ALL;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::hud::ArrangeTray;
use baylee_client_core::arrange::{Arrangement, Row};
use bevy::ui::{OverrideClip, UiGlobalTransform};
use std::collections::BTreeMap;

/// How long a card is on its way.
const LASTS: f32 = 0.22;

/// Where a card stood, in the window's own pixels, and how wide its picture
/// was.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec2,
    wide: f32,
}

/// Where the cards stood that the last drawing took away.
#[derive(Resource, Default)]
pub struct CardSpots {
    /// In the list or in a tray of an order.
    listed: BTreeMap<ObjectId, Spot>,
    /// Among the chosen, with how far on its way each was.
    taken: BTreeMap<ObjectId, (Spot, Option<f32>)>,
    /// The order as it was last seen.
    order: Vec<(Row, ObjectId)>,
    /// A card just let go of, which goes home from there.
    dropped: Option<ObjectId>,
}

impl CardSpots {
    /// `card` was let go of where it is seen now.
    pub(super) const fn let_go(&mut self, card: ObjectId) {
        self.dropped = Some(card);
    }
}

/// A card on its way from `from`.
#[derive(Component, Debug)]
pub struct Settling {
    from: Spot,
    /// How far it is, from nothing to one; `None` until it was laid out.
    gone: Option<f32>,
    /// The way back to where it came from, and how much smaller it was.
    way: (Vec2, f32),
}

/// Notes where a card of the list stood as it is taken away.
pub fn a_card_leaves(
    gone: On<Remove<TrayCard>>,
    cards: Query<(&TrayCard, &ComputedNode, &UiGlobalTransform)>,
    mut spots: ResMut<CardSpots>,
) {
    let Ok((card, node, place)) = cards.get(gone.entity) else {
        return;
    };
    let size = node.size();
    // A row's picture stands at its left end.
    let spot = if size.x > size.y * 1.6 {
        let wide = size.y * 0.6;
        Spot {
            at: place.translation + Vec2::X * (wide * 1.2 - size.x / 2.0),
            wide,
        }
    } else {
        Spot {
            at: place.translation,
            wide: size.x,
        }
    };
    if size.x > 0.0 {
        spots.listed.insert(card.object, spot);
    }
}

/// Notes the same of a chosen one.
pub fn a_chosen_card_leaves(
    gone: On<Remove<TrayTaken>>,
    cards: Query<(
        &TrayTaken,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&Settling>,
    )>,
    mut spots: ResMut<CardSpots>,
) {
    let Ok((card, node, place, on_its_way)) = cards.get(gone.entity) else {
        return;
    };
    let spot = Spot {
        at: place.translation,
        wide: node.size().x,
    };
    let gone = on_its_way.and_then(|way| way.gone);
    spots.taken.insert(card.object, (spot, gone));
}

/// The order as a list.
fn laid(order: Option<&Arrangement>) -> Vec<(Row, ObjectId)> {
    order.map_or_else(Vec::new, |order| {
        order
            .rows()
            .into_iter()
            .flat_map(|row| order.cards(row).iter().map(move |card| (row, *card)))
            .collect()
    })
}

/// Sends the new cards on their way.
pub fn send_the_cards(
    mut commands: Commands,
    prefs: Option<Res<crate::prefs::Prefs>>,
    duel: Res<crate::Duel>,
    mut spots: ResMut<CardSpots>,
    chosen: Query<(Entity, &TrayTaken), Added<TrayTaken>>,
    cards: Query<(Entity, &TrayCard), Added<TrayCard>>,
    trays: Query<(), With<ArrangeTray>>,
) {
    if chosen.is_empty() && cards.is_empty() {
        if !spots.listed.is_empty() || !spots.taken.is_empty() {
            *spots = CardSpots::default();
        }
        return;
    }
    let now = laid(duel.interaction.as_ref().and_then(|it| it.arrangement()));
    let still = prefs.is_some_and(|prefs| prefs.all().reduce_motion);
    let mut send = |entity: Entity, from: Spot| {
        commands.entity(entity).try_insert((
            Settling {
                from,
                gone: None,
                way: (Vec2::ZERO, 1.0),
            },
            Visibility::Hidden,
            OverrideClip,
            OVER_ALL,
        ));
    };
    if !still {
        for (entity, card) in &chosen {
            match (
                spots.taken.get(&card.object),
                spots.listed.get(&card.object),
            ) {
                // Drawn anew on its way: it goes on from where it was.
                (Some((spot, Some(_))), _) | (None, Some(spot)) => send(entity, *spot),
                _ => {}
            }
        }
        let place = |order: &[(Row, ObjectId)], card| {
            let at = order.iter().position(|(_, id)| *id == card)?;
            let row = order[at].0;
            Some((row, order[..at].iter().filter(|(r, _)| *r == row).count()))
        };
        for (entity, card) in cards.iter().filter(|_| !trays.is_empty()) {
            let card = card.object;
            let moved = place(&spots.order, card).is_some_and(|was| Some(was) != place(&now, card));
            if (moved || spots.dropped == Some(card))
                && let Some(spot) = spots.listed.get(&card)
            {
                send(entity, *spot);
            }
        }
    }
    *spots = CardSpots {
        order: now,
        ..CardSpots::default()
    };
}

/// Moves them. After the hover, which paints the same nodes.
pub fn settle_the_cards(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut cards: Query<(
        Entity,
        &mut Settling,
        &ComputedNode,
        &UiGlobalTransform,
        &mut UiTransform,
        &mut Visibility,
    )>,
) {
    let speed = prefs.map_or(1.0, |prefs| prefs.all().motion_speed.factor());
    for (entity, mut card, node, place, mut transform, mut seen) in &mut cards {
        let gone = match card.gone {
            Some(gone) => gone + time.delta_secs() * speed / LASTS,
            None if node.size().x <= 0.0 => continue,
            None => {
                card.way = (
                    (card.from.at - place.translation) * node.inverse_scale_factor(),
                    card.from.wide / node.size().x,
                );
                0.0
            }
        };
        *seen = Visibility::Inherited;
        if gone >= 1.0 {
            *transform = UiTransform::default();
            commands
                .entity(entity)
                .try_remove::<(Settling, OverrideClip, GlobalZIndex)>();
            continue;
        }
        card.gone = Some(gone);
        let left = (1.0 - gone).powi(3);
        let (way, small) = card.way;
        transform.translation = Val2::px(way.x * left, way.y * left);
        transform.scale = Vec2::splat(1.0 + (small - 1.0) * left);
    }
}
