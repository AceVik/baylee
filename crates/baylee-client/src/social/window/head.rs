//! The window's head: the tab row and its buttons, the Group tab's bar,
//! and the pills and text buttons they are built of.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

#[derive(Clone, Copy, Hash, Debug, PartialEq, Eq)]
enum Labels {
    Full,
    Names,
    Active,
    Icons,
}

/// Keep every channel reachable at minimum width. Layout only changes
/// when crossing a threshold, not on each pixel of a resize.
#[derive(Clone, Copy, Hash)]
pub(super) struct Style {
    labels: Labels,
    frame: Frame,
    filter: Filter,
    /// The older tables' button: whether it stands, and is pressed in.
    older: (bool, bool),
    pub(super) compact: bool,
    pub(super) searching: bool,
    /// Only the head stands.
    pub(super) folded: bool,
    pub(super) presence: Option<ChatPhrase>,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Filter {
    Default,
    Custom,
    Hidden,
}

impl Style {
    #[allow(clippy::too_many_arguments)] // the row's width and what stands in it
    pub(super) fn new(
        width: f32,
        frame: Frame,
        guest: bool,
        counts: &[(ChatTab, u32, bool)],
        active: ChatTab,
        lang: Lang,
        filter: &TabFilter,
        older: (bool, bool),
    ) -> Self {
        let lobby = frame == Frame::Lobby;
        let tools = 2.0
            + f32::from(older.0)
            + if frame == Frame::Dock {
                0.0
            } else {
                f32::from(!guest)
                    + f32::from(lobby)
                    + if active == ChatTab::Log {
                        0.
                    } else {
                        1. + f32::from(frame != Frame::Room)
                    }
            };
        let available = width - resize::HANDLE - 12.0 - tools * (HEAD_BTN + 4.0);
        let mut icons = 0.0;
        let mut names = 0.0;
        let mut full = 0.0;
        let mut current = 0.0;
        for &(tab, count, _) in counts {
            let name = tab_name(tab, lang)
                .chars()
                .map(|ch| if ch.is_ascii() { 7.4 } else { 13.0 })
                .sum::<f32>();
            let badge = if count > 0 { 30.0 } else { 0.0 };
            icons += 32.0;
            names += name + 15.0 + badge;
            full += name + 33.0 + badge;
            if active == tab {
                current = name + 6.0;
            }
        }
        let labels = if available >= full {
            Labels::Full
        } else if available >= names {
            Labels::Names
        } else if available >= icons + current {
            Labels::Active
        } else {
            Labels::Icons
        };
        let filter = if filter::hidden_channel(active, filter).is_some() {
            Filter::Hidden
        } else if *filter == TabFilter::standard(active) {
            Filter::Default
        } else {
            Filter::Custom
        };
        Self {
            labels,
            frame,
            filter,
            older,
            compact: false,
            searching: false,
            folded: false,
            presence: (!guest).then_some(ChatPhrase::StatusOffline),
        }
    }
}

fn channel(tab: ChatTab, inks: &Inks) -> (char, Color) {
    match tab {
        ChatTab::Global => (glyph::CHAT, rows::GLOBAL_INK),
        ChatTab::Table => (glyph::CHAIR, inks.accent),
        ChatTab::Team => (glyph::SHIELD, rows::TEAM_INK),
        ChatTab::Private => (glyph::ENVELOPE, rows::WHISPER_INK),
        ChatTab::Group => (glyph::FRIENDS, rows::GROUP_INK),
        ChatTab::Log => (glyph::LOG, inks.accent),
        ChatTab::All => (glyph::BARS, inks.accent),
    }
}

fn tab_chip(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    (tab, unread, urgent): (ChatTab, u32, bool),
    on: bool,
    inks: &Inks,
    labels: Labels,
) -> Entity {
    let (mark, accent) = channel(tab, inks);
    let ink = if on {
        accent
    } else if unread > 0 {
        inks.ink
    } else {
        inks.soft
    };
    let bg = if on {
        accent.with_alpha(0.105)
    } else {
        Color::NONE
    };
    let caption = tab_name(tab, lang);
    let compact = matches!(labels, Labels::Active | Labels::Icons);
    let button = commands
        .spawn((
            UiButton,
            ChatPress::Tab(tab),
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: zpx(4.0),
                min_width: zpx(0.0),
                padding: UiRect::new(zpx(6.0), zpx(6.0), zpx(2.0), zpx(0.0)),
                border: UiRect::bottom(zpx(2.0)),
                border_radius: BorderRadius::top(zpx(5.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(if on { accent } else { Color::NONE }),
            Feel::new(bg),
            super::super::hint_bundle(caption),
        ))
        .id();
    if labels != Labels::Names {
        let icon = commands
            .spawn((
                Text::new(mark.to_string()),
                icon_tf(fonts, z(if compact { 13.0 } else { 10.5 })),
                TextColor(if on { accent } else { ink }),
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(button).add_child(icon);
    }
    if !compact || (on && labels == Labels::Active) {
        let label = commands
            .spawn((
                Text::new(caption),
                if on {
                    tf_bold(fonts, z(12.5))
                } else {
                    tf(fonts, z(12.5))
                },
                TextColor(ink),
                TextLayout::no_wrap(),
                Node {
                    min_width: zpx(0.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(button).add_child(label);
    }
    if unread > 0 {
        let pill = count_pill(commands, fonts, unread, urgent, inks);
        if compact {
            commands
                .entity(pill)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.position_type = PositionType::Absolute;
                    node.top = zpx(0.0);
                    node.right = zpx(-3.0);
                });
        }
        commands.entity(button).add_child(pill);
    }
    button
}

/// The tab row's contents: the tabs left, the head's buttons right.
pub(super) fn head_parts(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    counts: &[(ChatTab, u32, bool)],
    active: ChatTab,
    style: Style,
) -> Vec<Entity> {
    let inks = style.frame.inks();
    let mut out = Vec::new();
    for &entry in counts {
        out.push(tab_chip(
            commands,
            fonts,
            lang,
            entry,
            entry.0 == active,
            &inks,
            style.labels,
        ));
    }
    let spacer = commands
        .spawn((
            Node {
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    out.push(spacer);
    append_tools(commands, fonts, lang, active, style, &inks, &mut out);
    out
}

fn presence_dot(commands: &mut Commands, presence: ChatPhrase, inks: &Inks) -> Entity {
    let ink = match presence {
        ChatPhrase::StatusOnline => rows::TEAM_INK,
        ChatPhrase::StatusAway => palette::CANDLE,
        ChatPhrase::StatusDnd => palette::DANGER,
        _ => inks.soft,
    };
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: zpx(0.),
                right: zpx(0.),
                width: zpx(7.),
                height: zpx(7.),
                border_radius: BorderRadius::MAX,
                border: UiRect::all(zpx(1.)),
                ..default()
            },
            BackgroundColor(ink),
            BorderColor::all(rows::LOBBY_GROUND),
            Pickable::IGNORE,
        ))
        .id()
}

/// One of the head's tools: a glyph, lit while what it opens stands.
fn tool(
    commands: &mut Commands,
    fonts: &UiFonts,
    inks: &Inks,
    marked: bool,
    (glyph, press, tip): (char, ChatPress, String),
) -> Entity {
    let bg = if marked {
        inks.accent.with_alpha(0.14)
    } else {
        Color::NONE
    };
    commands
        .spawn((
            UiButton,
            press,
            Node {
                width: zpx(HEAD_BTN),
                height: zpx(HEAD_BTN),
                align_self: AlignSelf::Center,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin: UiRect::left(zpx(4.0)),
                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            Feel::new(bg),
            super::super::hint_bundle(tip),
            children![(
                Text::new(glyph.to_string()),
                icon_tf(fonts, z(11.5)),
                TextColor(if marked { inks.accent } else { inks.soft }),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// A tool with what the keyboard's cursor knows it by, lit while what it
/// opens is open.
fn walked_tool(
    commands: &mut Commands,
    fonts: &UiFonts,
    inks: &Inks,
    style: Style,
    (glyph, press, tip): (char, ChatPress, String),
) -> Entity {
    let walks = match press {
        ChatPress::Older(_) => Some(stops::one("older")),
        ChatPress::Larger => Some(stops::one("larger")),
        ChatPress::Fold => Some(stops::one("fold")),
        ChatPress::Minimise if style.frame == Frame::Room => Some(stops::one("fold")),
        ChatPress::Close => Some(stops::one("close")),
        _ => None,
    };
    let marked = (press == ChatPress::Gear && style.filter != Filter::Default)
        || (press == ChatPress::Compact && style.compact)
        || (press == ChatPress::Search && style.searching)
        || (matches!(press, ChatPress::Older(_)) && style.older.1);
    let button = tool(commands, fonts, inks, marked, (glyph, press, tip));
    if let Some(walks) = walks {
        commands.entity(button).insert(walks);
    }
    button
}

fn append_tools(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    active: ChatTab,
    style: Style,
    inks: &Inks,
    out: &mut Vec<Entity>,
) {
    let tool = |commands: &mut Commands, glyph: char, press: ChatPress, tip: String| {
        walked_tool(commands, fonts, inks, style, (glyph, press, tip))
    };
    if style.older.0 {
        let mark = tool(
            commands,
            glyph::RECENT,
            ChatPress::Older(if style.older.1 {
                OlderPress::Back
            } else {
                OlderPress::List
            }),
            ChatPhrase::OlderTables.text(lang).to_owned(),
        );
        out.push(mark);
    }
    // At the foot of the table two buttons more: larger, and away.
    if style.frame == Frame::Dock {
        for (glyph, press, tip) in [
            (
                glyph::EXPAND,
                ChatPress::Larger,
                ChatPhrase::LargerTableChat,
            ),
            (
                glyph::CHEVRON_DOWN,
                ChatPress::Fold,
                ChatPhrase::FoldTableChat,
            ),
        ] {
            out.push(tool(commands, glyph, press, tip.text(lang).to_owned()));
        }
        return;
    }
    // The lock is the line under the tabs (owner, 13.10.), not a tool here.
    if active != ChatTab::Log {
        // In the waiting room every message is one line already.
        let room = style.frame == Frame::Room;
        let find = ChatPhrase::SearchHistory;
        for (glyph, press, tip) in [
            (glyph::MAGNIFIER, ChatPress::Search, find),
            (
                glyph::VIEW_ROWS,
                ChatPress::Compact,
                ChatPhrase::CompactChat,
            ),
        ]
        .into_iter()
        .filter(|(_, press, _)| !(room && *press == ChatPress::Compact))
        {
            out.push(tool(commands, glyph, press, tip.text(lang).to_owned()));
        }
    }
    if let Some(presence) = style.presence {
        let title = ChatPhrase::FriendsTitle.text(lang);
        let tip = format!("{title} · {}", presence.text(lang));
        let friend = tool(commands, glyph::FRIENDS, ChatPress::Friends, tip);
        let dot = presence_dot(commands, presence, inks);
        commands.entity(friend).add_child(dot);
        out.push(friend);
    }
    out.push(tool(
        commands,
        if style.filter == Filter::Hidden {
            glyph::EYE_SLASH
        } else {
            glyph::GEAR
        },
        ChatPress::Gear,
        if style.filter == Filter::Hidden {
            ChatPhrase::ChannelHidden.text(lang).to_owned()
        } else {
            ChatPhrase::FilterTitle.fill(lang, &[tab_name(active, lang)])
        },
    ));
    if style.frame == Frame::Room {
        let (glyph, tip) = if style.folded {
            (glyph::CHEVRON_UP, ChatPhrase::ChatTitle)
        } else {
            (glyph::CHEVRON_DOWN, ChatPhrase::FoldTableChat)
        };
        let fold = tool(commands, glyph, ChatPress::Minimise, tip.text(lang).into());
        out.push(fold);
        return;
    }
    if style.frame == Frame::Lobby {
        out.push(tool(
            commands,
            glyph::MINUS,
            ChatPress::Minimise,
            ChatPhrase::ChatTitle.text(lang).to_string(),
        ));
    }
    out.push(tool(
        commands,
        glyph::CLOSE,
        ChatPress::Close,
        baylee_client_core::i18n::Phrase::TransferClose
            .text(lang)
            .to_string(),
    ));
}

/// The height of an unread count's pill, and its least width (owner,
/// 15.12.2026: "besser sichtbare Benachrichtigungen"; it was 14).
pub(crate) const COUNT_PILL: f32 = 18.0;

/// The dark rim around a count's pill.
const COUNT_RIM: Color = Color::srgba(0.05, 0.035, 0.022, 0.92);

/// An unread count's pill: `CANDLE` ground, rose for a whisper or a
/// mention, `99+` at most (§3.2).
pub(crate) fn count_pill(
    commands: &mut Commands,
    fonts: &UiFonts,
    count: u32,
    urgent: bool,
    inks: &Inks,
) -> Entity {
    let text = if count > 99 {
        "99+".to_string()
    } else {
        count.to_string()
    };
    let ground = if urgent {
        rows::WHISPER_INK
    } else {
        inks.accent
    };
    commands
        .spawn((
            Node {
                min_width: zpx(COUNT_PILL),
                height: zpx(COUNT_PILL),
                padding: UiRect::horizontal(zpx(5.0)),
                border: UiRect::all(zpx(1.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(zpx(COUNT_PILL / 2.0)),
                ..default()
            },
            BackgroundColor(ground),
            // A dark rim parts the pill from any glass or row under it.
            BorderColor::all(COUNT_RIM),
            Pickable::IGNORE,
            children![(
                Text::new(text),
                tf_bold(fonts, z(11.0)),
                TextColor(palette::DIALOG),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// The Group tab's bar: the shown group's name with its dropdown, and its
/// member count.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one part, top to bottom
pub(super) fn group_bar(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    groups: &[(String, String, u32)],
    shown: Option<&str>,
    menu: bool,
    inks: &Inks,
) -> Vec<Entity> {
    let Some(shown) = shown else {
        let label = commands
            .spawn((
                Text::new(ChatPhrase::NoGroupYet.text(lang)),
                tf(fonts, z(11.5)),
                TextColor(inks.soft),
                Pickable::IGNORE,
            ))
            .id();
        let new = text_button(
            commands,
            fonts,
            ChatPhrase::NewGroupButton.text(lang),
            ChatPress::NewGroup,
            inks,
        );
        return vec![label, new];
    };
    let name = groups
        .iter()
        .find(|(id, _, _)| id == shown)
        .map_or_else(String::new, |(_, n, _)| n.clone());
    let group = machine.contacts().group(shown);
    let members = group.map_or(0, |g| g.members.len());
    let online = group.map_or(0, |g| {
        g.members
            .iter()
            .filter(|m| {
                m.person.tag == machine.me().tag
                    || machine.contacts().friend(&m.person.tag).is_some_and(|f| {
                        f.presence.status != baylee_protocol::social::Shown::Offline
                    })
            })
            .count()
    });
    let picker = commands
        .spawn((
            UiButton,
            ChatPress::GroupMenu,
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: zpx(6.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::new(Color::NONE),
            children![
                (
                    Text::new(name),
                    tf_bold(fonts, z(11.5)),
                    TextColor(rows::GROUP_INK),
                    Pickable::IGNORE,
                ),
                (
                    Text::new(glyph::CHEVRON_DOWN.to_string()),
                    icon_tf(fonts, z(8.0)),
                    TextColor(inks.soft),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    if menu {
        let list = commands
            .spawn((
                ChatSurface,
                Node {
                    position_type: PositionType::Absolute,
                    top: zpx(SUB_H),
                    left: zpx(0.0),
                    min_width: zpx(220.0),
                    flex_direction: FlexDirection::Column,
                    // A menu of the kit's: its radius, ground and rim.
                    padding: UiRect::all(zpx(6.0)),
                    border: UiRect::all(zpx(1.0)),
                    border_radius: BorderRadius::all(Val::Px(
                        crate::shellkit::tokens::RADIUS_PANEL,
                    )),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                crate::shellkit::glass::ground_of(
                    inks.hour.look(),
                    crate::shellkit::glass::Density::Solid,
                ),
                crate::shellkit::glass::rim_of(inks.hour.look()),
                crate::shellkit::surfaces::elevation_popover(),
                stacked(20),
            ))
            .id();
        for (id, name, unread) in groups {
            let tick = if id == shown { "\u{2713} " } else { "   " };
            let label = if *unread > 0 {
                format!("{tick}{name}  ({unread})")
            } else {
                format!("{tick}{name}")
            };
            let row = text_button(
                commands,
                fonts,
                &label,
                ChatPress::ShowGroup(id.clone()),
                inks,
            );
            commands.entity(list).add_child(row);
        }
        let new = text_button(
            commands,
            fonts,
            ChatPhrase::NewGroupButton.text(lang),
            ChatPress::NewGroup,
            inks,
        );
        commands.entity(list).add_child(new);
        commands.entity(picker).add_child(list);
    }
    let count = commands
        .spawn((
            Text::new(
                ChatPhrase::GroupCount.fill(lang, &[&members.to_string(), &online.to_string()]),
            ),
            tf(fonts, z(11.0)),
            TextColor(inks.soft),
            Pickable::IGNORE,
        ))
        .id();
    vec![picker, count]
}

/// A plain text button.
pub(crate) fn text_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    press: ChatPress,
    inks: &Inks,
) -> Entity {
    commands
        .spawn((
            UiButton,
            press,
            Node {
                padding: UiRect::axes(zpx(8.0), zpx(3.0)),
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::new(Color::NONE),
            children![(
                Text::new(label.to_string()),
                tf(fonts, z(11.5)),
                TextColor(inks.ink),
                Pickable::IGNORE,
            )],
        ))
        .id()
}
