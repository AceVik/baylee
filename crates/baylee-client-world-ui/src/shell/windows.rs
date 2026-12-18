//! Capture only the title strip. The window can be rebuilt on a new realm
//! snapshot during a drag, so offsets belong to panel kinds, never entities.
use super::Canvas;
use crate::input::{Action, Draft, Panel, button};
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls, feel::Feel, glyph, scale, tokens};
use bevy::{prelude::*, window::PrimaryWindow};
use std::{
    collections::HashMap,
    mem::{Discriminant, discriminant},
};

#[derive(Component)]
pub(crate) struct Floating(Entity);

impl Canvas<'_, '_, '_> {
    pub(crate) fn movable(&mut self, pane: Entity, header: Entity) {
        self.cmd
            .entity(pane)
            .insert((Floating(header), super::motion::Piece::Window));
        self.cmd.entity(header).insert(Pickable::default());
    }

    pub(crate) fn close_icon(&mut self, parent: Entity) {
        let m = self.kit.m;
        let label = self.tr(Phrase::ShellClose);
        let id = self.node(
            parent,
            Node {
                width: Val::Px(m.hit),
                height: Val::Px(m.hit),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
        );
        let fill = Color::WHITE.with_alpha(0.055);
        self.cmd.entity(id).insert((
            button("close", Action::Close),
            Role::Button,
            Pickable::default(),
            AccessibleLabel::new(label),
            controls::FocusTooltip,
            BackgroundColor(fill),
            Feel::tinting_to(fill, tokens::DANGER.with_alpha(0.32)),
        ));
        self.icon(id, glyph::CLOSE, m.text, tokens::INK);
        controls::attach_tooltip(self.cmd, id, self.kit, label);
    }
}

type Key = (bool, bool, Discriminant<Panel>);

#[derive(Default)]
pub(crate) struct Placement {
    offsets: HashMap<Key, Vec2>,
    grab: Option<(Key, Vec2)>,
}

fn constrain(origin: Vec2, extent: Vec2, space: Vec2, desired: Vec2) -> Vec2 {
    let room = (space - extent).max(Vec2::ZERO);
    let margin = (room * 0.5).min(Vec2::splat(6.));
    (origin + desired).clamp(margin, room - margin) - origin
}

#[allow(
    clippy::too_many_arguments,
    reason = "a system: each parameter is a resource or query it reads"
)]
pub(crate) fn position(
    draft: Res<Draft>,
    outside: Res<baylee_client_table::outside::OuterKeys>,
    scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    bounds: Query<(&ComputedNode, &UiGlobalTransform)>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform), With<Action>>,
    mut panes: Query<(Entity, &Floating, &mut UiTransform)>,
    mut placement: Local<Placement>,
) {
    let (Ok(window), Ok((pane, header, mut transform))) = (windows.single(), panes.single_mut())
    else {
        placement.grab = None;
        return;
    };
    let key = (
        draft.menu.is_some(),
        pane == header.0,
        discriminant(&draft.panel),
    );
    let mut offset = placement.offsets.get(&key).copied().unwrap_or_default();
    let Ok((node, pose)) = bounds.get(pane) else {
        return;
    };
    if node.size() != Vec2::ZERO {
        let physical = scale.0 * window.scale_factor();
        let cursor = scale::cursor(window, Some(&scale));
        if let (Some(mouse), Some(cursor)) = (mouse.filter(|_| !outside.report), cursor) {
            let at = cursor * physical;
            if mouse.just_pressed(MouseButton::Left)
                && bounds
                    .get(header.0)
                    .is_ok_and(|(n, t)| n.contains_point(*t, at))
                && !buttons.iter().any(|(n, t)| n.contains_point(*t, at))
            {
                placement.grab = Some((key, cursor - offset));
            }
            if let Some((owner, anchor)) = placement.grab {
                if owner == key
                    && (mouse.pressed(MouseButton::Left) || mouse.just_released(MouseButton::Left))
                {
                    offset = cursor - anchor;
                }
                if owner != key || !mouse.pressed(MouseButton::Left) {
                    placement.grab = None;
                }
            }
        } else {
            placement.grab = None;
        }
        let applied = match transform.translation {
            Val2 {
                x: Val::Px(x),
                y: Val::Px(y),
            } => Vec2::new(x, y),
            _ => Vec2::ZERO,
        };
        let origin = (pose.translation - node.size() * 0.5) / physical - applied;
        offset = constrain(
            origin,
            node.size() / physical,
            scale::space(window, Some(&scale)),
            offset,
        );
        placement.offsets.insert(key, offset);
    }
    let next = Val2::px(offset.x, offset.y);
    if transform.translation != next {
        transform.translation = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_keeps_the_whole_dialog_visible_even_after_a_resize() {
        let origin = Vec2::new(700., 120.);
        let extent = Vec2::new(500., 480.);
        let space = Vec2::new(1280., 720.);
        assert_eq!(
            constrain(origin, extent, space, Vec2::new(-200., 30.)),
            Vec2::new(-200., 30.)
        );
        assert_eq!(
            origin + constrain(origin, extent, space, Vec2::splat(5000.)),
            Vec2::new(774., 234.)
        );
        assert_eq!(
            origin + constrain(origin, extent, extent, Vec2::splat(-5000.)),
            Vec2::ZERO
        );
    }
}
