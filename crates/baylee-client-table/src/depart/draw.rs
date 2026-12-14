use super::{DepartRoot, Flight, Leaving, spawn_root};
use baylee_client_core::layout::PileKind;
use baylee_core::ids::ObjectId;
use baylee_view::{LogEvent, LogObject};
use bevy::{
    prelude::*,
    ui::{ComputedNode, UiGlobalTransform},
};
use std::collections::BTreeMap;

const MAX_DRAW_FLIGHTS: usize = 8;
const DRAW_STAGGER: f32 = 0.045;

#[derive(Resource, Default)]
pub(crate) struct Draws {
    view: Option<(u32, usize)>,
    active: BTreeMap<ObjectId, Option<f32>>,
}

impl Draws {
    pub(super) fn release(&mut self, card: ObjectId) {
        self.active.remove(&card);
    }

    pub(super) fn contains(&self, card: ObjectId) -> bool {
        self.active.contains_key(&card)
    }
}

#[derive(Component)]
pub(crate) struct InFlight;

pub(crate) fn track(
    mut commands: Commands,
    duel: Res<crate::Duel>,
    prefs: Res<crate::prefs::Prefs>,
    time: Res<Time>,
    mut draws: ResMut<Draws>,
    mut row: Query<
        (
            Entity,
            &crate::hud::HandCardVisual,
            &mut Visibility,
            Has<InFlight>,
        ),
        With<crate::hud::HandRowCard>,
    >,
) {
    let log = duel.log.entries();
    let before = draws.view.replace((duel.perspective_epoch, log.len()));
    let still = prefs.all().reduce_motion || duel.replay.is_some();
    if let Some(view) = &duel.view
        && let Some((epoch, from)) = before
        && epoch == duel.perspective_epoch
        && from <= log.len()
        && !still
    {
        draws.active.retain(|id, pending| {
            if let Some(age) = pending {
                *age += time.delta_secs();
            }
            pending.is_none_or(|age| age < 0.55) && view.hand.iter().any(|card| card.id == *id)
        });
        for line in &log[from..] {
            if let LogEvent::Drew { player, cards } = &line.event
                && *player == view.seat
                && line.phase.is_some()
            {
                for (card, order) in cards.iter().take(MAX_DRAW_FLIGHTS).zip(0_u8..) {
                    if let LogObject::Known { id, .. } = card
                        && draws.active.len() < MAX_DRAW_FLIGHTS
                        && view.hand.iter().any(|card| card.id == *id)
                    {
                        draws
                            .active
                            .entry(*id)
                            .or_insert(Some(-f32::from(order) * DRAW_STAGGER));
                    }
                }
            }
        }
    } else {
        draws.active.clear();
    }
    for (entity, visual, mut visibility, hidden) in &mut row {
        let moving = draws.active.contains_key(&visual.object);
        if moving != hidden {
            *visibility = if moving {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            if moving {
                commands.entity(entity).insert(InFlight);
            } else {
                commands.entity(entity).remove::<InFlight>();
            }
        }
    }
}

pub(crate) fn begin(
    mut commands: Commands,
    mut draws: ResMut<Draws>,
    (duel, shown, textures): (
        Res<crate::Duel>,
        Res<crate::table::ShownRig>,
        Res<crate::textures::CardTextures>,
    ),
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    roots: Query<Entity, With<DepartRoot>>,
    row: Query<
        (
            &crate::hud::HandCardVisual,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        With<crate::hud::HandRowCard>,
    >,
) {
    if !draws.active.values().any(Option::is_some) {
        return;
    }
    let (Some(view), Some(rig), Ok(window)) = (&duel.view, shown.rig(), windows.single()) else {
        return;
    };
    let Some(slot) = duel.drawn_slot(view.seat) else {
        return;
    };
    let lens = crate::table::Lens::new(rig, crate::hud::scale::space(window, ui.as_deref()));
    let Some(from) = lens.project(slot.pile_center(PileKind::Library)) else {
        return;
    };
    let mut root = roots.iter().next();
    for (visual, computed, place) in &row {
        let Some(pending @ Some(_)) = draws.active.get_mut(&visual.object) else {
            continue;
        };
        if pending.is_some_and(|age| age < 0.0) || computed.size().min_element() < 1.0 {
            continue;
        }
        let to = place.translation * computed.inverse_scale_factor;
        let flight = Flight::draw(from, to);
        let pose = flight.pose();
        let width = crate::hud::HAND_CARD_W;
        let height = crate::hud::HAND_CARD_H;
        let card = commands
            .spawn((
                Leaving {
                    flight,
                    hand: Some(visual.object),
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(pose.at.x - width * 0.5),
                    top: px(pose.at.y - height * 0.5),
                    width: px(width),
                    height: px(height),
                    border_radius: BorderRadius::all(px(5)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                UiTransform::from_scale(Vec2::splat(pose.scale)),
                ImageNode::new(textures.procedural_back()),
                crate::event_cosmetics::HiddenPreview(view.seat),
                BoxShadow::new(
                    Color::srgba(0.0, 0.0, 0.0, 0.50),
                    px(0),
                    px(5),
                    px(1),
                    px(12),
                ),
                Pickable::IGNORE,
            ))
            .id();
        let root = *root.get_or_insert_with(|| spawn_root(&mut commands));
        commands.entity(root).add_child(card);
        *pending = None;
    }
}
