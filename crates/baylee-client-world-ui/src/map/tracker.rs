//! Compact journal projection. Keep the disclosure outside the scroll view
//! so even a long localized objective leaves the header reachable.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, glyph, px_fixed, scroll::WheelScrolls, tokens};
use baylee_world_protocol::Snapshot;
use bevy::prelude::*;

use crate::{
    input::{Action, button},
    projection::{Goal, words},
    shell::Canvas,
};

#[derive(Component)]
pub(crate) struct Tracker(pub(crate) u16);

impl Canvas<'_, '_, '_> {
    pub(super) fn quest_tracker(&mut self, rail: Entity, view: &Snapshot) {
        let m = self.kit.m;
        let pane = self.glass(
            rail,
            Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::horizontal(m.px(12.)),
                min_height: px_fixed(m.hit),
                ..default()
            },
        );
        self.cmd
            .entity(pane)
            .insert(baylee_client_kit::glass::ground(
                baylee_client_kit::glass::Density::Clear,
            ));
        let head = self.node(
            pane,
            Node {
                min_height: px_fixed(m.hit),
                align_items: AlignItems::Center,
                column_gap: m.px(8.),
                flex_shrink: 0.,
                ..default()
            },
        );
        let title = self.tr(Phrase::WorldQuest);
        self.cmd.entity(head).insert((
            button("quest-tracker", Action::ToggleTracker),
            AccessibleLabel::new(title),
            Pickable::default(),
        ));
        self.icon(head, glyph::LOG, m.text, tokens::GOLD);
        let label = self.column(head, 0.);
        self.bold(label, title, tokens::INK);
        let arrow = if self.tracker_folded {
            glyph::CHEVRON_DOWN
        } else {
            glyph::CHEVRON_UP
        };
        self.icon(head, arrow, m.small, tokens::GOLD);
        if self.tracker_folded {
            return;
        }
        self.rule(pane);
        let list = self
            .cmd
            .spawn((
                Role::Scroll,
                WheelScrolls,
                self.tracker_scroll.clone(),
                Node {
                    min_height: px_fixed(0.),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::default(),
                ChildOf(pane),
            ))
            .id();
        let entry = self.node(
            list,
            Node {
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::vertical(m.px(9.)),
                row_gap: m.px(5.),
                ..default()
            },
        );
        let Some(quest) = &view.quest else {
            self.note(entry, self.tr(Phrase::WorldComplete), tokens::INK);
            return;
        };
        self.cmd.entity(list).insert(Tracker(quest.id));
        self.bold(entry, words(&quest.title, self.lang()), tokens::GOLD);
        let goal = Goal::for_quest(view, quest);
        let symbol = match goal {
            Goal::Accept(_) => glyph::DIAMOND,
            Goal::Win(_) => glyph::SKULL,
            Goal::Travel(_) => glyph::COMPASS,
            Goal::Complete(_) => glyph::CHECK,
        };
        let row = self.row(entry, 8.);
        self.icon(row, symbol, m.small, tokens::GOLD);
        let text = self.column(row, 0.);
        self.note(text, &goal.instruction(view, self.lang()), tokens::INK);
    }
}
