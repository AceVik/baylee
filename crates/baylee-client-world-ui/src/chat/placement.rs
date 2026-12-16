//! Bottom-left anchored, like the lobby chat. Keep the requested geometry
//! across modal sheets and temporary window resizes, but never lose a grip.
use baylee_client_kit::{ShellMetrics, px_fixed};
use bevy::prelude::*;

#[derive(Clone, Copy, Component)]
pub(super) enum Grip {
    Move,
    Resize,
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(super) struct Frame {
    origin: Vec2,
    pub width: f32,
    height: f32,
}

pub(super) fn tab_height(m: ShellMetrics) -> f32 {
    (m.small * 1.5).max(m.scaled(23.))
}

impl Frame {
    pub fn node(self, m: ShellMetrics, folded: bool) -> Node {
        Node {
            position_type: PositionType::Absolute,
            left: px_fixed(self.origin.x),
            bottom: px_fixed(self.origin.y),
            width: px_fixed(self.width),
            height: px_fixed(if folded {
                m.scaled(41.) + 2.
            } else {
                self.height
            }),
            padding: UiRect::all(m.px(5.)),
            border: UiRect::all(px_fixed(1.)),
            border_radius: BorderRadius::all(m.px(22.)),
            flex_direction: FlexDirection::Column,
            ..default()
        }
    }

    fn translated(self, grip: Grip, delta: Vec2) -> Self {
        let shift = Vec2::new(delta.x, -delta.y);
        match grip {
            Grip::Move => Self {
                origin: self.origin + shift,
                ..self
            },
            Grip::Resize => Self {
                width: self.width + shift.x,
                height: self.height + shift.y,
                ..self
            },
        }
    }
}

#[derive(Default)]
pub(super) struct Placement {
    shown: Frame,
    requested: Option<Frame>,
    pub drag: Option<(Grip, Vec2, Frame)>,
}

impl Placement {
    pub fn begin(&mut self, grip: Grip, cursor: Vec2) {
        self.drag = Some((grip, cursor, self.shown));
    }

    pub fn update(&mut self, cursor: Vec2) {
        if let Some((grip, start, frame)) = self.drag {
            self.requested = Some(frame.translated(grip, cursor - start));
        }
    }

    pub fn fit(&mut self, space: Vec2, m: ShellMetrics) -> Frame {
        let margin = m.scaled(8.);
        let low = Vec2::new(margin, m.scaled(116.).max(110.)).min(space * 0.5);
        let high = (space - margin).max(low);
        let room = high - low;
        let mut frame = self.requested.unwrap_or(Frame {
            origin: Vec2::new(m.scaled(16.), low.y),
            width: (space.x * 0.24).clamp(m.scaled(420.), m.scaled(460.)),
            height: (space.y * 0.18).clamp(m.scaled(170.), m.scaled(194.)),
        });
        // A resize keeps the lower left stationary. Moving, by contrast,
        // clamps the position so the far corner remains within the viewport.
        let available = if matches!(self.drag, Some((Grip::Resize, ..))) {
            high - frame.origin.clamp(low, high)
        } else {
            room
        };
        // Account for five channel names, including the longer whisper label.
        frame.width = frame.width.max(m.scaled(416.)).min(available.x);
        frame.height = frame.height.max(m.scaled(166.)).min(available.y);
        frame.origin = frame
            .origin
            .clamp(low, (high - Vec2::new(frame.width, frame.height)).max(low));
        self.shown = frame;
        if self.drag.is_some() {
            self.requested = Some(frame);
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_kit::{TextSize, Viewport};

    #[test]
    fn drag_preserves_the_anchor_and_keeps_both_grips_in_the_viewport() {
        let area = Vec2::new(1920., 1080.);
        let m = ShellMetrics::of(Viewport::desktop(area.x, area.y), TextSize::M);
        let mut panel = Placement::default();
        let initial = panel.fit(area, m);
        assert!(initial.origin.y >= 110.);
        panel.begin(Grip::Move, Vec2::new(20., 25.));
        panel.update(Vec2::new(95., 15.));
        let moved = panel.fit(area, m);
        assert_eq!(moved.origin, initial.origin + Vec2::new(75., 10.));
        panel.begin(Grip::Resize, Vec2::ZERO);
        panel.update(Vec2::new(50., -30.));
        let resized = panel.fit(area, m);
        assert_eq!(resized.origin, moved.origin);
        assert!((resized.width - moved.width - 50.).abs() < 0.01);
        assert!((resized.height - moved.height - 30.).abs() < 0.01);
        panel.update(Vec2::new(8000., -8000.));
        let large = panel.fit(area, m);
        assert_eq!(large.origin, moved.origin);
        assert!(large.origin.x + large.width <= area.x);
        assert!(large.origin.y + large.height <= area.y);
        panel.drag = None;
        let small = panel.fit(Vec2::new(800., 480.), m);
        assert!(small.origin.x + small.width <= 800.);
        assert!(small.origin.y + small.height <= 480.);
        assert_eq!(panel.fit(area, m), large);
    }
}
