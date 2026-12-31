//! The bell's list (owner, 25.11.2026: notifications "schöner und besser
//! durchdacht"): a head, then what waits for the player while it is true
//! (unread chat, friend requests, invitations, an update), then what happened at their
//! table, each line with its mark and, for the table, how long ago; the
//! lines new since the bell was last opened are lit. Every line is a button
//! to what it is about. It lists what the lane of notices (`crate::notices`)
//! shows, and also what is switched off there. Nothing in it is an
//! empty state that says what will appear, never a bare "nothing new".

#[allow(clippy::wildcard_imports)] // the header's own vocabulary
use super::*;
use crate::hud::glyph;
use crate::notices::{NoticePress, parts as notice_parts};
use crate::ui_button::UiButton;
use baylee_client_kit::elide::ElideText;
use client_core::lobby::strips::BellItem;
use client_core::notices::About;

mod list;

/// A line that stands in the bell while it is true: one per conversation,
/// request, invitation, and a newer version. A press on it leads there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// The icon-font glyph it stands behind.
    pub(crate) glyph: char,
    /// Who or what it is.
    pub(crate) text: String,
    /// What there is of it.
    pub(crate) detail: Option<String>,
    /// Where a press leads.
    pub(crate) about: About,
    pub(crate) sender: Option<baylee_protocol::social::Person>,
    pub(crate) at: Option<crate::notices::Stamp>,
    pub(crate) unread: u32,
}

/// A count change never invalidates the header or moves its neighbours.
pub(super) fn refresh(
    mut commands: Commands,
    fonts: Option<Res<crate::hud::UiFonts>>,
    mut lists: Query<&mut list::Entries>,
    state: Res<LobbyState>,
    mut numbers: Query<(&ChildOf, &mut Text), With<kit_header::BellCount>>,
    mut badges: Query<&mut Visibility>,
) {
    if let Some(fonts) = fonts {
        for mut entries in &mut lists {
            if entries.stale(&state) {
                entries.patch(&mut commands, &fonts, &state);
            }
        }
    }
    let count = state.bell.unread() + state.social_unread;
    for (parent, mut number) in &mut numbers {
        let label = kit_header::format_badge_count(count);
        if number.0 != label {
            number.0 = label;
            if let Ok(mut badge) = badges.get_mut(parent.parent()) {
                badge.set_if_neq(if count == 0 {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
        }
    }
}

/// A 360 card and the scroller's inset.
const WIDTH: f32 = 378.0;
/// How tall the list grows before it scrolls.
const MAX_LIST: f32 = 380.0;

/// The mark a table line stands behind.
const fn mark(item: &BellItem) -> (char, Color) {
    match item {
        BellItem::Joined(_) => (glyph::USER_PLUS, tokens::GAIN),
        BellItem::Left(_) => (glyph::USER_MINUS, tokens::MUTED),
        BellItem::Filled => (glyph::CHECK, tokens::GOLD),
    }
}

/// The bell's popover.
pub(super) fn popover(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let surface = commands
        .spawn((
            crate::shellkit::role::Role::Opaque,
            Node {
                // Two touch controls still leave room for the request.
                width: kit.m.px(if kit.m.on_a_phones_glass() {
                    432.
                } else {
                    WIDTH
                }),
                max_width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PANEL)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::shellkit::glass::ground(crate::shellkit::glass::Density::Solid),
            crate::shellkit::glass::rim(),
            surfaces::popover_shadow(),
            GlobalZIndex(tokens::z::POPOVER),
            Press::Shared(SharedPress::PickerNothing),
        ))
        .id();
    let head = head(commands, kit, Phrase::ShellBellTitle.text(lang));
    commands.entity(surface).add_child(head);
    let list = commands
        .spawn((
            surfaces::SheetScroller,
            crate::shellkit::role::Role::Scroll,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                max_height: kit.m.px(if kit.m.on_a_phones_glass() {
                    260.
                } else {
                    MAX_LIST
                }),
                padding: UiRect::axes(kit.m.px(8.0), kit.m.px(8.0)),
                row_gap: kit.m.px(2.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    let band = super::super::scrollbars::band_when_needed(commands, list, false);
    let read = commands
        .spawn((
            UiButton,
            NoticePress::AllRead,
            Node {
                flex_shrink: 0.,
                height: kit.m.px(if kit.m.touch() { 40. } else { 32. }),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(kit.m.px(5.)),
                border_radius: BorderRadius::all(kit.m.px(6.)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            crate::ambience::Feel::tinting_to(Color::NONE, tokens::HOVER),
            children![(
                Text::new(client_core::i18n::ChatPhrase::NoticeReadAll.text(lang)),
                crate::hud::tf(kit.fonts, kit.m.small),
                TextColor(tokens::MUTED),
                TextLayout::no_wrap(),
                Pickable::IGNORE,
            )],
        ))
        .id();
    commands.entity(head).add_child(read);
    let mut entries = list::Entries::new(list, read, kit);
    entries.patch(commands, kit.fonts, state);
    commands.entity(surface).add_child(band).insert(entries);
    surface
}

/// Waiting requests remain actionable even if the player turned off pop-ups.
fn decisions(commands: &mut Commands, kit: Kit, notice: &Notice, line: Entity) -> Entity {
    use client_core::i18n::ChatPhrase;
    let labels = match &notice.about {
        About::FriendRequest(_) | About::GroupInvite(_) => {
            [ChatPhrase::Accept, ChatPhrase::Decline]
        }
        About::TableInvite(_) => [
            if notice.glyph == glyph::EYE {
                ChatPhrase::WatchButton
            } else {
                ChatPhrase::JoinButton
            },
            ChatPhrase::NotNow,
        ],
        _ => return line,
    };
    for (i, label) in labels.into_iter().enumerate() {
        let yes = i == 0;
        let (mark, ink) = if yes {
            (glyph::CHECK, tokens::GAIN)
        } else {
            (glyph::CLOSE, tokens::DANGER)
        };
        let button = notice_parts::icon(
            commands,
            kit,
            mark,
            ink,
            label.text(kit.language),
            NoticePress::Decide(notice.about.clone(), yes),
        );
        commands.entity(line).add_child(button);
    }
    line
}

/// What stands there while nothing does: what will.
fn nothing(commands: &mut Commands, kit: Kit, lang: Lang) -> Entity {
    let empty = crate::shellkit::states::empty(
        commands,
        kit,
        glyph::BELL_SLASH,
        Phrase::ShellBellEmpty.text(lang),
        None,
    );
    let hint = super::super::parts::line(
        commands,
        kit,
        Phrase::ShellBellEmptyHint.text(lang),
        kit.m.small,
        tokens::MUTED,
    );
    commands.entity(hint).insert(TextLayout::new(
        Justify::Center,
        bevy::text::LineBreak::WordBoundary,
    ));
    commands.entity(empty).add_child(hint);
    empty
}

/// The list's head: the bell, gilt, and its name, over a hairline.
fn head(commands: &mut Commands, kit: Kit, title: &str) -> Entity {
    let head = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(10.0),
                padding: UiRect::axes(kit.m.px(14.), kit.m.px(6.)),
                flex_shrink: 0.,
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(tokens::BORDER),
            Pickable::IGNORE,
        ))
        .id();
    let mark = commands
        .spawn((
            Text::new(glyph::BELL.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.text),
            TextColor(tokens::GOLD),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(title),
            TextLayout::no_wrap(),
            ElideText::new(title),
            crate::hud::tf_bold(kit.fonts, kit.m.text),
            TextColor(tokens::INK),
            Pickable::IGNORE,
        ))
        .id();
    let title = clip(commands, words);
    commands.entity(head).add_children(&[mark, title]);
    head
}

/// A section's caption inside the list.
fn section(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    let caption = super::super::parts::caption(commands, kit, text);
    commands.entity(caption).insert(Node {
        margin: UiRect::new(kit.m.px(6.0), Val::ZERO, kit.m.px(6.0), kit.m.px(4.0)),
        ..default()
    });
    caption
}

/// One line, a button to what it is about: its mark on a round plate, what
/// it says, and under it how much or when; a line new since the bell was
/// last opened is lit and dotted.
struct Parts {
    line: Entity,
    disc: Entity,
    said: Entity,
    detail: Entity,
    time: Entity,
    number: Entity,
    dot: Option<Entity>,
}

fn clip(commands: &mut Commands, child: Entity) -> Entity {
    commands
        .spawn((
            Node {
                flex_grow: 1.,
                flex_basis: Val::ZERO,
                min_width: Val::ZERO,
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(child)
        .id()
}

fn label(commands: &mut Commands, kit: Kit, text: &str, headline: bool) -> Entity {
    let entity = commands.spawn((
        Text::new(text),
        ElideText::new(text),
        TextLayout::no_wrap(),
        if headline {
            crate::hud::tf_bold(kit.fonts, kit.m.scaled(14.))
        } else {
            crate::hud::tf(kit.fonts, kit.m.small)
        },
        TextColor(if headline { tokens::INK } else { tokens::MUTED }),
        Pickable::IGNORE,
    ));
    entity.id()
}

fn row(commands: &mut Commands, kit: Kit, card: &list::Card, press: impl Bundle) -> Parts {
    let n = &card.notice;
    let ground = if card.fresh {
        tokens::ACCENT.with_alpha(0.10)
    } else {
        Color::NONE
    };
    let line = commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: kit.m.px(4.),
                flex_shrink: 0.,
                height: kit.m.px(56.),
                padding: UiRect::new(kit.m.px(11.), kit.m.px(8.), Val::ZERO, Val::ZERO),
                border_radius: BorderRadius::all(kit.m.px(10.)),
                ..default()
            },
            BackgroundColor(ground),
            crate::ambience::Feel::rising_to(ground, tokens::HOVER),
            press,
        ))
        .id();
    notice_parts::edge(commands, kit, line, card.ink);
    let disc = crate::notices::disc(commands, kit, n.sender.as_ref(), n.glyph, card.ink);
    let said = label(commands, kit, &n.text, true);
    if let Some(person) = &n.sender {
        commands
            .entity(said)
            .insert((Pickable::default(), crate::social::person_link(person)));
    }
    let top = clip(commands, said);
    let detail = label(
        commands,
        kit,
        n.detail.as_deref().unwrap_or_default(),
        false,
    );
    let below = clip(commands, detail);
    let words = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                flex_basis: Val::ZERO,
                min_width: Val::ZERO,
                margin: UiRect::left(kit.m.px(8.)),
                row_gap: kit.m.px(2.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(top)
        .id();
    for e in [top, below] {
        commands.entity(e).entry::<Node>().and_modify(|mut node| {
            node.flex_basis = Val::Auto;
            node.flex_grow = 0.;
        });
    }
    commands.entity(words).add_child(below);
    if n.detail.is_none() {
        commands
            .entity(below)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
    }
    let (meta, time, number) = row_meta(commands, kit, card);
    commands.entity(line).add_children(&[disc, words, meta]);
    let dot = (n.about == About::MyTable).then(|| {
        let dot = commands
            .spawn((
                Node {
                    width: kit.m.px(8.),
                    height: kit.m.px(8.),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(tokens::ACCENT),
                if card.fresh {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(line).add_child(dot);
        dot
    });
    Parts {
        line,
        disc,
        said,
        detail,
        time,
        number,
        dot,
    }
}

fn row_meta(commands: &mut Commands, kit: Kit, card: &list::Card) -> (Entity, Entity, Entity) {
    let n = &card.notice;
    let time = commands
        .spawn((
            Text::new(&card.age),
            TextLayout::no_wrap(),
            crate::hud::tf(kit.fonts, kit.m.small * 0.9),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let (pill, number) = notice_parts::count(commands, kit.fonts, kit.m.factor, n.unread);
    let meta = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                flex_shrink: 0.,
                width: kit.m.px(64.),
                row_gap: kit.m.px(2.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[time, pill])
        .id();
    if n.unread == 0 {
        commands
            .entity(pill)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
    }
    if card.age.is_empty() && n.unread == 0 {
        commands
            .entity(meta)
            .entry::<Node>()
            .and_modify(|mut n| n.display = Display::None);
    }

    (meta, time, number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_line_has_its_own_mark() {
        let marks = [
            mark(&BellItem::Joined("Ole#9".into())).0,
            mark(&BellItem::Left("Ole#9".into())).0,
            mark(&BellItem::Filled).0,
        ];
        assert_ne!(marks[0], marks[1]);
        assert_ne!(marks[1], marks[2]);
        assert_ne!(marks[0], marks[2]);
    }
}
