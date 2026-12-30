//! A chosen card settles into its tray from where it lay in the list, and a
//! card of an order that was put elsewhere glides there.
//!
//! The dialog is drawn anew with every press, so a card in motion is a new
//! node that starts where the old one stood. Its own place is known only once
//! it was laid out, so it is set on its way right after that ([`start_the_cards`])
//! and is not seen at its end before. With motion turned down nothing here
//! moves.

use super::drag::{CardDrag, OVER_ALL, PileHead, Placed};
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
pub(super) struct Spot {
    pub(super) at: Vec2,
    pub(super) wide: f32,
}

/// How a card of the list or of an order stood.
#[derive(Clone, Copy, Debug)]
struct Stood {
    /// All of its row or tile.
    card: Spot,
    /// Its picture alone.
    picture: Spot,
    on_its_way: bool,
}

/// Where the cards stood that the last drawing took away.
#[derive(Resource, Default)]
pub struct CardSpots {
    /// In the list or in a pile of an order.
    listed: BTreeMap<ObjectId, Stood>,
    /// Among the chosen, with how far on its way each was.
    taken: BTreeMap<ObjectId, (Spot, Option<f32>)>,
    /// The order as it was last seen.
    order: Vec<(Row, ObjectId)>,
    /// A card just let go of, which goes home from there.
    dropped: Option<ObjectId>,
    /// A picture just let go of over the tray of what is chosen.
    brought: Option<(ObjectId, Spot)>,
}

impl CardSpots {
    /// `card` was let go of where it is seen now.
    pub(super) const fn let_go(&mut self, card: ObjectId) {
        self.dropped = Some(card);
    }

    /// `card` was let go of there, over the tray of what is chosen.
    pub(super) const fn let_go_at(&mut self, card: ObjectId, spot: Spot) {
        self.brought = Some((card, spot));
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

impl Settling {
    pub(super) const fn from(from: Spot) -> Self {
        Self {
            from,
            gone: None,
            way: (Vec2::ZERO, 1.0),
        }
    }
}

/// Notes where a card of the list stood as it is taken away.
pub fn a_card_leaves(
    gone: On<Remove<TrayCard>>,
    cards: Query<(&TrayCard, &ComputedNode, &UiGlobalTransform, Has<Settling>)>,
    mut spots: ResMut<CardSpots>,
) {
    let Ok((card, node, place, on_its_way)) = cards.get(gone.entity) else {
        return;
    };
    let size = node.size();
    let whole = Spot {
        at: place.translation,
        wide: size.x * place.matrix2.x_axis.length(),
    };
    // A row's picture stands at its left end.
    let picture = if size.x > size.y * 1.6 {
        let wide = size.y * 0.6;
        Spot {
            at: place.translation + Vec2::X * (wide * 1.2 - size.x / 2.0),
            wide,
        }
    } else {
        whole
    };
    if size.x > 0.0 {
        let stood = Stood {
            card: whole,
            picture,
            on_its_way,
        };
        spots.listed.insert(card.object, stood);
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

type Chosen = (Entity, &'static TrayTaken);
type Listed = (Entity, &'static TrayCard);
/// What only an order has.
type OfAnOrder = Or<(With<ArrangeTray>, With<PileHead>)>;

/// Sends the new cards on their way.
pub fn send_the_cards(
    mut commands: Commands,
    prefs: Option<Res<crate::prefs::Prefs>>,
    duel: Res<crate::Duel>,
    mut spots: ResMut<CardSpots>,
    (chosen, cards): (
        Query<Chosen, Added<TrayTaken>>,
        Query<Listed, Added<TrayCard>>,
    ),
    order: Query<(), OfAnOrder>,
    drag: Option<Res<CardDrag>>,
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
        commands
            .entity(entity)
            .try_insert((Settling::from(from), OverrideClip, OVER_ALL));
    };
    if !still {
        for (entity, card) in &chosen {
            let brought = spots.brought.filter(|(it, _)| *it == card.object);
            if let Some((_, spot)) = brought {
                send(entity, spot);
                continue;
            }
            match (
                spots.taken.get(&card.object),
                spots.listed.get(&card.object),
            ) {
                // Drawn anew on its way: it goes on from where it was.
                (Some((spot, Some(_))), _) | (None, Some(Stood { picture: spot, .. })) => {
                    send(entity, *spot);
                }
                _ => {}
            }
        }
        let place = |order: &[(Row, ObjectId)], card| {
            let at = order.iter().position(|(_, id)| *id == card)?;
            let row = order[at].0;
            Some((row, order[..at].iter().filter(|(r, _)| *r == row).count()))
        };
        let ordered = !order.is_empty();
        for (entity, card) in cards.iter().filter(|_| ordered) {
            let card = card.object;
            // The one under the pointer is drawn there.
            if drag.as_ref().is_some_and(|drag| drag.carries_card(card)) {
                continue;
            }
            let moved = place(&spots.order, card).is_some_and(|was| Some(was) != place(&now, card));
            if let Some(stood) = spots.listed.get(&card)
                && (moved || stood.on_its_way || spots.dropped == Some(card))
            {
                send(entity, stood.card);
            }
        }
    }
    *spots = CardSpots {
        order: now,
        ..CardSpots::default()
    };
}

/// Starts what was sent from where it was. After the layout, which alone knows
/// where each is going, and before anything reads where it is.
pub fn start_the_cards(
    mut cards: Query<(Entity, &mut Settling, &ComputedNode)>,
    mut placed: Placed,
) {
    for (entity, mut card, node) in &mut cards {
        let wide = node.size().x;
        if card.gone.is_some() || wide <= 0.0 {
            continue;
        }
        let Some(place) = placed.middle(entity) else {
            continue;
        };
        card.way = (
            (card.from.at - place) * node.inverse_scale_factor(),
            card.from.wide / wide,
        );
        card.gone = Some(0.0);
        placed.draw(entity, card.from.at, card.way.1);
    }
}

/// Moves them. After the hover, which paints the same nodes.
pub fn settle_the_cards(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut cards: Query<(Entity, &mut Settling, &mut UiTransform)>,
) {
    let speed = prefs.map_or(1.0, |prefs| prefs.all().motion_speed.factor());
    for (entity, mut card, mut transform) in &mut cards {
        let Some(gone) = card.gone else {
            continue;
        };
        let gone = gone + time.delta_secs() * speed / LASTS;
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
