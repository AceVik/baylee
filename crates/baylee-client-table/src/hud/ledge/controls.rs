//! One touch geometry for the answer tray and its decision sheet.
#[allow(clippy::wildcard_imports)] // the ledge's vocabulary
use super::*;
use crate::shellkit::tokens::HIT;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::hud) struct Controls {
    pub(super) hit: f32,
    pub(super) gestures: bool,
}

impl Controls {
    pub(super) const PHONE: Self = Self {
        hit: HIT,
        gestures: false,
    };

    pub(super) fn touch(ui: f32) -> Self {
        Self {
            // Round outward and leave one layout pixel for snapping. Bound
            // the compensation below even a 640 × 360 fit.
            hit: if ui < 1. {
                (HIT / ui.max(0.5)).ceil() + 1.
            } else {
                HIT
            },
            gestures: true,
        }
    }

    pub(super) fn roomy(self) -> bool {
        self.hit > 56.
    }

    pub(super) fn size(self, normal: f32) -> f32 {
        if self.roomy() { normal * 1.32 } else { normal }
    }

    pub(super) fn panel_width(self) -> f32 {
        if self.roomy() { 876. } else { drawer::MAX_W }
    }

    /// The hand keeps its resting position. Only the middle of the rail
    /// rises, taking the sheet above it along.
    pub(super) fn rise(self) -> f32 {
        (self.hit + 10. - hand::LEDGE_H).max(0.)
    }

    pub(super) fn middle(
        self,
        commands: &mut Commands,
        parent: Entity,
        available: f32,
        sheet: bool,
    ) -> Entity {
        if !self.gestures {
            return parent;
        }
        let rise = self.rise();
        commands
            .entity(parent)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.top = px(-rise - LIP);
                n.bottom = px(0);
                n.padding = UiRect::default();
            });
        let max_width = available.max(self.hit);
        let panel = commands
            .spawn((
                Node {
                    max_width: px(max_width),
                    min_width: px(if sheet {
                        self.panel_width().min(max_width)
                    } else {
                        0.
                    }),
                    height: px(self.hit + 10.),
                    padding: UiRect::axes(px(8), px(4)),
                    column_gap: px(12),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::top(px(10)),
                    ..default()
                },
                BackgroundColor(palette::DOCK_GROUND),
                BorderColor::all(palette::DOCK_EDGE),
                palette::elevation_upward(),
                Pickable::default(),
            ))
            .id();
        commands.entity(parent).add_child(panel);
        panel
    }

    pub(super) fn answer(
        self,
        commands: &mut Commands,
        fonts: &UiFonts,
        label: &str,
        weight: Weight,
        cap: Option<&str>,
    ) -> Entity {
        if !self.gestures {
            return answer(commands, fonts, label, weight, cap);
        }
        let label_is_empty = label.is_empty();
        let button = answer_sized(
            commands,
            fonts,
            label,
            weight,
            None,
            self.hit,
            self.size(LABEL_PT),
        );
        commands
            .entity(button)
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.min_width = px(if label_is_empty {
                    self.hit
                } else {
                    self.hit.max(self.size(84.))
                });
                n.height = px(self.hit);
                n.flex_shrink = 1.;
                n.justify_content = JustifyContent::Center;
                n.border_radius = BorderRadius::all(px(7));
            });
        button
    }
}
