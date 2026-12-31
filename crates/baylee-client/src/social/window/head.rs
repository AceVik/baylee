//! The window's head: the tab row and its buttons, a group's bar, and the
//! pills and text buttons they are built of.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

/// One tab as the head draws it.
#[derive(Clone, Hash, Debug)]
pub(super) struct Tab {
    pub(super) view: ChatView,
    /// What stands on it: a person's or a group's name, or the fixed tab's.
    pub(super) name: String,
    /// Whose picture it wears: a person's whole handle.
    pub(super) face: Option<String>,
    pub(super) unread: u32,
    pub(super) urgent: bool,
}

/// The tabs that stand, with their names and counts.
pub(super) fn tabs(machine: &Social, shown: &ChatView, in_game: bool, lang: Lang) -> Vec<Tab> {
    machine
        .views(shown, in_game)
        .into_iter()
        .map(|view| {
            let (unread, urgent) = machine.view_unread(&view);
            let face = view
                .own()
                .and_then(|conv| conv.partner(&machine.me().tag))
                .map(|tag| machine.person(tag).handle);
            Tab {
                name: view_name(machine, &view, lang),
                face,
                unread,
                urgent,
                view,
            }
        })
        .collect()
}

/// How the fixed tabs are named. A person's and a group's tab always shows
/// its name: a picture alone says too little.
#[derive(Clone, Copy, Hash, Debug, PartialEq, Eq)]
enum Labels {
    Full,
    Names,
    Active,
}

/// The widest a name gets on a person's or a group's tab.
const NAME_MAX: f32 = 104.0;
/// The picture on a person's tab.
const FACE: f32 = 18.0;
/// The cross on a person's tab.
const CROSS: f32 = 18.0;
/// The button that lists the tabs without room.
const MORE: f32 = 44.0;

impl Tab {
    fn width(&self, on: bool, labels: Labels) -> f32 {
        let name = self
            .name
            .chars()
            .map(|ch| if ch.is_ascii() { 7.4 } else { 13.0 })
            .sum::<f32>();
        let badge = if self.unread > 0 { 30.0 } else { 0.0 };
        if self.view.own().is_some() {
            let cross = if on && self.view.is_person() {
                finger(CROSS) + 4.0
            } else {
                0.0
            };
            return name.min(NAME_MAX) + 38.0 + badge + cross;
        }
        match labels {
            Labels::Full => name + 33.0 + badge,
            Labels::Names => name + 15.0 + badge,
            Labels::Active if on => name + 38.0,
            Labels::Active => finger(32.0),
        }
    }
}

/// Which tabs stand in a row `available` wide, by their places, and how the
/// fixed ones are named. The one shown always stands. Where not all have
/// room, the fixed ones come first, then the people, the newest first, then
/// the groups; the rest is on the list behind the button at the row's end.
fn lay(available: f32, tabs: &[Tab], shown: &ChatView) -> (Labels, Vec<usize>) {
    let on = |tab: &Tab| tab.view == *shown;
    for labels in [Labels::Full, Labels::Names, Labels::Active] {
        let width: f32 = tabs.iter().map(|tab| tab.width(on(tab), labels)).sum();
        if width <= available {
            return (labels, (0..tabs.len()).collect());
        }
    }
    let labels = Labels::Active;
    let mut stand: Vec<usize> = tabs.iter().position(on).into_iter().collect();
    let mut used: f32 = finger(MORE)
        + stand
            .iter()
            .map(|at| tabs[*at].width(true, labels))
            .sum::<f32>();
    let kinds: [fn(&ChatView) -> bool; 3] = [
        |view| view.own().is_none(),
        ChatView::is_person,
        |view| view.own().is_some() && !view.is_person(),
    ];
    'row: for kind in kinds {
        for (at, tab) in tabs.iter().enumerate() {
            if on(tab) || !kind(&tab.view) {
                continue;
            }
            let width = tab.width(false, labels);
            if used + width > available {
                break 'row;
            }
            used += width;
            stand.push(at);
        }
    }
    stand.sort_unstable();
    (labels, stand)
}

/// Keep every channel reachable at minimum width. Layout only changes
/// when crossing a threshold, not on each pixel of a resize.
#[derive(Clone, Hash)]
#[allow(clippy::struct_excessive_bools)] // each says whether one thing stands
pub(super) struct Style {
    labels: Labels,
    /// The tabs with room in the row, by their places.
    stand: Vec<usize>,
    frame: Frame,
    filter: Filter,
    /// The older tables' button: whether it stands, and is pressed in.
    older: (bool, bool),
    /// The list of all tabs stands in the tab's place.
    pub(super) listing: bool,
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
        tabs: &[Tab],
        shown: &ChatView,
        filter: &TabFilter,
        older: (bool, bool),
    ) -> Self {
        let lobby = frame == Frame::Lobby;
        let active = shown.tab();
        let tools = 2.0
            + f32::from(older.0)
            + f32::from(!guest)
            + f32::from(lobby)
            + if active == ChatTab::Log {
                0.
            } else {
                1. + f32::from(frame != Frame::Room)
            };
        let available = width - resize::HANDLE - 12.0 - tools * (finger(HEAD_BTN) + 4.0);
        let (labels, stand) = lay(available, tabs, shown);
        let filter = if filter::hidden_channel(active, filter).is_some() {
            Filter::Hidden
        } else if *filter == TabFilter::standard(active) {
            Filter::Default
        } else {
            Filter::Custom
        };
        Self {
            labels,
            stand,
            frame,
            filter,
            older,
            listing: false,
            compact: false,
            searching: false,
            folded: false,
            presence: (!guest).then_some(ChatPhrase::StatusOffline),
        }
    }
}

/// A kind of tab's mark and its ink.
pub(super) fn channel(tab: ChatTab, inks: &Inks) -> (char, Color) {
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

/// A tab's own ground and the line under it, lit while it is the one shown.
fn chip(commands: &mut Commands, tab: &Tab, on: bool, accent: Color) -> Entity {
    let bg = if on {
        accent.with_alpha(0.105)
    } else {
        Color::NONE
    };
    commands
        .spawn((
            UiButton,
            ChatPress::Tab(tab.view.clone()),
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: zpx(4.0),
                min_width: least(),
                min_height: least(),
                padding: UiRect::new(zpx(6.0), zpx(6.0), zpx(2.0), zpx(0.0)),
                border: UiRect::bottom(zpx(2.0)),
                border_radius: BorderRadius::top(zpx(5.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(if on { accent } else { Color::NONE }),
            Feel::new(bg),
            super::super::hint_bundle(tab.face.clone().unwrap_or_else(|| tab.name.clone())),
        ))
        .id()
}

/// A tab's name.
fn chip_name(
    commands: &mut Commands,
    fonts: &UiFonts,
    tab: &Tab,
    on: bool,
    ink: Color,
    most: Val,
) -> Entity {
    commands
        .spawn((
            Text::new(tab.name.clone()),
            if on {
                tf_bold(fonts, z(12.5))
            } else {
                tf(fonts, z(12.5))
            },
            TextColor(ink),
            TextLayout::no_wrap(),
            Node {
                min_width: zpx(0.0),
                max_width: most,
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

fn tab_chip(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    tab: &Tab,
    on: bool,
    inks: &Inks,
    labels: Labels,
) -> Entity {
    let (mark, accent) = channel(tab.view.tab(), inks);
    let ink = if on {
        accent
    } else if tab.unread > 0 {
        inks.ink
    } else {
        inks.soft
    };
    let button = chip(commands, tab, on, accent);
    let own = tab.view.own();
    let compact = own.is_none() && labels == Labels::Active;
    if let Some(face) = &tab.face {
        crate::social::card::link(commands, button, face, false);
        let face = crate::shellkit::avatar::disc(commands, fonts, face, z(FACE));
        commands.entity(button).add_child(face);
    } else if own.is_some() || labels != Labels::Names {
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
    if !compact || on {
        let most = if own.is_some() {
            zpx(NAME_MAX)
        } else {
            Val::Auto
        };
        let name = chip_name(commands, fonts, tab, on, ink, most);
        commands.entity(button).add_child(name);
    }
    if tab.unread > 0 {
        let pill = count_pill(commands, fonts, tab.unread, tab.urgent, inks);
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
    if on && let Some(cross) = cross(commands, fonts, lang, &tab.view, inks) {
        commands.entity(button).add_child(cross);
    }
    button
}

/// The cross that closes a person's tab; no other tab has one.
pub(super) fn cross(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    view: &ChatView,
    inks: &Inks,
) -> Option<Entity> {
    let conv = view.own().filter(|_| view.is_person())?.clone();
    Some(
        commands
            .spawn((
                UiButton,
                ChatPress::CloseTab(conv),
                Node {
                    width: fpx(CROSS),
                    height: fpx(CROSS),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(Val::Px(
                        crate::shellkit::tokens::RADIUS_CONTROL,
                    )),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                Feel::new(Color::NONE),
                super::super::hint_bundle(ChatPhrase::CloseTab.text(lang)),
                children![(
                    Text::new(glyph::CLOSE.to_string()),
                    icon_tf(fonts, z(9.0)),
                    TextColor(inks.soft),
                    Pickable::IGNORE,
                )],
            ))
            .id(),
    )
}

/// The tab row's contents: the tabs left, the head's buttons right.
pub(super) fn head_parts(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    tabs: &[Tab],
    shown: &ChatView,
    style: &Style,
) -> Vec<Entity> {
    let inks = style.frame.inks();
    let mut out = Vec::new();
    for (place, tab) in style
        .stand
        .iter()
        .filter_map(|at| tabs.get(*at))
        .enumerate()
    {
        let chip = tab_chip(
            commands,
            fonts,
            lang,
            tab,
            tab.view == *shown,
            &inks,
            style.labels,
        );
        if let Some(walks) = stops::item("tab", place) {
            commands.entity(chip).insert(walks);
        }
        out.push(chip);
    }
    if style.stand.len() < tabs.len() || style.listing {
        let folded = tabs
            .iter()
            .enumerate()
            .filter(|(at, _)| !style.stand.contains(at));
        let (unread, urgent) = folded.fold((0, false), |(sum, urgent), (_, tab)| {
            (sum + tab.unread, urgent || tab.urgent)
        });
        let press = ChatPress::Older(if style.listing {
            OlderPress::Back
        } else {
            OlderPress::Talks
        });
        let more = tool(
            commands,
            fonts,
            &inks,
            style.listing,
            (
                glyph::CHEVRON_DOWN,
                press,
                ChatPhrase::AllConversations.text(lang).to_owned(),
            ),
        );
        commands.entity(more).insert(stops::one("more"));
        if unread > 0 {
            let pill = count_pill(commands, fonts, unread, urgent, &inks);
            commands
                .entity(pill)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.position_type = PositionType::Absolute;
                    node.top = zpx(-6.0);
                    node.right = zpx(-10.0);
                });
            commands.entity(more).add_child(pill);
        }
        out.push(more);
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
    append_tools(commands, fonts, lang, shown.tab(), style, &inks, &mut out);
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
                width: fpx(HEAD_BTN),
                height: fpx(HEAD_BTN),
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
    style: &Style,
    (glyph, press, tip): (char, ChatPress, String),
) -> Entity {
    let walks = match press {
        ChatPress::Older(_) => Some(stops::one("older")),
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
    style: &Style,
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

/// A group's bar: its name, and how many are in it and here.
pub(super) fn group_bar(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    name: &str,
    (members, online): (usize, usize),
    inks: &Inks,
) -> Vec<Entity> {
    let name = commands
        .spawn((
            Text::new(name),
            tf_bold(fonts, z(11.5)),
            TextColor(rows::GROUP_INK),
            TextLayout::no_wrap(),
            Node {
                min_width: zpx(0.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let count = commands
        .spawn((
            Text::new(
                ChatPhrase::GroupCount.fill(lang, &[&members.to_string(), &online.to_string()]),
            ),
            tf(fonts, z(11.0)),
            TextColor(inks.soft),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    vec![name, count]
}

/// How many are in a group, and how many of them are here.
pub(super) fn group_count(machine: &Social, id: &str) -> (usize, usize) {
    let Some(group) = machine.contacts().group(id) else {
        return (0, 0);
    };
    let here = group.members.iter().filter(|m| {
        m.person.tag == machine.me().tag
            || machine
                .contacts()
                .friend(&m.person.tag)
                .is_some_and(|f| f.presence.status != baylee_protocol::social::Shown::Offline)
    });
    (group.members.len(), here.count())
}

/// An answer under a line, reached by the keyboard's cursor as well.
pub(crate) fn line_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    label: &str,
    press: ChatPress,
    inks: &Inks,
) -> Entity {
    let button = text_button(commands, fonts, label, press, inks);
    let ground = inks.accent.with_alpha(0.14);
    commands.entity(button).insert((
        BackgroundColor(ground),
        Feel::new(ground),
        stops::one("answer"),
    ));
    button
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
                min_height: least(),
                align_items: AlignItems::Center,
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
