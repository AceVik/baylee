//! Some of the chosen set's own cards, held like a hand: what a set is about
//! is seen before a word of it is read.
use super::act::Action;
use super::bits::Page;
use super::desk::Spot;
use super::door;
use super::pack;
use super::prints::{Beside, Shown};
use crate::lobby::{orders, press::Press};
use crate::shellkit::{Role, px_fixed};
use baylee_cards::draft::FACES;
use baylee_client_core::lobby::draft::grid::RATIO;
use baylee_core::ids::CardIndex;
use bevy::prelude::*;

/// Fewer cards make no fan.
const LEAST: usize = 3;
/// From one card to the next, of a card's width.
const STEP: f32 = 0.56;
/// How far each card is turned against the one before it.
const TURN: f32 = 5.;
/// How far the cards sink towards the ends, of a card's width.
const SINK: f32 = 0.035;
/// The fan's height at the most, of the window's.
const HEIGHT: f32 = 0.24;
/// A page lower than this has no room for pictures above its buttons.
const LOW: f32 = 600.;

/// The width of one card so that all of them fit the column and leave the
/// page its height.
fn width(page: Page, count: usize) -> f32 {
    let window = page.state.draft.window;
    let column = door::side(page) - 24.;
    #[allow(clippy::cast_precision_loss)] // five cards at most
    let abreast = 1. + (count - 1) as f32 * STEP;
    (column / (abreast + 0.12)).min(window.y * HEIGHT * RATIO)
}

pub(super) fn draw(c: &mut Commands, parent: Entity, page: Page, cards: &[CardIndex]) {
    // A newer gateway may name a card this client does not know yet.
    let known = |card: &CardIndex| pack::data(page.state, *card).is_some();
    let cards: Vec<_> = cards.iter().copied().filter(known).take(FACES).collect();
    let window = page.state.draft.window;
    if cards.len() < LEAST || page.phone() || window.y < LOW {
        return;
    }
    let wide = width(page, cards.len());
    let tall = wide / RATIO;
    #[allow(clippy::cast_precision_loss)] // five cards at most
    let last = (cards.len() - 1) as f32;
    // The outer cards are turned, and their corners reach over their edges.
    let air = wide * 0.1;
    let held = c
        .spawn((
            Node {
                width: px_fixed(wide * (1. + last * STEP)),
                height: px_fixed(tall + wide * SINK * (last / 2.).powi(2) + 2. * air),
                margin: UiRect::horizontal(auto()),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    c.entity(parent).add_child(held);
    for (at, card) in cards.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // five cards at most
        let from_middle = at as f32 - last / 2.;
        let spot = Spot::Fan(at);
        let face = c
            .spawn((
                Role::Tile,
                Beside,
                Shown(spot),
                Press::Draft(Action::Read(spot)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed((from_middle + last / 2.) * wide * STEP),
                    top: px_fixed(air + from_middle.powi(2) * wide * SINK),
                    width: px_fixed(wide),
                    height: px_fixed(tall),
                    border_radius: BorderRadius::all(px_fixed(wide * pack::CORNER)),
                    ..default()
                },
                UiTransform {
                    rotation: Rot2::degrees(from_middle * TURN),
                    ..default()
                },
            ))
            .id();
        orders::item(c, face, door::table(page), "fan", at);
        pack::face(c, face, page, card, Vec2::new(wide, tall));
        c.entity(held).add_child(face);
    }
}
