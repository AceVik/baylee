//! A departing pane leaves only its glass and rim. No text, action,
//! pointer listener, avatar handle or sensitive data outlives a sheet.
use super::Piece;
use baylee_client_kit::{motion, px_fixed, tokens};
use bevy::{ecs::system::SystemParam, prelude::*};

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) extent: Vec2,
    pub(super) origin: Vec2,
}

impl Frame {
    pub(super) fn read(node: &ComputedNode, pose: &UiGlobalTransform) -> Option<Self> {
        let factor = node.inverse_scale_factor();
        let extent = node.size() * factor;
        let origin = pose.translation * factor - extent * 0.5;
        (extent.is_finite() && origin.is_finite() && extent.min_element() > 0.)
            .then_some(Self { extent, origin })
    }
}

#[derive(Component)]
struct Veil;

#[derive(Component)]
pub(super) struct Departure(f32);

type Closing = (
    Entity,
    &'static mut Departure,
    &'static mut UiTransform,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
);

/// The veil behind an open window, which no departing window is.
type VeilLayer<'w, 's> =
    Query<'w, 's, (Entity, &'static mut BackgroundColor), (With<Veil>, Without<Departure>)>;

#[derive(SystemParam)]
pub(crate) struct Effects<'w, 's> {
    veil: VeilLayer<'w, 's>,
    departing: Query<'w, 's, Closing, Without<Piece>>,
}

impl Effects<'_, '_> {
    pub(super) fn veil(&mut self, commands: &mut Commands, root: Entity, alpha: f32) {
        let tint = Color::srgba(0.018, 0.044, 0.069, alpha);
        if let Ok((id, mut color)) = self.veil.single_mut() {
            if alpha <= 0. {
                commands.entity(id).despawn();
            } else if color.0 != tint {
                color.0 = tint;
            }
        } else if alpha > 0. {
            commands.spawn((
                Veil,
                Pickable::IGNORE,
                ChildOf(root),
                ZIndex(100),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(tint),
            ));
        }
    }

    #[allow(
        clippy::float_cmp,
        reason = "a step that did not move returns the same number, exactly"
    )]
    pub(super) fn close(
        &mut self,
        commands: &mut Commands,
        root: Entity,
        frame: Option<Frame>,
        dt: f32,
        cancel: bool,
    ) {
        for (entity, mut progress, mut tf, mut bg, mut edge) in &mut self.departing {
            let t = motion::step(progress.0, motion::ZOOM_OUT, dt, cancel || frame.is_some());
            if t >= 1. {
                commands.entity(entity).despawn();
                continue;
            }
            if progress.0 == t {
                continue;
            }
            progress.0 = t;
            let strength = (1. - t).powi(2);
            tf.scale = Vec2::splat(1. - 0.055 * t);
            tf.translation = Val2::px(0., t * 9.);
            bg.0.set_alpha(0.58 * strength);
            *edge = BorderColor::all(tokens::GOLD.with_alpha(0.32 * strength));
        }
        if let Some(Frame { extent, origin }) = frame
            && !cancel
        {
            commands.spawn((
                Departure(0.),
                ChildOf(root),
                Pickable::IGNORE,
                ZIndex(10),
                Node {
                    position_type: PositionType::Absolute,
                    left: px_fixed(origin.x),
                    top: px_fixed(origin.y),
                    width: px_fixed(extent.x),
                    height: px_fixed(extent.y),
                    border_radius: BorderRadius::all(px_fixed(20.)),
                    border: UiRect::all(px_fixed(1.)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.045, 0.082, 0.133, 0.58)),
                BorderColor::all(tokens::GOLD.with_alpha(0.32)),
            ));
        }
    }
}
