//! A table event has a sequence number even if two people join in the
//! same second. For everything else the key is what a press would open.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_kit::keyed;
use client_core::lobby::strips::Bell;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Empty,
    Heading(usize),
    About(About),
    Table(u64),
}

#[derive(Component)]
pub(in crate::lobby::header) struct Entries {
    list: Entity,
    read: Entity,
    metrics: ShellMetrics,
    lang: Lang,
    rows: keyed::List<Key, Option<Painted>>,
    table: Bell,
    social: Vec<Notice>,
    update: Option<Notice>,
    minute: i64,
}

struct Painted {
    parts: Parts,
    notice: Notice,
    fresh: bool,
}

struct Card {
    notice: Notice,
    fresh: bool,
    ink: Color,
}

impl Card {
    fn spawn(&self, commands: &mut Commands, kit: Kit) -> (Entity, Option<Painted>) {
        let n = &self.notice;
        let parts = if n.about == About::MyTable {
            row(
                commands,
                kit,
                (n.glyph, self.ink),
                None,
                &n.text,
                n.detail.as_deref(),
                self.fresh,
                Press::Header(HeaderPress::Return),
            )
        } else {
            row(
                commands,
                kit,
                (n.glyph, self.ink),
                n.sender.as_ref(),
                &n.text,
                n.detail.as_deref(),
                false,
                (UiButton, NoticePress::Go(n.about.clone())),
            )
        };
        let root = decisions(commands, kit, n, parts.line);
        (
            root,
            Some(Painted {
                parts,
                notice: n.clone(),
                fresh: self.fresh,
            }),
        )
    }

    fn patch(&self, commands: &mut Commands, kit: Kit, old: &mut Painted) {
        let n = &self.notice;
        let parts = &mut old.parts;
        if old.notice.text != n.text {
            commands.entity(parts.said).insert(Text::new(&n.text));
        }
        if old.notice.detail != n.detail
            && let Some(at) = parts.detail
        {
            commands
                .entity(at)
                .insert(Text::new(n.detail.as_deref().unwrap_or_default()));
        }
        if old.notice.sender != n.sender || old.notice.glyph != n.glyph {
            commands.entity(parts.disc).try_despawn();
            parts.disc = crate::notices::disc(commands, kit, n.sender.as_ref(), n.glyph, self.ink);
            commands.entity(parts.line).insert_child(0, parts.disc);
            if let Some(person) = &n.sender {
                commands
                    .entity(parts.said)
                    .insert((Pickable::default(), crate::social::person_link(person)));
            } else {
                commands
                    .entity(parts.said)
                    .remove::<crate::shellkit::avatar::PersonLink>()
                    .insert(Pickable::IGNORE);
            }
        }
        if self.fresh != old.fresh
            && let Some(dot) = parts.dot
        {
            commands.entity(dot).insert(if self.fresh {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            let ground = if self.fresh {
                tokens::ACCENT.with_alpha(0.10)
            } else {
                Color::NONE
            };
            commands.entity(parts.line).insert((
                BackgroundColor(ground),
                crate::ambience::Feel::rising_to(ground, tokens::HOVER),
            ));
            old.fresh = self.fresh;
        }
        old.notice.clone_from(n);
    }
}

impl Entries {
    pub(super) fn new(list: Entity, read: Entity, kit: Kit) -> Self {
        Self {
            list,
            read,
            metrics: kit.m,
            lang: kit.language,
            rows: default(),
            table: default(),
            social: Vec::new(),
            update: None,
            minute: 0,
        }
    }

    pub(super) fn stale(&self, state: &LobbyState) -> bool {
        self.table != state.bell
            || self.social != state.social_notices
            || self.update != state.update_notice
            || self.minute != crate::wallclock::unix().div_euclid(60)
    }

    pub(super) fn patch(
        &mut self,
        commands: &mut Commands,
        fonts: &crate::hud::UiFonts,
        state: &LobbyState,
    ) {
        let kit = Kit {
            fonts,
            m: self.metrics,
            language: self.lang,
        };
        self.social.clone_from(&state.social_notices);
        self.update.clone_from(&state.update_notice);
        self.table.clone_from(&state.bell);
        let now = crate::wallclock::unix();
        self.minute = now.div_euclid(60);
        let titles = [
            Phrase::ShellBellWaiting.text(self.lang),
            Phrase::HistoryToday.text(self.lang),
            client_core::i18n::ChatPhrase::NoticeEarlier.text(self.lang),
        ];
        let mut lines = Vec::new();
        for (i, section) in self.sections(now).into_iter().enumerate() {
            if !section.is_empty() {
                lines.push((Key::Heading(i), (Some(titles[i]), None)));
                lines.extend(
                    section
                        .into_iter()
                        .map(|(key, card)| (key, (None, Some(card)))),
                );
            }
        }
        let empty = lines.is_empty();
        if empty {
            lines.push((Key::Empty, (None, None)));
        }
        commands
            .entity(self.read)
            .entry::<Node>()
            .and_modify(move |mut n| {
                let display = if empty { Display::None } else { Display::Flex };
                if n.display != display {
                    n.display = display;
                }
            });
        keyed::sync(
            commands,
            self.list,
            &mut self.rows,
            lines,
            |commands, (heading, card)| {
                if let Some(card) = card {
                    card.spawn(commands, kit)
                } else if let Some(title) = heading {
                    (section(commands, kit, title), None)
                } else {
                    (nothing(commands, kit, kit.language), None)
                }
            },
            |commands, _, painted, (_, card)| {
                if let (Some(next), Some(old)) = (card, painted) {
                    next.patch(commands, kit, old);
                }
            },
            |commands, root, _| {
                commands.entity(root).try_despawn();
            },
        );
    }

    fn sections(&self, now: i64) -> [Vec<(Key, Card)>; 3] {
        let day = |at: i64| {
            at.saturating_add(i64::from(
                crate::wallclock::offset_at(at).unwrap_or_default(),
            ))
            .div_euclid(86400)
        };
        let today = day(now);
        let index = |at: i64| if day(at) >= today { 1 } else { 2 };
        let mut sections: [Vec<_>; 3] = default();
        for item in self.social.iter().chain(&self.update) {
            let ink = match &item.about {
                About::Chat(conv) => {
                    crate::social::rows::channel_ink(conv, &crate::social::rows::LOBBY_INKS)
                }
                About::FriendRequest(_) => tokens::GAIN,
                About::GroupInvite(_) | About::TableInvite(_) => tokens::GOLD,
                _ => tokens::ACCENT,
            };
            let mut notice = item.clone();
            if let (Some(words), Some(at)) = (&item.detail, item.at) {
                notice.detail = Some(format!("{words} · {}", ago(now, at, self.lang)));
            }
            sections[item.at.map_or(0, index)].push((
                Key::About(item.about.clone()),
                Card {
                    notice,
                    fresh: false,
                    ink,
                },
            ));
        }
        for (i, (item, at)) in self.table.entries().enumerate() {
            let (glyph, ink) = mark(item);
            let notice = Notice {
                text: item.sentence(self.lang),
                detail: Some(ago(now, at, self.lang)),
                glyph,
                sender: None,
                at: Some(at),
                about: About::MyTable,
            };
            let key = Key::Table(self.table.rung() - u64::try_from(i).unwrap_or_default());
            sections[index(at)].push((
                key,
                Card {
                    notice,
                    fresh: i < self.table.fresh(),
                    ink,
                },
            ));
        }
        sections
    }
}
