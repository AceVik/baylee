//! A tap or key in the tray gets the same destination feedback as a drop.
//! The real tile stays in layout and continues to own all input.
use super::{BuildPress, LobbyState, Press, Zone, cards::Picture, px_fixed, tokens};
use crate::buildui::PoolRowAt;
use crate::lobby::{HoverCard, thumbnails};
use bevy::{prelude::*, ui::UiGlobalTransform};

#[derive(Default)]
pub(crate) struct Arrival {
    waiting: Option<(usize, Zone, Option<Vec2>)>,
    flight: Option<Flight>,
}

struct Flight {
    target: Entity,
    picture: Option<Entity>,
    start: Vec2,
    age: f32,
}

impl Flight {
    fn clear(&self, commands: &mut Commands) {
        if let Some(id) = self.picture {
            commands.entity(id).try_despawn();
        }
        commands.entity(self.target).try_remove::<BoxShadow>();
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn arrive(
    mut commands: Commands,
    mut state: ResMut<LobbyState>,
    mut current: Local<Arrival>,
    pool: Query<(&Press, &ComputedNode, &UiGlobalTransform), With<PoolRowAt>>,
    cards: Query<(
        Entity,
        &Picture,
        &ComputedNode,
        &UiGlobalTransform,
        &HoverCard,
    )>,
    hand: Option<Res<crate::lobby::carry::Hand>>,
    prefs: Res<crate::prefs::Prefs>,
    time: Res<Time<Real>>,
) {
    let board = &mut state.bypass_change_detection().build.board;
    if !board.active || prefs.all().reduce_motion {
        if let Some(old) = current.flight.take() {
            old.clear(&mut commands);
        }
        board.arriving = None;
        current.waiting = None;
        return;
    }
    if let Some((slot, zone)) = board.arriving.take() {
        let start = pool.iter().find_map(|(press, node, at)| {
            (*press == Press::Build(BuildPress::AddFromPool(slot, false)) && node.size().y > 0.)
                .then_some(at.translation * node.inverse_scale_factor())
        });
        current.waiting = Some((
            slot,
            zone,
            start.filter(|_| hand.as_ref().is_none_or(|h| h.dropped.is_none())),
        ));
        return;
    }
    if let Some((slot, zone, start)) = current.waiting {
        if let Some((target, _, node, _, hover)) = cards
            .iter()
            .find(|(_, p, n, _, _)| p.0.slot == slot && p.0.zone == zone && n.size().y > 0.)
        {
            if let Some(old) = current.flight.take() {
                old.clear(&mut commands);
            }
            let width = (node.size().x * node.inverse_scale_factor()).min(100.);
            let picture = start
                .filter(|_| !state.build.reads_text && hover.url.is_some())
                .map(|_| {
                    let id = thumbnails::spawn_sized(
                        &mut commands,
                        hover,
                        px_fixed(width),
                        px_fixed(width * 1.4),
                        px_fixed(5.),
                    );
                    commands
                        .entity(id)
                        .insert((GlobalZIndex(tokens::z::TOOLTIP), Pickable::IGNORE))
                        .entry::<Node>()
                        .and_modify(|mut n| {
                            n.position_type = PositionType::Absolute;
                        });
                    id
                });
            current.flight = Some(Flight {
                target,
                picture,
                start: start.unwrap_or_default(),
                age: 0.,
            });
            current.waiting = None;
        } else if state.lobby.builder().count_of(slot, zone) == 0 {
            current.waiting = None;
        }
    }
    let Some(flight) = current.flight.as_mut() else {
        return;
    };
    flight.age += time.delta_secs().min(0.06);
    let Ok((_, _, node, at, _)) = cards.get(flight.target) else {
        flight.clear(&mut commands);
        current.flight = None;
        return;
    };
    let t = (flight.age / 0.22).min(1.);
    if let Some(id) = flight.picture {
        if t < 1. {
            let width = (node.size().x * node.inverse_scale_factor()).min(100.);
            let dest = (at.translation - node.size() * 0.5) * node.inverse_scale_factor();
            let pos = (flight.start - Vec2::new(width * 0.5, width * 0.7))
                .lerp(dest, 1. - (1. - t).powi(3));
            commands
                .entity(id)
                .insert(UiTransform::from_translation(Val2::px(pos.x, pos.y)));
        } else {
            commands.entity(id).try_despawn();
            flight.picture = None;
        }
    }
    let glow = ((flight.age - 0.18) / 0.38).clamp(0., 1.);
    if glow < 1. {
        commands.entity(flight.target).insert(BoxShadow::new(
            tokens::GOLD.with_alpha((glow * std::f32::consts::PI).sin() * 0.9),
            px(0),
            px(0),
            px(4),
            px(10),
        ));
    } else {
        flight.clear(&mut commands);
        current.flight = None;
    }
}
