//! Adventure utility controls, connection state and notifications.

use super::Canvas;
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, glass, glyph, px_fixed, tokens};
use baylee_world_client_core::{LogEntry, WorldClient};
use baylee_world_protocol::Notice;
use bevy::prelude::*;

use crate::{
    input::{Action, button},
    projection::{item_name, notice},
};

// The same Font Awesome Free note as the front door's music control.
const MUSIC: char = '\u{f001}';

impl Canvas<'_, '_, '_> {
    pub(super) fn menu(&mut self, music: bool) {
        let m = self.kit.m;
        let menu = self.dock(
            self.root,
            Node {
                top: m.px(16.),
                right: m.px(20.),
                ..default()
            },
        );
        self.cmd
            .entity(menu)
            .insert(Name::new("Adventure · utility controls"));
        let label = if music {
            Phrase::MusicPlaying
        } else {
            Phrase::MusicSilent
        };
        self.compact(menu, MUSIC, self.tr(label), button("music", Action::Music));
        self.compact(
            menu,
            glyph::BARS,
            self.tr(Phrase::WorldMenu),
            button("menu", Action::Menu(crate::menu::Page::Home)),
        );
    }

    pub(super) fn connection(&mut self, description: Phrase) {
        let m = self.kit.m;
        let panel = self.glass(
            self.root,
            Node {
                flex_direction: FlexDirection::Column,
                width: m.px(410.),
                max_width: Val::Percent(92.),
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: px_fixed(m.gap),
                ..default()
            },
        );
        self.cmd
            .entity(panel)
            .insert(super::motion::Piece::Connection);
        self.headline(panel, glyph::COMPASS, self.tr(Phrase::WorldTown));
        self.body(panel, self.tr(description));
        self.submit(
            panel,
            self.tr(Phrase::BackToLobby),
            button("exit", Action::Exit),
        );
    }

    pub(super) fn toast(&mut self, message: Notice, client: &WorldClient) {
        let (icon, color) = match message {
            Notice::Victory | Notice::DuelWon => (glyph::TROPHY, tokens::GAIN),
            Notice::Purchased
            | Notice::Sold
            | Notice::PickedUp
            | Notice::Completed
            | Notice::Invited
            | Notice::Exchanged => (glyph::CHECK, tokens::GAIN),
            Notice::Defeat | Notice::DuelLost => (glyph::SHIELD, tokens::DANGER),
            _ => (glyph::INFO, tokens::ACCENT),
        };
        let m = self.kit.m;
        let slot = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                top: m.px(88.),
                padding: UiRect::axes(m.px(12.), m.px(8.)),
                column_gap: m.px(10.),
                width: m.px(314.),
                max_width: Val::Percent(48.),
                align_items: AlignItems::Center,
                ..default()
            },
        );
        self.cmd.entity(slot).insert((
            super::motion::Piece::Notice,
            Role::Toast,
            glass::ground(glass::Density::Solid),
            BorderColor {
                left: color.with_alpha(0.75),
                ..glass::rim()
            },
            Pickable::IGNORE,
        ));
        // The victory acknowledgement precedes the updated inventory.
        // Only show loot in the interval after that acknowledgement.
        if message == Notice::Victory
            && let Some(item) = client
                .log
                .iter()
                .rev()
                .take_while(|entry| !matches!(entry, LogEntry::Notice(_)))
                .find_map(|entry| match entry {
                    LogEntry::Loot(item) => Some(*item),
                    _ => None,
                })
        {
            self.item_art(slot, item, 48., true);
            let text = self.column(slot, 1.);
            self.bold(text, self.tr(notice(message)), color);
            let found = Phrase::WorldLogLoot.fill(self.lang(), &[self.tr(item_name(item))]);
            self.body(text, &found);
            return;
        }
        self.icon(slot, icon, m.text, color);
        let text = self.column(slot, 0.);
        self.body(text, self.tr(notice(message)));
    }
}
