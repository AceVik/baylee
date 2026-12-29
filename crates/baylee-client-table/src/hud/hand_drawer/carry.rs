//! A card carried out of the hand by a finger: let go over the table it is
//! played, let go inside the hand nothing has happened.
//!
//! The line is the top of the question's bar. A copy of the card follows the
//! finger, and its rim lights up past the line, so what letting go does is
//! seen before it is done. A finger that reads a card carries none, and a
//! card is only carried while the player may play one, out of a hand that
//! stands open: over one that peeks the same way up is the swipe that opens
//! it.

use super::{SWIPE, bar_top};
use crate::Duel;
use crate::hud::{HAND_CARD_H, HAND_CARD_W, HandCardVisual, palette};
use baylee_core::ids::ObjectId;
use bevy::picking::{hover::HoverMap, pointer::PointerId};
use bevy::prelude::*;

/// Over everything the table draws, and under the report's corner button.
const G_CARRIED: i32 = 800;

/// The copy under the finger.
#[derive(Component)]
pub struct CarriedCard;

/// The card a finger came down on in the hand, and its copy once it leaves.
#[derive(Default)]
pub struct Carry {
    card: Option<(u64, ObjectId)>,
    copy: Option<Entity>,
}

/// Whether a finger that came down on a card and stands `way` from there
/// carries it: upwards, and further than a swipe opens the hand by.
fn carries(way: Vec2) -> bool {
    way.y < -1.4 * SWIPE && way.y.abs() > way.x.abs() * 0.6
}

/// Follows a finger from a card of the hand over the bar and plays the card
/// where it is let go past it. Returns through [`Duel::hand_carried`] whether
/// a finger carries one, so that the same movement is no swipe.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::needless_pass_by_value
)] // a Bevy system: one finger from its press to its release
pub fn carry_a_card(
    mut commands: Commands,
    touches: Option<Res<Touches>>,
    touched: Option<Res<crate::touch::Touched>>,
    hovers: Option<Res<HoverMap>>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    cards: Query<(&HandCardVisual, Option<&Children>), With<crate::hud::HandRowCard>>,
    (parents, inside, images): (Query<&ChildOf>, Query<&Children>, Query<&ImageNode>),
    mut copies: Query<(&mut Node, &mut BorderColor), With<CarriedCard>>,
    mut carry: Local<Carry>,
    mut duel: ResMut<Duel>,
) {
    let (Some(touches), Some(space)) = (
        touches,
        crate::hud::scale::window_space(&windows, ui.as_deref()),
    ) else {
        return;
    };
    let scale = ui.map_or(1.0, |ui| ui.0.max(f32::EPSILON));
    for touch in touches.iter_just_pressed() {
        let hit = hovers
            .as_ref()
            .and_then(|hovers| hovers.get(&PointerId::Touch(touch.id())))
            .and_then(|over| {
                over.keys().find_map(|hit| {
                    std::iter::once(*hit)
                        .chain(parents.iter_ancestors(*hit))
                        .find_map(|entity| cards.get(entity).ok())
                })
            });
        carry.card = hit
            .filter(|_| duel.hand_drawer_open())
            .map(|(card, _)| (touch.id(), card.object));
    }
    let Some((finger, object)) = carry.card else {
        return;
    };
    let line = bar_top(space.y, &duel);
    let reads = touched
        .as_ref()
        .is_some_and(|touched| touched.reading.read_by(finger));
    let may = duel
        .armed
        .as_ref()
        .is_none_or(|armed| armed.object != object)
        && duel
            .interaction
            .as_ref()
            .is_some_and(|i| i.legal_actions().is_some());
    if let Some(touch) = touches.get_pressed(finger)
        && !reads
        && may
    {
        let at = touch.position() / scale;
        if carry.copy.is_none() && carries(touch.distance() / scale) {
            let picture = cards
                .iter()
                .find(|(card, _)| card.object == object)
                .and_then(|(_, kids)| {
                    let mut kids: Vec<Entity> = kids.into_iter().flatten().copied().collect();
                    while let Some(kid) = kids.pop() {
                        if let Ok(image) = images.get(kid) {
                            return Some(image.clone());
                        }
                        kids.extend(inside.get(kid).into_iter().flatten().copied());
                    }
                    None
                });
            let copy = commands
                .spawn((
                    CarriedCard,
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(HAND_CARD_W),
                        height: px(HAND_CARD_H),
                        border: UiRect::all(px(3)),
                        border_radius: BorderRadius::all(px(7)),
                        ..default()
                    },
                    BorderColor::all(palette::DOCK_EDGE),
                    BackgroundColor(palette::DOCK_GROUND),
                    GlobalZIndex(G_CARRIED),
                    Pickable::IGNORE,
                ))
                .id();
            if let Some(image) = picture {
                commands.entity(copy).insert(image);
            }
            carry.copy = Some(copy);
        }
        if carry.copy.is_some() && !duel.hand_carried {
            duel.hand_carried = true;
        }
        for (mut node, mut rim) in &mut copies {
            node.left = px(at.x - HAND_CARD_W * 0.5);
            // Over the finger, so the card is seen and not the hand over it.
            node.top = px(at.y - HAND_CARD_H * 0.9);
            rim.set_if_neq(BorderColor::all(if at.y < line {
                palette::CANDLE
            } else {
                palette::DOCK_EDGE
            }));
        }
        return;
    }
    let released = touches
        .iter_just_released()
        .find(|touch| touch.id() == finger)
        .map(|touch| touch.position().y / scale);
    let carried = carry.copy.take();
    if let Some(copy) = carried {
        commands.entity(copy).try_despawn();
    }
    carry.card = None;
    if carried.is_some() && released.is_some_and(|y| y < line) && may && !reads {
        crate::input::play_from_the_hand(&mut duel, object);
    }
}

/// Puts the mark down once the swipe of the same frame has read it.
pub fn forget_the_carry(touches: Option<Res<Touches>>, mut duel: ResMut<Duel>) {
    if duel.hand_carried && touches.is_none_or(|touches| touches.iter().next().is_none()) {
        duel.hand_carried = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};
    use bevy::picking::backend::HitData;

    #[test]
    fn a_card_is_carried_upwards_and_not_along_the_row() {
        assert!(carries(Vec2::new(10.0, -60.0)));
        assert!(!carries(Vec2::new(0.0, -20.0)), "a tremor or a swipe");
        assert!(!carries(Vec2::new(-120.0, -45.0)), "the row's own scroll");
        assert!(!carries(Vec2::new(0.0, 60.0)));
    }

    /// A phone's window with one land in the hand, and the card's node.
    fn hand() -> (App, Entity) {
        let land = ObjectId::new(3, 0);
        let mut duel = crate::input::tests::window_with(vec![land], vec![]);
        duel.lands_take_two = true;
        duel.hand_drawer.swipe(true);
        duel.hand_shown = 1.0;
        let mut app = App::new();
        app.insert_resource(duel)
            .init_resource::<Touches>()
            .init_resource::<HoverMap>()
            .insert_resource(UiScale(1.0))
            .add_message::<TouchInput>()
            .add_systems(PreUpdate, touch_screen_input_system)
            .add_systems(Update, (carry_a_card, forget_the_carry).chain());
        app.world_mut().spawn(Window {
            resolution: (1000, 480).into(),
            ..default()
        });
        let card = app
            .world_mut()
            .spawn((HandCardVisual { object: land }, crate::hud::HandRowCard))
            .id();
        (app, card)
    }

    fn finger(app: &mut App, card: Entity, phase: TouchPhase, y: f32) {
        let hit = HitData::new(Entity::PLACEHOLDER, 0.0, None, None);
        app.world_mut()
            .resource_mut::<HoverMap>()
            .entry(PointerId::Touch(4))
            .or_default()
            .insert(card, hit);
        app.world_mut().write_message(TouchInput {
            phase,
            id: 4,
            window: Entity::PLACEHOLDER,
            force: None,
            position: Vec2::new(300.0, y),
        });
        app.update();
    }

    fn copies(app: &mut App) -> usize {
        let world = app.world_mut();
        world
            .query_filtered::<(), With<CarriedCard>>()
            .iter(world)
            .count()
    }

    #[test]
    fn a_land_let_go_over_the_table_is_played_and_one_let_go_in_the_hand_is_not() {
        for (y, played) in [(120.0, 1), (400.0, 0)] {
            let (mut app, card) = hand();
            finger(&mut app, card, TouchPhase::Started, 450.0);
            finger(&mut app, card, TouchPhase::Moved, 300.0);
            assert_eq!(copies(&mut app), 1);
            assert!(app.world().resource::<Duel>().hand_carried);
            finger(&mut app, card, TouchPhase::Moved, y);
            finger(&mut app, card, TouchPhase::Ended, y);
            assert_eq!(copies(&mut app), 0, "the copy goes with the finger");
            let duel = app.world().resource::<Duel>();
            assert_eq!(duel.outbox().len(), played, "let go at {y}");
            assert!(duel.armed.is_none());
        }
    }

    #[test]
    fn over_a_hand_that_peeks_the_way_up_carries_nothing() {
        let (mut app, card) = hand();
        app.world_mut()
            .resource_mut::<Duel>()
            .hand_drawer
            .swipe(false);
        finger(&mut app, card, TouchPhase::Started, 450.0);
        finger(&mut app, card, TouchPhase::Moved, 120.0);
        assert_eq!(copies(&mut app), 0);
        finger(&mut app, card, TouchPhase::Ended, 120.0);
        assert!(app.world().resource::<Duel>().outbox().is_empty());
    }

    #[test]
    fn a_carry_taken_from_the_finger_plays_nothing() {
        let (mut app, card) = hand();
        finger(&mut app, card, TouchPhase::Started, 450.0);
        finger(&mut app, card, TouchPhase::Moved, 120.0);
        finger(&mut app, card, TouchPhase::Canceled, 120.0);
        assert_eq!(copies(&mut app), 0);
        assert!(app.world().resource::<Duel>().outbox().is_empty());
        app.update();
        assert!(!app.world().resource::<Duel>().hand_carried);
    }
}
