//! Measured placement of the seat's detail card.
use super::{Panel, motion, scale};
use bevy::prelude::*;

const EDGE: f32 = 12.;
const GAP: f32 = 16.;

/// Keep all four corners of a rotated plate clear, even when the pointer
/// enters at its edge. Bevy's inverse factor includes both DPI and `UiScale`.
fn bounds(owner: &ComputedNode, position: &UiGlobalTransform) -> Rect {
    let axes = position.matrix2;
    let extent = axes.x_axis.abs() * owner.size().x + axes.y_axis.abs() * owner.size().y;
    let factor = owner.inverse_scale_factor();
    Rect::from_center_size(position.translation * factor, extent * factor)
}

/// Use the largest readable placement that avoids the whole owner. A chip
/// on the bottom strip gets the space above it. A tall mid-table card can
/// move to either side before it has to shrink.
fn fit(owner: Rect, size: Vec2, canvas: Vec2) -> Option<(Vec2, f32)> {
    let lo = Vec2::splat(EDGE);
    let hi = canvas - lo;
    let mut best = None;
    let mut scale = 0.;
    for (start, end) in [
        (lo.with_y(owner.max.y + GAP), hi),
        (lo, hi.with_y(owner.min.y - GAP)),
        (lo.with_x(owner.max.x + GAP), hi),
        (lo, hi.with_x(owner.min.x - GAP)),
    ] {
        let min = start.max(lo);
        let max = end.min(hi);
        let available = ((max - min) / size).min_element().min(1.);
        if available > scale {
            scale = available;
            let half = size * (0.5 * scale);
            let near = min + half;
            let center = owner.center().clamp(near, (max - half).max(near));
            best = Some((center, scale));
            if scale >= 1. {
                break;
            }
        }
    }
    best
}

/// The panel starts hidden and layout has already run. Move its actual
/// pixels and all its descendants to the final anchor on the first frame.
fn move_tree(
    entity: Entity,
    center: Vec2,
    scale: f32,
    children: &Query<&Children>,
    transforms: &mut Query<(&ComputedNode, &mut UiGlobalTransform)>,
) {
    let Ok((_, current)) = transforms.get(entity) else {
        return;
    };
    let origin = current.translation;
    let ratio = scale / current.matrix2.x_axis.length().max(f32::EPSILON);
    for target in std::iter::once(entity).chain(children.iter_descendants(entity)) {
        if let Ok((_, mut at)) = transforms.get_mut(target) {
            *at = UiGlobalTransform::from(bevy::math::Affine2 {
                matrix2: at.matrix2 * ratio,
                translation: center + (at.translation - origin) * ratio,
            });
        }
    }
}

/// Wait for measured glyphs, then anchor once at the real transformed edge
/// of the owner. Never feed an animated size back into the anchor.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub(crate) fn place(
    mut commands: Commands,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    children: Query<&Children>,
    mut transforms: Query<(&ComputedNode, &mut UiGlobalTransform)>,
    mut panels: Query<(
        Entity,
        &mut Panel,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
        &mut UiTransform,
    )>,
) {
    let Ok((entity, mut panel, measured, mut node, mut visibility, mut transform)) =
        panels.single_mut()
    else {
        return;
    };
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    if let Some((t, from)) = panel.closing {
        let next = motion::step(t, motion::ZOOM_OUT, time.delta_secs(), still);
        transform.scale = Vec2::splat(from * motion::shutting(next));
        if next >= 1. {
            commands.entity(entity).try_despawn();
        } else {
            panel.closing = Some((next, from));
        }
        return;
    }
    let (Ok(window), Ok((owner, position))) = (windows.single(), transforms.get(panel.source))
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let factor = measured.inverse_scale_factor();
    let canvas = scale::space(window, ui.as_deref());
    let size = measured.unrounded_size() * factor;
    if size.min_element() <= 0. || owner.size().min_element() <= 0. {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let Some((center, fit)) = fit(bounds(owner, position), size, canvas) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let at = center - size * 0.5;
    if panel.progress < 1. {
        panel.progress = motion::step(panel.progress, motion::ZOOM_IN, time.delta_secs(), still);
    }
    let scale = fit * motion::opening(panel.progress).min(1.);
    if node.left != px(at.x) || node.top != px(at.y) {
        node.left = px(at.x);
        node.top = px(at.y);
        move_tree(entity, center / factor, scale, &children, &mut transforms);
    }
    if transform.scale != Vec2::splat(scale) {
        transform.scale = Vec2::splat(scale);
    }
    visibility.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::{seatplate::SeatPlate, test_support::ViewBuilder};
    use baylee_core::ids::PlayerId;

    #[test]
    fn a_tall_card_uses_the_side_of_a_rotated_plate_instead_of_covering_it() {
        let canvas = Vec2::new(1280., 720.);
        let owner = ComputedNode {
            size: Vec2::new(600., 120.),
            inverse_scale_factor: 0.5,
            ..default()
        };
        let position = UiGlobalTransform::from(bevy::math::Affine2::from_scale_angle_translation(
            Vec2::ONE,
            std::f32::consts::FRAC_PI_2,
            canvas,
        ));
        let rect = bounds(&owner, &position);
        assert!(rect.size().abs_diff_eq(Vec2::new(60., 300.), 0.001));
        for height in [470., 970.] {
            let size = Vec2::new(400., height);
            let (center, scale) = fit(rect, size, canvas).unwrap();
            let card = Rect::from_center_size(center, size * scale);
            assert!(card.min.x >= rect.max.x + GAP - 0.01);
            assert!(card.min.y >= EDGE - 0.01 && card.max.y <= canvas.y - EDGE + 0.01);
            assert!((scale - (696. / height).min(1.)).abs() < 0.001);
        }
    }

    #[test]
    fn the_first_measured_frame_clears_the_bottom_strip_at_every_ui_scale() {
        for step in [0.75, 1., 1.25, 1.75] {
            let mut app = App::new();
            app.init_resource::<Time>()
                .insert_resource(UiScale(step))
                .add_systems(PostUpdate, place);
            let world = app.world_mut();
            let mut window = Window::default();
            window.resolution.set(1280. * step, 720. * step);
            world.spawn(window);
            let physical = 2. * step;
            let measured = |size: Vec2| ComputedNode {
                size: size * physical,
                unrounded_size: size * physical,
                inverse_scale_factor: 1. / physical,
                ..default()
            };
            let source = world
                .spawn((
                    measured(Vec2::new(220., 56.)),
                    UiGlobalTransform::from_translation(Vec2::new(122., 665.) * physical),
                ))
                .id();
            let view = ViewBuilder::new(2).build();
            let panel = world
                .spawn((
                    Panel {
                        source,
                        plate: SeatPlate::of(&view, PlayerId::new(0)).unwrap(),
                        words: String::new(),
                        turn: false,
                        waiting: false,
                        lang: baylee_client_core::i18n::Lang::De,
                        progress: 1.,
                        closing: None,
                    },
                    Node::default(),
                    Visibility::Hidden,
                    measured(Vec2::new(400., 410.)),
                    UiGlobalTransform::from_translation(Vec2::splat(900.)),
                ))
                .id();
            let child = world
                .spawn((
                    ChildOf(panel),
                    measured(Vec2::splat(10.)),
                    UiGlobalTransform::from_translation(Vec2::splat(930.)),
                ))
                .id();
            app.update();
            let world = app.world();
            assert_eq!(world.get::<Visibility>(panel), Some(&Visibility::Inherited));
            let pos = |e| world.get::<UiGlobalTransform>(e).unwrap().translation;
            let center = pos(panel) / physical;
            assert!(
                center.abs_diff_eq(Vec2::new(212., 416.), 0.01),
                "{center:?} at {step}"
            );
            assert!((pos(child) - pos(panel)).abs_diff_eq(Vec2::splat(30.), 0.01));
        }
    }
}
