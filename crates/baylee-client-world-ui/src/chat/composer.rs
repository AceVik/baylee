//! A separate buffer for each audience. The shared editor only borrows
//! the active draft for the duration of a keyboard or clipboard event.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, controls::Kit, fonts::tf, glyph, px_fixed, tokens};
use baylee_world_protocol::CHAT_LIMIT;
use bevy::prelude::*;

use super::{
    Action, Chat, Tab,
    panel::{button, icon},
};
use crate::line::{Line, TrackView};

impl Chat {
    pub(super) fn line(&mut self) -> Line<'_> {
        Line {
            field: &mut self.drafts[Tab::from(self.channel) as usize],
            paste: &mut self.paste,
            limit: CHAT_LIMIT,
        }
    }
}

pub(super) struct Editor {
    pub(super) field: Entity,
    track: TrackView,
    glyph: Entity,
    count: Entity,
}

impl Editor {
    pub(super) fn mount(commands: &mut Commands, kit: Kit, parent: Entity, chat: &Chat) -> Self {
        let m = kit.m;
        let row = commands
            .spawn((
                Node {
                    height: px_fixed(m.hit),
                    flex_shrink: 0.,
                    padding: UiRect::horizontal(m.px(3.)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(parent),
            ))
            .id();
        let field = commands
            .spawn((
                Role::Field,
                button(Action::Write),
                Node {
                    height: Val::Percent(100.),
                    flex_grow: 1.,
                    min_width: px_fixed(0.),
                    column_gap: m.px(7.),
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(m.px(7.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(m.px(4.)),
                    ..default()
                },
                BackgroundColor(Color::BLACK.with_alpha(0.27)),
                ChildOf(row),
            ))
            .id();
        icon(commands, kit, field, glyph::CHAT, chat.tab.ink());
        let track = TrackView::mount(commands, field);
        let count = commands
            .spawn((
                Text::default(),
                tf(kit.fonts, m.small),
                TextColor(tokens::GOLD),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
                ChildOf(field),
            ))
            .id();
        let send = super::panel::square(commands, kit, row, Action::Send);
        let glyph = icon(commands, kit, send, glyph::SEND, tokens::MUTED);
        Self {
            field,
            track,
            glyph,
            count,
        }
    }

    pub(super) fn sync(&mut self, commands: &mut Commands, kit: Kit, chat: &Chat) {
        let field = chat.draft();
        let ink = chat.tab.ink();
        let hint = Phrase::WorldChatPrompt.text(kit.lang());
        if !self
            .track
            .sync(commands, kit, field, chat.typing, hint, ink)
        {
            return;
        }
        commands
            .entity(self.field)
            .insert(BorderColor::all(if chat.typing {
                ink
            } else {
                tokens::BORDER
            }));
        commands
            .entity(self.glyph)
            .insert(TextColor(if field.text().trim().is_empty() {
                tokens::MUTED
            } else {
                ink
            }));
        let chars = field.text().chars().count();
        commands
            .entity(self.count)
            .insert(Text::new(if chars >= CHAT_LIMIT - 20 {
                format!("{chars}/{CHAT_LIMIT}")
            } else {
                String::new()
            }));
    }
}
