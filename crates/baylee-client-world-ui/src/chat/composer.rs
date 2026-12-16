//! A separate buffer for each audience. The shared editor only borrows
//! the active draft for the duration of a keyboard or clipboard event.
use baylee_client_core::Phrase;
use baylee_client_core::social::ChatPhrase;
use baylee_client_kit::{Role, controls::Kit, fonts::tf, glyph, px_fixed, tokens};
use baylee_world_protocol::CHAT_LIMIT;
use bevy::prelude::*;

use super::{
    Action, Chat, Tab,
    motion::Step,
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
    focus: f32,
    ready: bool,
    shown_count: Option<usize>,
    outline: Entity,
    pub(super) field: Entity,
    track: TrackView,
    glyph: Entity,
    count: Entity,
    recipient: Option<(Entity, String)>,
}

impl Editor {
    pub(super) fn mount(commands: &mut Commands, kit: Kit, parent: Entity, chat: &Chat) -> Self {
        let m = kit.m;
        let recipient = (chat.tab == Tab::Whisper).then(|| {
            let label = commands
                .spawn((
                    Text::default(),
                    tf(kit.fonts, m.small),
                    TextColor(chat.tab.ink()),
                    TextLayout::no_wrap(),
                    Node {
                        flex_shrink: 0.,
                        overflow: Overflow::clip(),
                        padding: UiRect::horizontal(m.px(7.)),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(parent),
                ))
                .id();
            (label, String::new())
        });
        let row = commands
            .spawn((
                Node {
                    height: px_fixed(m.hit.min(m.scaled(36.)) + 2.),
                    flex_shrink: 0.,
                    padding: UiRect::horizontal(m.px(2.)),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::BLACK.with_alpha(0.27)),
                BorderColor::all(tokens::BORDER),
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
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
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
            focus: 0.,
            ready: false,
            shown_count: None,
            outline: row,
            field,
            track,
            glyph,
            count,
            recipient,
        }
    }

    pub(super) fn sync(&mut self, commands: &mut Commands, kit: Kit, chat: &Chat, step: Step) {
        let field = chat.draft();
        let ink = chat.tab.ink();
        if let Some(t) = step.advance(&mut self.focus, chat.typing) {
            commands.entity(self.outline).insert((
                BorderColor::all(tokens::BORDER.mix(&ink, t)),
                BackgroundColor(Color::BLACK.with_alpha(0.27 + 0.23 * t)),
            ));
        }
        let hint = Phrase::WorldChatPrompt.text(kit.lang());
        if let Some((entity, shown)) = self.recipient.as_mut()
            && let Some(name) = chat.recipient()
            && shown.as_str() != name
        {
            let recipient = ChatPhrase::WriteWhisper.fill(kit.lang(), &[name]);
            commands.entity(*entity).insert(Text::new(recipient));
            *shown = name.to_owned();
        }
        if !self
            .track
            .sync(commands, kit, field, chat.typing, hint, ink)
        {
            return;
        }
        let ready = !field.text().trim().is_empty();
        if ready != self.ready {
            self.ready = ready;
            commands
                .entity(self.glyph)
                .insert(TextColor(if ready { ink } else { tokens::MUTED }));
        }
        let chars = field.text().chars().count();
        let count = (chars >= CHAT_LIMIT - 20).then_some(chars);
        if self.shown_count != count {
            self.shown_count = count;
            commands.entity(self.count).insert(Text::new(
                count
                    .map(|n| format!("{n}/{CHAT_LIMIT}"))
                    .unwrap_or_default(),
            ));
        }
    }
}
