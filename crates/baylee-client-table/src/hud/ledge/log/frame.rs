//! Manual placement lives with the panel, so search and list redraws keep it.
//! The upper-left grip can grow the panel out of its default dock without
//! ever covering the toolbar, scrollbar or assistant.
use super::{EDGE, LogZoom, TOP_CLEAR, UiFonts, glyph, icon_tf, palette};
use bevy::picking::{
    events::{PointerDrag, PointerPress},
    pointer::PointerButton,
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Placement {
    /// Distances from the right and bottom edges, in interface pixels.
    pub(super) inset: Vec2,
    pub(super) size: Vec2,
}

impl Placement {
    fn read(node: &Node) -> Option<Self> {
        let (Val::Px(x), Val::Px(y), Val::Px(w), Val::Px(h)) =
            (node.right, node.bottom, node.width, node.height)
        else {
            return None;
        };
        Some(Self {
            inset: Vec2::new(x, y),
            size: Vec2::new(w, h),
        })
    }

    fn room(window: Vec2) -> Vec2 {
        (window - Vec2::new(EDGE, TOP_CLEAR)).max(Vec2::splat(EDGE))
    }

    pub(super) fn fit(self, window: Vec2) -> Self {
        let available = Self::room(window);
        let edge = Vec2::splat(EDGE);
        let size = self.size.min(available - edge).max(Vec2::ZERO);
        Self {
            size,
            inset: self.inset.min(available - size).max(edge),
        }
    }

    fn adjust(self, window: Vec2, delta: Vec2, resize: bool) -> Self {
        let mut next = self.fit(window);
        if resize {
            let room = Self::room(window) - next.inset;
            next.size = (next.size - delta).max(Vec2::new(340.0, 226.0)).min(room);
        } else {
            next.inset -= delta;
        }
        next.fit(window)
    }
}

pub(super) fn grip(commands: &mut Commands, fonts: &UiFonts, resize: bool) -> Entity {
    let mark = if resize { glyph::RESIZE } else { glyph::MOVE };
    commands
        .spawn((
            Node {
                width: px(26),
                height: percent(100),
                flex_grow: if resize { 0.0 } else { 1.0 },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::default(),
            children![(
                Text::new(mark.to_string()),
                icon_tf(fonts, 12.0),
                TextColor(palette::LOG_SOFT),
                Pickable::IGNORE,
            )],
        ))
        .observe(
            |mut press: On<PointerPress>, mut panels: Query<&mut LogZoom>| {
                press.propagate(false);
                if press.button == PointerButton::Primary
                    && press.count >= 2
                    && let Ok(mut panel) = panels.single_mut()
                {
                    panel.manual = None;
                }
            },
        )
        .observe(
            move |mut drag: On<PointerDrag>,
                  mut panels: Query<(&Node, &mut LogZoom)>,
                  windows: Query<&Window>,
                  ui: Option<Res<UiScale>>| {
                drag.propagate(false);
                if drag.button != PointerButton::Primary {
                    return;
                }
                let Ok((node, mut panel)) = panels.single_mut() else {
                    return;
                };
                let Some(window) = crate::hud::scale::window_space(&windows, ui.as_deref()) else {
                    return;
                };
                let Some(start) = panel.manual.or_else(|| Placement::read(node)) else {
                    return;
                };
                let delta = drag.delta / ui.as_ref().map_or(1.0, |s| s.0);
                if delta.is_finite() {
                    panel.manual = Some(start.adjust(window, delta, resize));
                }
            },
        )
        .id()
}

/// Animate only mounted rows. Layout, row measurement, and the scroll
/// anchor see the final geometry throughout, even on a second click.
pub(crate) fn animate_turn(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    mut folds: ResMut<super::LogFolds>,
    headings: Query<(Entity, &super::LogFoldToggle, &ChildOf, &Children)>,
    children: Query<&Children>,
    mut transforms: Query<&mut UiTransform>,
    mut last: Local<Vec<Entity>>,
) {
    for entity in last.drain(..) {
        if let Ok(mut transform) = transforms.get_mut(entity) {
            *transform = UiTransform::default();
        }
    }
    let pulse = &mut folds.bypass_change_detection().pulse;
    let Some((turn, open, elapsed)) = *pulse else {
        return;
    };
    let t = super::motion::step(elapsed, 0.13, time.delta_secs(), prefs.all().reduce_motion);
    if t >= 1.0 {
        *pulse = None;
        return;
    }
    *pulse = Some((turn, open, t));
    let offset = (1.0 - t).powi(3) * if open { -1.0 } else { 1.0 };
    for (heading, toggle, parent, parts) in &headings {
        if toggle.turn != turn || toggle.open != open {
            continue;
        }
        if let Some(&chevron) = parts.first()
            && let Ok(mut pose) = transforms.get_mut(chevron)
        {
            pose.rotation = Rot2::radians(offset * std::f32::consts::FRAC_PI_2);
            last.push(chevron);
        }
        let Ok(rows) = children.get(parent.parent()) else {
            continue;
        };
        for row in rows.iter().skip_while(|&id| id != heading).skip(1).take(16) {
            if open && headings.contains(row) {
                break;
            }
            if let Ok(mut pose) = transforms.get_mut(row) {
                pose.translation = Val2::px(0.0, offset * 8.0);
                last.push(row);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reduced_motion_clears_the_turn_transition_and_restores_the_anchor() {
        use super::super::{LogFoldToggle, LogFolds};
        use crate::prefs::Prefs;
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Prefs>()
            .init_resource::<LogFolds>()
            .add_systems(Update, animate_turn);
        let world = app.world_mut();
        let arrow = world.spawn(UiTransform::default()).id();
        let heading = world
            .spawn(LogFoldToggle {
                turn: 1,
                open: true,
            })
            .add_child(arrow)
            .id();
        let line = world.spawn(UiTransform::default()).id();
        world.spawn_empty().add_children(&[heading, line]);
        world.resource_mut::<LogFolds>().pulse = Some((1, true, 0.0));
        app.update();
        assert_ne!(
            app.world().get::<UiTransform>(line).unwrap().translation,
            Val2::ZERO
        );
        app.world_mut().resource_mut::<Prefs>().edit().reduce_motion = true;
        app.update();
        assert_eq!(
            app.world().get::<UiTransform>(line).unwrap().translation,
            Val2::ZERO
        );
        assert!(app.world().resource::<LogFolds>().pulse.is_none());
    }

    #[test]
    fn drag_and_resize_respect_the_corner_and_recover_on_a_small_display() {
        let panel = Placement::read(&super::super::root_node()).expect("default dock");
        let window = Vec2::new(1280.0, 720.0);
        let moved = panel.adjust(window, Vec2::new(-100.0, 40.0), false);
        assert_eq!(moved.inset, panel.inset + Vec2::new(100.0, -40.0));
        assert_eq!(moved.size, panel.size);
        let grown = moved.adjust(window, Vec2::splat(-3000.0), true);
        assert_eq!(grown.inset, moved.inset);
        assert_eq!(grown.inset + grown.size, Placement::room(window));
        let tiny = Vec2::new(290.0, 210.0);
        let clamped = grown.fit(tiny);
        assert_eq!(clamped.inset, Vec2::splat(EDGE));
        assert_eq!(clamped.inset + clamped.size, Placement::room(tiny));
        assert_eq!(clamped.adjust(tiny, Vec2::splat(1000.0), true), clamped);
        assert_eq!(grown.fit(window), grown);
    }
}
