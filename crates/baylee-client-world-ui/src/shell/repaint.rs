//! Keep the HUD and its scroll/focus targets alive when just an inspection
//! card, a notice or the contents of a foreground sheet change. Every new
//! realm revision still invalidates all displayed state together.
use super::{Canvas, Paint};
use crate::input::Panel;
use baylee_world_client_core::{Phase, WorldClient};
use bevy::prelude::*;

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Layer {
    Sheet,
    Overlay,
}

impl Paint {
    fn has_sheet(self) -> bool {
        self.panel != Panel::None || self.dialogue.is_some()
    }

    pub(super) fn partial(self, old: Self) -> Option<Layer> {
        if self.menu.is_some() || self.phase != Phase::Exploring {
            return None;
        }
        let base = Self {
            enemy: self.enemy,
            message: self.message,
            ..old
        };
        if base == self {
            return Some(Layer::Overlay);
        }
        // Opening and closing a window also changes the HUD input shield.
        // Never reuse an interactive HUD behind a sheet or vice versa.
        if self.has_sheet()
            && old.has_sheet()
            && self
                == (Self {
                    plan: self.plan,
                    panel: self.panel,
                    selection: self.selection,
                    market: self.market,
                    quest_detail: self.quest_detail,
                    player_reach: self.player_reach,
                    waypoint_ready: self.waypoint_ready,
                    portrait: self.portrait,
                    speaker: self.speaker,
                    ..base
                })
        {
            return Some(Layer::Sheet);
        }
        None
    }
}

impl Canvas<'_, '_, '_> {
    fn layer(&mut self, root: Entity, layer: Layer) {
        self.root = self
            .cmd
            .spawn((
                layer,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                ChildOf(root),
            ))
            .id();
    }

    pub(super) fn layers(&mut self, client: &WorldClient, paint: Paint, repaint: Option<Layer>) {
        let root = self.root;
        let view = client.view.as_deref().filter(|v| {
            paint.phase == Phase::Exploring && !v.paused && !v.battling && !v.committed()
        });
        if repaint != Some(Layer::Overlay)
            && paint.has_sheet()
            && let Some(view) = view
        {
            self.layer(root, Layer::Sheet);
            self.foreground(client, view, paint.panel);
        }
        let enemy = paint.enemy.filter(|_| view.is_some() && !paint.has_sheet());
        let notice = paint
            .message
            .filter(|_| matches!(paint.phase, Phase::Editor | Phase::Exploring));
        if enemy.is_some() || notice.is_some() {
            self.layer(root, Layer::Overlay);
            if let (Some(enemy), Some(view)) = (enemy, view) {
                self.enemy_card(view, enemy);
            }
            if let Some(notice) = notice {
                self.toast(notice, client);
            }
        }
        self.root = root;
    }
}
