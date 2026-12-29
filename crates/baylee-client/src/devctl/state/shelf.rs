//! The table's shelf in `/state`: its two standing orders, and the tooltip
//! that says what an icon is.
use super::{ComputedNode, UiGlobalTransform, rect_json};
use crate::hud::ShelfSwitch;
use crate::hud::hint::HintBubble;
use bevy::a11y::AccessibilityNode;
use bevy::prelude::*;
use serde_json::json;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Shelf<'w, 's> {
    /// The two switches, with what they say of themselves.
    pub(super) switches: Query<
        'w,
        's,
        (
            &'static ShelfSwitch,
            &'static AccessibilityNode,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
    bubble: Query<
        'w,
        's,
        (
            &'static InheritedVisibility,
            &'static Children,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
        With<HintBubble>,
    >,
    lines: Query<'w, 's, &'static Text>,
    /// The controls of the trigger sheet.
    pub(super) triggers: Query<
        'w,
        's,
        (
            &'static crate::hud::tray::triggers::TriggerPress,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
}

impl Shelf<'_, '_> {
    /// Whether a switch reads as on, as another field of its button.
    pub(super) fn on(spoken: &AccessibilityNode) -> String {
        let on = spoken.toggled() == Some(accesskit::Toggled::True);
        format!(",\"on\":{on}")
    }

    /// `"tooltip"`: the bubble's lines and its box, `null` while none is up.
    pub(super) fn tooltip(&self, ui: f32) -> String {
        let up = self.bubble.iter().find(|(seen, ..)| seen.get());
        up.map_or(serde_json::Value::Null, |(_, children, node, at)| {
            let lines: Vec<_> = self
                .lines
                .iter_many(children)
                .flatten()
                .map(|line| line.0.as_str())
                .filter(|line| !line.is_empty())
                .collect();
            let rect: serde_json::Value =
                serde_json::from_str(&rect_json(node, at, ui)).unwrap_or_default();
            json!({"lines": lines, "rect": rect})
        })
        .to_string()
    }
}
