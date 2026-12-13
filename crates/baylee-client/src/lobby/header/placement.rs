//! Positioning for measured header menus.
use super::{HeaderPopover, PopoverMotion, kit_header, px_fixed};
use bevy::prelude::*;

/// Centers any open [`HeaderPopover`] beneath its trigger button in the header,
/// aligns the speech-bubble pointer (`PopoverNipple`) directly under the
/// button's horizontal center, and eases its open animation.
#[allow(clippy::type_complexity)]
pub(in crate::lobby) fn place_header_popovers(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut motion: ResMut<PopoverMotion>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    triggers: Query<
        (
            &kit_header::HeaderTrigger,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        Without<HeaderPopover>,
    >,
    mut popovers: Query<(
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
    let win_width = windows.iter().next().map_or(1280.0, |w| {
        crate::hud::scale::desktop_dimensions(w, ui.as_deref()).0
    });
    for (pop, computed, mut node, mut transform, mut shown) in &mut popovers {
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

        let Some((_, trig_node, trig_global)) =
            triggers.iter().find(|(trig, ..)| **trig == pop.trigger)
        else {
            continue;
        };
        let trig_scale = trig_node.inverse_scale_factor;
        let trig_size = trig_node.size() * trig_scale;
        if trig_size.x <= 0.0 {
            continue;
        }
        let trig_center = trig_global.translation * trig_scale;
        let anchor_x = trig_center.x;
        let anchor_bottom = trig_center.y + trig_size.y * 0.5;
        let measured_width = computed.size().x * computed.inverse_scale_factor;
        if measured_width <= 0.0 {
            continue;
        }
        let pop_width = measured_width;
        let margin = 12.0;
        let max_left = (win_width - pop_width - margin).max(margin);
        let left = (anchor_x - pop_width * 0.5).clamp(margin, max_left);
        let top = anchor_bottom + 8.0;
        let nipple_left = (anchor_x - left - 7.0).clamp(16.0, (pop_width - 30.0).max(16.0));
        let mut nip_changed = false;
        if let Ok(mut nip) = nipples.get_mut(pop.nipple)
            && (nip.left != px_fixed(nipple_left) || nip.right != Val::Auto)
        {
            nip.left = px_fixed(nipple_left);
            nip.right = Val::Auto;
            nip_changed = true;
        }
        if node.left != px_fixed(left)
            || node.right != Val::Auto
            || node.top != px_fixed(top)
            || nip_changed
        {
            node.left = px_fixed(left);
            node.right = Val::Auto;
            node.top = px_fixed(top);
            // Layout must consume this position before any pixels are shown.
            continue;
        }
        if *shown != Visibility::Inherited {
            *shown = Visibility::Inherited;
        }
    }
}
