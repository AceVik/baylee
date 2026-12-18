//! A live transcript follows the bottom until the reader scrolls back.
//! Links are inline spans, separate from the author's profile action.
use std::collections::VecDeque;

use baylee_client_core::social::ChatPhrase;
use baylee_client_core::{Lang, Phrase};
use baylee_client_kit::{
    Role,
    controls::Kit,
    fonts::{icon_tf, tf, tf_bold},
    glyph, px_fixed,
    scroll::WheelScrolls,
    scrollbars, tokens,
};
use baylee_world_client_core::{LogEntry, WorldClient};
use baylee_world_protocol::{ChatChannel, ChatMessage};
use bevy::{
    picking::{events::PointerClick, pointer::PointerButton},
    prelude::*,
    text::LineBreak,
};
use uuid::Uuid;

use super::{Chat, Tab};
use crate::projection::{item_name, notice, words, zone_name};

#[derive(Component)]
pub(super) struct List;

enum Line<'a> {
    Message(&'a ChatMessage, Option<&'a str>),
    Event(&'a LogEntry),
    Quiet,
}

impl Line<'_> {
    fn draw(&self, commands: &mut Commands, kit: Kit, list: Entity, own: bool) -> Entity {
        let m = kit.m;
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.),
                    min_width: px_fixed(0.),
                    flex_shrink: 0.,
                    padding: UiRect::axes(m.px(7.), m.px(2.)),
                    column_gap: m.px(7.),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(list),
            ))
            .id();
        // A zero flex basis makes the scroll area measure a paragraph at
        // zero width. The resulting tall rows leave all glyphs above the
        // bottom of the transcript. Measure the allocated row width first.
        let layout = (
            Node {
                min_width: px_fixed(0.),
                width: Val::Percent(100.),
                ..default()
            },
            TextLayout::linebreak(LineBreak::WordOrCharacter),
            Pickable::IGNORE,
            ChildOf(row),
        );
        match self {
            Self::Message(msg, target) => {
                let ink = if own {
                    tokens::GAIN
                } else {
                    Tab::from(msg.channel).ink()
                };
                let name = match target {
                    Some(name) => ChatPhrase::WhisperTo.fill(kit.lang(), &[name]),
                    None => format!("{}#{}", msg.name, msg.tag),
                };
                let mut author = commands.spawn((
                    Text::new(name),
                    tf_bold(kit.fonts, m.small),
                    TextColor(ink),
                    TextLayout::no_wrap(),
                    Node {
                        max_width: Val::Percent(48.),
                        flex_shrink: 0.,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    ChildOf(row),
                ));
                if own {
                    author.insert(Pickable::IGNORE);
                } else {
                    author
                        .insert(Author {
                            id: msg.author,
                            name: msg.name.clone(),
                            reply: matches!(msg.channel, ChatChannel::Whisper(_)),
                        })
                        .observe(choose_author);
                }
                super::links::message(commands, kit, layout, &msg.text);
            }
            Self::Event(entry) => {
                let (mark, ink, message) = describe(entry, kit.lang());
                commands.spawn((
                    Text::new(mark.to_string()),
                    icon_tf(kit.fonts, m.small),
                    TextColor(ink),
                    Node {
                        width: m.px(17.),
                        flex_shrink: 0.,
                        margin: UiRect::top(m.px(2.)),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(row),
                ));
                commands.spawn((
                    Text::new(message),
                    tf(kit.fonts, m.small),
                    TextColor(ink),
                    layout,
                ));
            }
            Self::Quiet => {
                commands.spawn((
                    Text::new(Phrase::WorldChatEmpty.text(kit.lang())),
                    tf(kit.fonts, m.small),
                    TextColor(tokens::MUTED),
                    layout,
                ));
            }
        }
        row
    }
}

#[derive(Component)]
pub(super) struct Author {
    id: Uuid,
    name: String,
    reply: bool,
}

fn choose_author(
    mut event: On<PointerClick>,
    authors: Query<&Author>,
    client: Option<ResMut<WorldClient>>,
) {
    let (Ok(author), Some(mut client)) = (authors.get(event.entity), client) else {
        return;
    };
    match event.button {
        PointerButton::Secondary => client.social = Some(author.id),
        PointerButton::Primary if author.reply => {
            client.whisper = Some((author.id, author.name.clone()));
        }
        _ => return,
    }
    event.propagate(false);
}

fn describe(entry: &LogEntry, lang: Lang) -> (char, Color, String) {
    use LogEntry as E;
    let item = |value| item_name(value).text(lang);
    let note = |text| (glyph::LOG, tokens::GOLD, text);
    let gear = |text| (glyph::ZONES, tokens::INK, text);
    let party = |text| (glyph::FRIENDS, tokens::ACCENT, text);
    match entry {
        E::Entered(zone) => (
            glyph::COMPASS,
            tokens::GOLD,
            Phrase::WorldChatEntered.fill(lang, &[zone_name(*zone).text(lang)]),
        ),
        E::QuestAccepted(q) => note(Phrase::WorldLogAccepted.fill(lang, &[words(q, lang)])),
        E::QuestObjective(q) => note(Phrase::WorldLogObjective.fill(lang, &[words(q, lang)])),
        E::QuestCompleted(q) => note(Phrase::WorldLogCompleted.fill(lang, &[words(q, lang)])),
        E::Purchased { item: value, gold } => {
            gear(Phrase::WorldLogPurchased.fill(lang, &[item(*value), &gold.to_string()]))
        }
        E::Loot(value) => (
            glyph::MEDAL,
            tokens::GOLD,
            Phrase::WorldLogLoot.fill(lang, &[item(*value)]),
        ),
        E::FoundCard(name) => (
            glyph::DIAMOND,
            tokens::GAIN,
            Phrase::WorldLogLoot.fill(lang, &[name]),
        ),
        E::SoldItem(value, count) => gear(format!(
            "{}  ·  {count} × {}",
            Phrase::EchoesSold.text(lang),
            item(*value)
        )),
        E::SoldCard(name) => gear(format!("{}  ·  {name}", Phrase::EchoesSold.text(lang))),
        E::Equipped(value) => gear(Phrase::WorldLogEquipped.fill(lang, &[item(*value)])),
        E::Unequipped(value) => gear(Phrase::WorldLogUnequipped.fill(lang, &[item(*value)])),
        E::Exchanged { give, receive } => {
            gear(Phrase::WorldLogExchange.fill(lang, &[item(*give), item(*receive)]))
        }
        E::Gold(amount) => (
            glyph::COINS,
            tokens::GOLD,
            Phrase::WorldLogGold.fill(lang, &[&amount.to_string()]),
        ),
        E::Card => (
            glyph::DIAMOND,
            tokens::GAIN,
            Phrase::WorldLogCard.text(lang).into(),
        ),
        E::Invitation(name) => party(Phrase::WorldPartyInvite.fill(lang, &[name])),
        E::Joined(name) => party(Phrase::WorldLogJoined.fill(lang, &[name])),
        E::Left(name) => party(Phrase::WorldLogLeft.fill(lang, &[name])),
        E::PartyEnded => party(Phrase::WorldLogEnded.text(lang).into()),
        E::Challenge(name) => (
            glyph::SKULL,
            tokens::GOLD,
            Phrase::WorldLogChallenge.fill(lang, &[words(name, lang)]),
        ),
        E::Notice(value) => (glyph::INFO, tokens::INK, notice(*value).text(lang).into()),
    }
}

/// Bevy clamps the *drawn* position to the actual bottom at layout time.
/// Replace this first-frame request with the measured offset before a wheel
/// event can move the list in the next frame.
const BOTTOM: f32 = 1_000_000.;

pub(super) fn clamp_bottom(mut lists: Query<(&mut ScrollPosition, &ComputedNode), With<List>>) {
    for (mut scroll, node) in &mut lists {
        if scroll.y > end(node) {
            scroll.y = end(node);
        }
    }
}

pub(super) fn end(node: &ComputedNode) -> f32 {
    (node.content_size().y - node.size().y).max(0.) * node.inverse_scale_factor()
}

#[derive(Default)]
pub(super) struct Feed {
    list: Option<Entity>,
    rows: VecDeque<Entity>,
    revision: Option<u64>,
    received: u64,
    logged: u64,
    quiet: Option<Entity>,
}

impl Feed {
    pub(super) fn mount(&mut self, commands: &mut Commands, kit: Kit, parent: Entity, chat: &Chat) {
        let list = commands
            .spawn((
                List,
                Role::Scroll,
                WheelScrolls,
                ScrollPosition(Vec2::new(0., BOTTOM)),
                Node {
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                Pickable::default(),
            ))
            .id();
        scrollbars::attach_slim_when_needed(commands, parent, list, kit.m.touch());
        self.list = Some(list);
        if chat.tab == Tab::Zone
            && let Some(zone) = chat.zone
        {
            Line::Event(&LogEntry::Entered(zone)).draw(commands, kit, list, false);
        }
    }

    /// The client caps both histories. On ordinary arrivals remove just the
    /// evicted prefix and add the new tail. A non-arrival revision can prune
    /// *any* author, so rebuild the visible channel from its filtered source.
    pub(super) fn sync(
        &mut self,
        commands: &mut Commands,
        kit: Kit,
        chat: &Chat,
        client: &WorldClient,
        positions: &mut Query<&mut ScrollPosition, With<List>>,
        sizes: &Query<&ComputedNode>,
    ) -> bool {
        let Some(list) = self.list else { return false };
        let mut position = positions.get_mut(list).ok();
        let reviewing = position
            .as_ref()
            .zip(sizes.get(list).ok())
            .is_some_and(|(p, node)| p.y + 1. < end(node));
        if self.revision == Some(client.chat_revision) {
            return reviewing;
        }
        let messages = client.chat_received.saturating_sub(self.received);
        let events = client.log_received.saturating_sub(self.logged);
        let pruned = self
            .revision
            .is_none_or(|r| client.chat_revision.saturating_sub(r) != messages + events);
        self.revision = Some(client.chat_revision);
        self.received = client.chat_received;
        self.logged = client.log_received;
        let log = chat.tab == Tab::Log;
        let arrivals = if log { events } else { messages };
        if !pruned && arrivals == 0 {
            return reviewing;
        }
        let matches = |msg: &&ChatMessage| Tab::from(msg.channel) == chat.tab;
        let kept = if pruned {
            0
        } else if log {
            client.log.len().saturating_sub(events as usize)
        } else {
            client
                .chat
                .iter()
                .take(client.chat.len().saturating_sub(messages as usize))
                .filter(matches)
                .count()
        };
        let removed = self.rows.len() > kept;
        while self.rows.len() > kept {
            let Some(row) = self.rows.pop_front() else {
                break;
            };
            if !pruned
                && reviewing
                && let Some(p) = position.as_mut()
                && let Ok(node) = sizes.get(row)
            {
                p.y = (p.y - node.size().y * node.inverse_scale_factor()).max(0.);
            }
            commands.entity(row).despawn();
        }
        if log {
            for event in client.log.iter().skip(kept) {
                self.rows
                    .push_back(Line::Event(event).draw(commands, kit, list, false));
            }
        } else {
            for msg in client.chat.iter().filter(matches).skip(kept) {
                let own = Some(msg.author) == chat.owner;
                let to = match msg.channel {
                    ChatChannel::Whisper(id) if own => chat.contact(id),
                    _ => None,
                };
                self.rows
                    .push_back(Line::Message(msg, to).draw(commands, kit, list, own));
            }
        }
        if self.rows.is_empty() && chat.can_write() && !log {
            self.quiet
                .get_or_insert_with(|| Line::Quiet.draw(commands, kit, list, false));
        } else if let Some(quiet) = self.quiet.take() {
            commands.entity(quiet).despawn();
        }
        if !reviewing
            && (removed || self.rows.len() != kept)
            && let Some(p) = position.as_mut()
        {
            p.y = BOTTOM;
        }
        reviewing
    }
}
