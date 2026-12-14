//! Positioning for measured header menus.
use super::{HeaderPopover, PopoverMotion, kit_header, px_fixed};
use bevy::prelude::*;

/// Centers any open [`HeaderPopover`] beneath its trigger button in the header,
/// aligns the speech-bubble pointer (`PopoverNipple`) directly under the
/// button's horizontal center, and eases its open animation.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(in crate::lobby) fn place_header_popovers(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut motion: ResMut<PopoverMotion>,
    triggers: Query<(Entity, &kit_header::HeaderTrigger, &ComputedNode)>,
    sizes: Query<&ComputedNode>,
    children: Query<&Children>,
    mut globals: Query<&mut UiGlobalTransform>,
    mut popovers: Query<(
        Entity,
        &ChildOf,
        &HeaderPopover,
        &ComputedNode,
        &mut Node,
        &mut UiTransform,
        &mut Visibility,
    )>,
    mut nipples: Query<&mut Node, Without<HeaderPopover>>,
) {
    if popovers.is_empty() {
        motion.last_trigger = None;
        motion.progress = 0.0;
        return;
    }
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, parent, pop, computed, mut node, mut transform, mut shown) in &mut popovers {
        if motion.last_trigger != Some(pop.trigger) {
            motion.last_trigger = Some(pop.trigger);
            motion.progress = if still { 1.0 } else { 0.0 };
        }
        if motion.progress < 1.0 {
            let step = if still {
                1.0
            } else {
                1.0 - (-22.0 * time.delta_secs()).exp()
            };
            motion.progress = (motion.progress + (1.0 - motion.progress) * step).min(1.0);
            if (1.0 - motion.progress) < 0.005 {
                motion.progress = 1.0;
            }
        }
        let t = motion.progress;
        let scale = Vec2::splat(0.985 + 0.015 * t);
        let y_offset = (1.0 - t) * -6.0;
        if transform.scale != scale || transform.translation != Val2::px(0.0, y_offset) {
            transform.scale = scale;
            transform.translation = Val2::px(0.0, y_offset);
        }

        let Some((trigger, _, trig_node)) = triggers
            .iter()
            .find(|(_, trig, size)| **trig == pop.trigger && size.size().cmpgt(Vec2::ZERO).all())
        else {
            continue;
        };
        let (Ok(root), Ok(root_at), Ok(button_at), Ok(current)) = (
            sizes.get(parent.parent()),
            globals.get(parent.parent()),
            globals.get(trigger),
            globals.get(entity),
        ) else {
            continue;
        };
        let inv = computed.inverse_scale_factor();
        if inv <= 0.0 || root.size().x <= 0.0 || !computed.size().cmpgt(Vec2::ZERO).all() {
            continue;
        }
        // Absolute offsets are relative to the safe root. The trigger's
        // transform, in contrast, includes the cutout and any top inset.
        let origin = root_at.translation - root.size() * 0.5;
        let button = (button_at.translation - origin) * inv;
        let anchor_x = button.x;
        let anchor_bottom = button.y + trig_node.size().y * inv * 0.5;
        // Pixel snapping can alternate between widths differing by a pixel
        // when the left edge changes. Avoid feeding that back into layout.
        let size = computed.unrounded_size() * inv;
        let pop_width = size.x;
        let room = (root.size().x * inv - pop_width).max(0.0);
        let margin = (room * 0.5).min(12.0);
        let max_left = room - margin;
        let left = (anchor_x - pop_width * 0.5).clamp(margin, max_left);
        let top = anchor_bottom + 8.0;
        let nipple_left = (anchor_x - left - 7.0).clamp(16.0, (pop_width - 30.0).max(16.0));
        // Do not wait for two consecutive layouts to agree. Position the
        // first measured frame, including the opening slide, before paint.
        if node.left != px_fixed(left) || node.right != Val::Auto || node.top != px_fixed(top) {
            node.left = px_fixed(left);
            node.right = Val::Auto;
            node.top = px_fixed(top);
            let center = origin + (Vec2::new(left, top + y_offset) + size * 0.5) / inv;
            let delta = center - current.translation;
            crate::lobby::menus::translate_tree(&mut globals, &children, entity, delta);
        }
        if let Ok(mut nip) = nipples.get_mut(pop.nipple)
            && (nip.left != px_fixed(nipple_left) || nip.right != Val::Auto)
        {
            nip.left = px_fixed(nipple_left);
            nip.right = Val::Auto;
            if let Ok(mut at) = globals.get_mut(pop.nipple) {
                *at = UiGlobalTransform::from(bevy::math::Affine2 {
                    matrix2: at.matrix2,
                    translation: Vec2::new(
                        origin.x + (left + nipple_left + 7.0) / inv,
                        at.translation.y,
                    ),
                });
            }
        }
        shown.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::{HeaderPopover, PopoverMotion, kit_header::HeaderTrigger, place_header_popovers};
    use bevy::prelude::*;

    fn measured(width: f32, height: f32) -> ComputedNode {
        let size = Vec2::new(width, height) * 3.0;
        ComputedNode {
            size,
            unrounded_size: size,
            inverse_scale_factor: 1.0 / 3.0,
            ..default()
        }
    }

    #[test]
    fn header_popover_uses_safe_root_and_reveals_on_first_measured_frame() {
        let mut app = App::new();
        let trigger = HeaderTrigger::Language;
        app.init_resource::<Time>()
            .insert_resource(PopoverMotion {
                last_trigger: Some(trigger),
                progress: 1.0,
            })
            .add_systems(Update, place_header_popovers);
        let world = app.world_mut();
        // A 900×400 safe area at (50, 10), with three physical pixels per unit.
        let root = world
            .spawn((
                measured(900.0, 400.0),
                UiGlobalTransform::from_xy(1500.0, 630.0),
            ))
            .id();
        world.spawn((
            trigger,
            ComputedNode::default(),
            UiGlobalTransform::default(),
        ));
        world.spawn((
            trigger,
            measured(60.0, 40.0),
            UiGlobalTransform::from_xy(2700.0, 105.0),
        ));
        let nipple = world.spawn(Node::default()).id();
        let holder = world
            .spawn((
                ChildOf(root),
                HeaderPopover { trigger, nipple },
                Node::default(),
                Visibility::Hidden,
                ComputedNode::default(),
                UiGlobalTransform::from_xy(900.0, 330.0),
            ))
            .id();
        world.entity_mut(nipple).insert(ChildOf(holder));
        let item = world
            .spawn((ChildOf(holder), UiGlobalTransform::from_xy(915.0, 360.0)))
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Visibility>(holder),
            Some(&Visibility::Hidden)
        );

        for width in [899.0, 900.0, 899.0] {
            let mut size = measured(300.0, 200.0);
            size.size.x = width;
            app.world_mut().entity_mut(holder).insert(size);
            app.update();
            let world = app.world();
            assert_eq!(
                world.get::<Visibility>(holder),
                Some(&Visibility::Inherited)
            );
            let node = world.get::<Node>(holder).unwrap();
            assert_eq!((node.left, node.top), (Val::Px(588.0), Val::Px(53.0)));
            let position = |entity| world.get::<UiGlobalTransform>(entity).unwrap().translation;
            let center = Vec2::new(788.0, 163.0) * 3.0;
            assert!(position(holder).abs_diff_eq(center, 0.001));
            assert!(position(item).abs_diff_eq(center + Vec2::new(15.0, 30.0), 0.001));
            assert!((position(nipple).x - 2700.0).abs() < 0.001);
        }
    }
}
