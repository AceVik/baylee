//! Measured placement of the seat's detail card.
use super::{Panel, hint_bounds, motion, scale};
use bevy::prelude::*;

const EDGE: f32 = 12.;
const GAP: f32 = 16.;

/// Keep the decorative frame inside the cutout-safe part of the window.
pub(in crate::hud::hint) fn area(
    window: &Window,
    ui: Option<&UiScale>,
    edges: Option<&scale::SafeEdges>,
) -> Rect {
    let canvas = scale::space(window, ui);
    let margin = edges.map_or(Vec2::ZERO, |e| e.margin(window, ui.map_or(1., |s| s.0)));
    let hi = canvas - margin;
    let lo = hi - scale::SafeEdges::content_size(canvas, margin);
    Rect::from_corners(lo, hi)
}

/// Use the largest readable placement that avoids the whole owner. A chip
/// on the bottom strip gets the space above it. A tall mid-table card can
/// move to either side before it has to shrink.
fn fit(owner: Rect, size: Vec2, area: Rect) -> Option<(Vec2, f32)> {
    // Stay beside the source even when it lies outside the available room.
    let lo = area.min + Vec2::splat(EDGE);
    let hi = area.max - Vec2::splat(EDGE);
    let mut best = None;
    let mut scale = 0.;
    let above = (lo, hi.with_y(owner.min.y - GAP));
    let right = (lo.with_x(owner.max.x + GAP), hi);
    let left = (lo, hi.with_x(owner.min.x - GAP));
    let below = (lo.with_y(owner.max.y + GAP), hi);
    // A chip on the lower strip needs the play area above it. At a board in
    // mid-table prefer the sides, leaving the pointed player's cards visible.
    let sides = if owner.min.y >= area.max.y - 112. {
        [above, right, left, below]
    } else {
        [right, left, below, above]
    };
    for (start, end) in sides {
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

/// Reserve the hand first, then consider all four sides of the decision.
pub fn beside(owner: Rect, size: Vec2, safe: Rect, question: Option<Rect>) -> Option<(Vec2, f32)> {
    let limit = (safe.width() / (3. * size.x)).min(1.);
    let size = size * limit;
    let try_in = |r: Rect| fit(owner, size, r).map(|(center, k)| (center, k * limit));
    let Some(q) = question
        .map(|q| q.intersect(safe))
        .filter(|q| !q.is_empty())
    else {
        return try_in(safe);
    };
    [
        Rect {
            min: safe.min,
            max: safe.max.with_y(q.min.y),
        },
        Rect {
            min: safe.min,
            max: safe.max.with_x(q.min.x),
        },
        Rect {
            min: safe.min.with_x(q.max.x),
            max: safe.max,
        },
        Rect {
            min: safe.min.with_y(q.max.y),
            max: safe.max,
        },
    ]
    .into_iter()
    .filter_map(try_in)
    .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// The sheet meets the safe edge and fills the available height in landscape.
pub fn sheet(size: Vec2, safe: Rect) -> Option<(Vec2, f32)> {
    let k = (safe.size() / size).min_element();
    (k > 0. && k.is_finite())
        .then_some((Vec2::new(safe.max.x - size.x * k * 0.5, safe.center().y), k))
}

fn fade_shade(panel: &Panel, shades: &mut Query<&mut BackgroundColor>, amount: f32) {
    if let Some(shade) = panel.shade
        && let Ok(mut color) = shades.get_mut(shade)
    {
        color.set_if_neq(BackgroundColor(Color::srgba(
            0.005,
            0.012,
            0.025,
            0.56 * amount,
        )));
    }
}

/// The panel starts hidden and layout has already run. Move its actual
/// pixels and all its descendants to the final anchor on the first frame.
pub(in crate::hud::hint) fn move_tree(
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

use super::face::{OriginalInk, reveal};

/// Wait for measured glyphs, then anchor once at the real transformed edge
/// of the owner. Never feed an animated size back into the anchor.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub(crate) fn place(
    mut commands: Commands,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    edges: Option<Res<scale::SafeEdges>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut shades: Query<&mut BackgroundColor>,
    duel: Option<Res<crate::Duel>>,
    questions: Query<Entity, With<crate::hud::ledge::drawer::DrawerZoom>>,
    mut inks: Query<(&mut TextColor, Option<&OriginalInk>)>,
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
        fade_shade(&panel, &mut shades, panel.progress * (1. - next));
        transform.scale = Vec2::splat(from * motion::shutting(next));
        if next >= 1. {
            panel.remove(&mut commands, entity);
        } else {
            panel.closing = Some((next, from));
        }
        return;
    }
    let Ok(window) = windows.single() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let factor = measured.inverse_scale_factor();
    let safe = area(window, ui.as_deref(), edges.as_deref());
    let size = measured.unrounded_size() * factor;
    if size.min_element() <= 0. {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let anchor = if panel.shade.is_some() {
        sheet(size, safe)
    } else {
        let mut room = safe;
        if duel.as_ref().is_some_and(|d| d.view.is_some()) {
            room.max.y -= crate::hud::HAND_ZONE_H;
        }
        let question = questions
            .iter()
            .filter_map(|e| transforms.get(e).ok())
            .map(|(n, t)| hint_bounds(n, t))
            .reduce(|a, b| a.union(b));
        transforms
            .get(panel.source)
            .ok()
            .filter(|(owner, _)| owner.size().min_element() > 0.)
            .and_then(|(owner, position)| {
                beside(hint_bounds(owner, position), size, room, question)
            })
    };
    let Some((center, fit)) = anchor else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };

    if panel.progress < 1. {
        panel.progress = motion::step(panel.progress, 0.12, time.delta_secs(), still);
        reveal(&mut commands, entity, panel.progress, &children, &mut inks);
    }
    fade_shade(&panel, &mut shades, panel.progress);
    let scale = fit;
    let center = center + Vec2::Y * 6. * (1. - panel.progress);
    let at = center - size * 0.5;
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
    fn a_pinned_card_and_its_buttons_fit_even_a_tall_profile_between_cutouts() {
        let safe = Rect::from_corners(Vec2::new(44., 0.), Vec2::new(800., 390.));
        for size in [Vec2::new(920., 652.), Vec2::new(920., 720.)] {
            let (at, scale) = sheet(size, safe).unwrap();
            let rect = Rect::from_center_size(at, size * scale);
            assert!(rect.max.abs_diff_eq(safe.max, 0.01));
            assert!(rect.min.x >= safe.min.x && rect.min.y.abs() < 0.01);
            assert!(scale * 84. >= 44.);
        }
    }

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
        let rect = hint_bounds(&owner, &position);
        assert!(rect.size().abs_diff_eq(Vec2::new(60., 300.), 0.001));
        for height in [470., 970.] {
            let size = Vec2::new(400., height);
            let (center, scale) = fit(rect, size, Rect::from_corners(Vec2::ZERO, canvas)).unwrap();
            let card = Rect::from_center_size(center, size * scale);
            assert!(card.min.x >= rect.max.x + GAP - 0.01);
            assert!(card.min.y >= EDGE - 0.01 && card.max.y <= canvas.y - EDGE + 0.01);
            assert!((scale - (696. / height).min(1.)).abs() < 0.001);
        }
    }

    #[test]
    fn a_plate_in_the_middle_leaves_the_board_above_it_visible() {
        let safe = Rect::new(0., 0., 1920., 960.);
        let plate = Rect::new(870., 530., 1050., 590.);
        let size = Vec2::new(500., 280.);
        let (centre, k) = beside(plate, size, safe, None).unwrap();
        let card = Rect::from_center_size(centre, k * size);
        assert!(card.min.x >= plate.max.x + GAP || card.max.x <= plate.min.x - GAP);
        assert!(card.size().abs_diff_eq(size, 0.01));
    }

    #[test]
    fn the_cutout_does_not_cover_either_end_of_the_detail_card() {
        let window = Window {
            resolution: bevy::window::WindowResolution::new(2400, 1080)
                .with_scale_factor_override(2.),
            ..default()
        };
        let edges = scale::SafeEdges::from_cutout(150, 0, 0, 0);
        let safe = area(&window, Some(&UiScale(0.75)), Some(&edges));
        let size = Vec2::new(400., 410.);
        for x in [130., 1470.] {
            let chip = Rect::from_center_size(Vec2::new(x, 650.), Vec2::new(86., 56.));
            let (center, scale) = fit(chip, size, safe).unwrap();
            let panel = Rect::from_center_size(center, size * scale);
            assert!(panel.min.x >= 100. + EDGE && panel.max.x <= 1500. - EDGE);
            assert!(panel.max.y <= chip.min.y - GAP);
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
                        shade: None,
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
