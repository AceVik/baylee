//! What stands in the place of a tab. The tables sat at before, behind a
//! button in the chat's head, wherever the chat stands: a list by table (when,
//! who else sat there, which format), one table's chat to read, and the way to
//! delete one or all of them. And the list of all conversations, where the
//! head has no room for every tab.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use baylee_client_core::social::OlderTable;

/// What the chat shows instead of its tab.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Older {
    /// The list.
    List,
    /// The chat of this table, by its game.
    Table(String),
    /// Every tab there is, those without room in the head included.
    Talks,
}

/// A press on the list or the bar over it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OlderPress {
    /// Shows the list.
    List,
    /// Shows every tab in a list.
    Talks,
    /// Back to the tab.
    Back,
    /// Reads one table's chat.
    Open(String),
    /// Deletes one table's chat, or every one: the first press asks.
    Delete(Option<String>),
}

/// Carries out a press.
pub(in crate::social) fn press(host: &mut SocialHost, ui: &mut ChatUi, press: OlderPress) {
    let armed = ui.older_armed.take();
    match press {
        OlderPress::List => ui.older = Some(Older::List),
        OlderPress::Talks => ui.older = Some(Older::Talks),
        OlderPress::Back => ui.older = None,
        OlderPress::Open(game) => ui.older = Some(Older::Table(game)),
        OlderPress::Delete(what) => {
            if armed.as_ref() == Some(&what) {
                host.act(Intent::ForgetTables(what));
                ui.older = Some(Older::List);
            } else {
                ui.older_armed = Some(what);
            }
        }
    }
    // Reading is not writing: the keys are the table's.
    ui.typing = false;
    // A chat opens at its end, the list at its top.
    ui.follow = !matches!(ui.older, Some(Older::List | Older::Talks));
}

/// When a table was, as the player's own clock has it: `22. December · 20:14`.
pub(crate) fn when(at: u64, lang: Lang) -> String {
    let day = i64::try_from(at / 1000)
        .ok()
        .and_then(|secs| time::OffsetDateTime::from_unix_timestamp(secs).ok())
        .map(|utc| {
            let offset = time::UtcOffset::local_offset_at(utc).unwrap_or(time::UtcOffset::UTC);
            lang.month_day(utc.to_offset(offset).date())
        });
    match day {
        Some(day) => format!("{day} · {}", rows::clock(at)),
        None => rows::clock(at),
    }
}

/// Who else sat there: without their tags, but for two of one name.
pub(crate) fn people(table: &OlderTable, lang: Lang) -> String {
    if table.people.is_empty() {
        return ChatPhrase::TableWithNobody.text(lang).to_owned();
    }
    let name = |handle: &'_ str| handle.split('#').next().unwrap_or(handle).to_owned();
    let names: Vec<String> = table.people.iter().map(|handle| name(handle)).collect();
    let shown = |at: usize| {
        let twice = names.iter().filter(|n| **n == names[at]).count() > 1;
        let shown = if twice { &table.people } else { &names };
        shown[at].clone()
    };
    (1..names.len()).fold(shown(0), |said, at| {
        ChatPhrase::AndTheNext.fill(lang, &[&said, &shown(at)])
    })
}

/// The line under the names: when, the format, how much was said.
fn about(table: &OlderTable, lang: Lang) -> String {
    let mut parts = vec![when(table.at, lang)];
    if let Some(format) = &table.format {
        parts.push(baylee_client_core::lobby::shelf::format_label(lang, format));
    }
    parts.push(ChatPhrase::OlderTableMessages.fill_count(lang, table.messages, &[]));
    parts.join(" · ")
}

/// The bar's contents, and what they were drawn from.
pub(super) fn bar(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    ui: &ChatUi,
    view: &Older,
    inks: &Inks,
) -> Vec<Entity> {
    let (press, tip, title, delete) = match view {
        Older::List => (
            OlderPress::Back,
            ChatPhrase::BackToChat,
            ChatPhrase::OlderTables.text(lang).to_owned(),
            None,
        ),
        Older::Table(game) => (
            OlderPress::List,
            ChatPhrase::OlderTables,
            machine
                .older_tables()
                .iter()
                .find(|t| &t.game == game)
                .map_or_else(String::new, |t| {
                    format!("{} · {}", people(t, lang), about(t, lang))
                }),
            Some(Some(game.clone())),
        ),
        Older::Talks => (
            OlderPress::Back,
            ChatPhrase::BackToChat,
            ChatPhrase::AllConversations.text(lang).to_owned(),
            None,
        ),
    };
    let delete =
        delete.or_else(|| (*view == Older::List && machine.has_older_tables()).then_some(None));
    let back = icon_button(
        commands,
        fonts,
        glyph::ARROW_LEFT,
        ChatPress::Older(press),
        tip.text(lang),
        inks.ink,
    );
    commands.entity(back).insert(stops::one("back"));
    let mut kids = vec![back];
    kids.push(
        commands
            .spawn((
                Text::new(title),
                tf_bold(fonts, z(11.5)),
                TextColor(inks.ink),
                TextLayout::no_wrap(),
                Node {
                    flex_grow: 1.0,
                    flex_shrink: 1.0,
                    min_width: zpx(0.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id(),
    );
    if let Some(what) = delete {
        let delete = delete_button(commands, fonts, lang, ui, what, inks);
        commands.entity(delete).insert(stops::one("delete"));
        kids.push(delete);
    }
    kids
}

/// The delete button: a bin for one table, words for all, and the question
/// in rose once pressed.
fn delete_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    ui: &ChatUi,
    what: Option<String>,
    inks: &Inks,
) -> Entity {
    let armed = ui.older_armed.as_ref() == Some(&what);
    let one = what.is_some();
    let press = ChatPress::Older(OlderPress::Delete(what));
    if armed {
        let inks = Inks {
            ink: palette::DANGER,
            ..*inks
        };
        return head::text_button(
            commands,
            fonts,
            ChatPhrase::DeleteForGood.text(lang),
            press,
            &inks,
        );
    }
    if one {
        icon_button(
            commands,
            fonts,
            glyph::TRASH,
            press,
            ChatPhrase::DeleteTableChat.text(lang),
            inks.soft,
        )
    } else {
        head::text_button(
            commands,
            fonts,
            ChatPhrase::DeleteTableChats.text(lang),
            press,
            inks,
        )
    }
}

fn icon_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    press: ChatPress,
    tip: &str,
    ink: Color,
) -> Entity {
    commands
        .spawn((
            UiButton,
            press,
            Node {
                width: fpx(HEAD_BTN),
                height: fpx(HEAD_BTN),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            Feel::new(Color::NONE),
            super::super::hint_bundle(tip.to_owned()),
            children![(
                Text::new(mark.to_string()),
                icon_tf(fonts, z(11.0)),
                TextColor(ink),
                Pickable::IGNORE,
            )],
        ))
        .id()
}

/// The list's rows: how long the chats are kept and where, then one row a
/// table.
pub(super) fn list_rows(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    machine: &Social,
    ui: &ChatUi,
    tables: &[OlderTable],
    inks: &Inks,
) -> Vec<Entity> {
    let days = machine.prefs().history_days;
    let kept = if tables.is_empty() {
        ChatPhrase::NoOlderTables.text(lang).to_owned()
    } else if days == 0 {
        ChatPhrase::OlderTablesUnkept.text(lang).to_owned()
    } else {
        ChatPhrase::OlderTablesKept.fill(lang, &[&days.to_string()])
    };
    let here = (!tables.is_empty() && machine.older_tables_stay_here())
        .then(|| ChatPhrase::OlderTablesStayHere.text(lang).to_owned());
    let mut kids: Vec<Entity> = [Some(kept), here]
        .into_iter()
        .flatten()
        .map(|line| {
            commands
                .spawn((
                    Text::new(line),
                    tf_italic(fonts, z(inks.pt - 1.0)),
                    TextColor(inks.soft),
                    Node {
                        margin: UiRect::vertical(zpx(4.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id()
        })
        .collect();
    for (at, table) in tables.iter().enumerate() {
        let words = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: zpx(0.0),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    (
                        Text::new(people(table, lang)),
                        tf_bold(fonts, z(inks.pt)),
                        TextColor(inks.ink),
                        Pickable::IGNORE,
                    ),
                    (
                        Text::new(about(table, lang)),
                        tf(fonts, z(inks.pt - 1.5)),
                        TextColor(inks.soft),
                        Pickable::IGNORE,
                    ),
                ],
            ))
            .id();
        let delete = delete_button(commands, fonts, lang, ui, Some(table.game.clone()), inks);
        // The row's bin is `Delete` on the row: one stop a table, not two.
        let row = commands
            .spawn((
                UiButton,
                ChatPress::Older(OlderPress::Open(table.game.clone())),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.0),
                    flex_shrink: 0.0,
                    min_height: least(),
                    padding: UiRect::axes(zpx(8.0), zpx(5.0)),
                    margin: UiRect::bottom(zpx(2.0)),
                    border_radius: BorderRadius::all(Val::Px(
                        crate::shellkit::tokens::RADIUS_CONTROL,
                    )),
                    ..default()
                },
                BackgroundColor(inks.accent.with_alpha(0.05)),
                Feel::tinting_to(inks.accent.with_alpha(0.05), inks.accent.with_alpha(0.13)),
            ))
            .add_children(&[words, delete])
            .id();
        if let Some(walks) = stops::row(at) {
            commands.entity(row).insert(walks);
        }
        kids.push(row);
    }
    kids
}

/// One row of the list of all conversations: its tab, and what was said last.
#[derive(Hash)]
pub(super) struct Talk {
    tab: head::Tab,
    last: Option<String>,
}

/// Every tab whose name carries what is searched.
pub(super) fn talks(machine: &Social, ui: &ChatUi, query: &str, lang: Lang) -> Vec<Talk> {
    let needle = query.trim().to_lowercase();
    head::tabs(machine, &ui.view, ui.at_table, lang)
        .into_iter()
        .filter(|tab| needle.is_empty() || tab.name.to_lowercase().contains(&needle))
        .map(|tab| {
            let last = machine
                .view_conv(&tab.view)
                .and_then(|conv| machine.conversation(&conv))
                .and_then(|conv| {
                    let line = conv.lines.iter().rev().find(|line| !line.hidden)?;
                    let said = machine.in_short(line.body()?, lang).text;
                    Some(format!("{} · {}", rows::clock(line.at), said))
                });
            Talk { tab, last }
        })
        .collect()
}

/// The list's rows: who it is with, what was said last and what is unread. A
/// person's has the cross that closes it.
pub(super) fn talk_rows(
    commands: &mut Commands,
    fonts: &UiFonts,
    lang: Lang,
    shown: &ChatView,
    talks: &[Talk],
    inks: &Inks,
) -> Vec<Entity> {
    let mut kids = Vec::new();
    for (at, Talk { tab, last }) in talks.iter().enumerate() {
        let (mark, accent) = head::channel(tab.view.tab(), inks);
        let face = if let Some(face) = &tab.face {
            crate::shellkit::avatar::disc(commands, fonts, face, z(24.0))
        } else {
            commands
                .spawn((
                    Text::new(mark.to_string()),
                    icon_tf(fonts, z(13.0)),
                    TextColor(accent),
                    TextLayout::justify(Justify::Center),
                    Node {
                        width: zpx(24.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id()
        };
        let one_line = || Node {
            min_width: zpx(0.0),
            overflow: Overflow::clip(),
            ..default()
        };
        let words = commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: zpx(0.0),
                    ..default()
                },
                Pickable::IGNORE,
                children![(
                    Text::new(tab.name.clone()),
                    tf_bold(fonts, z(inks.pt)),
                    TextColor(if tab.view == *shown { accent } else { inks.ink }),
                    TextLayout::no_wrap(),
                    one_line(),
                    Pickable::IGNORE,
                )],
            ))
            .id();
        if let Some(last) = last {
            let last = commands
                .spawn((
                    Text::new(last.clone()),
                    tf(fonts, z(inks.pt - 1.5)),
                    TextColor(inks.soft),
                    TextLayout::no_wrap(),
                    one_line(),
                    Pickable::IGNORE,
                ))
                .id();
            commands.entity(words).add_child(last);
        }
        let ground = inks
            .accent
            .with_alpha(if tab.view == *shown { 0.12 } else { 0.05 });
        let row = commands
            .spawn((
                UiButton,
                ChatPress::Tab(tab.view.clone()),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: zpx(8.0),
                    flex_shrink: 0.0,
                    min_height: fpx(36.0),
                    padding: UiRect::axes(zpx(8.0), zpx(4.0)),
                    margin: UiRect::bottom(zpx(2.0)),
                    border_radius: BorderRadius::all(Val::Px(
                        crate::shellkit::tokens::RADIUS_CONTROL,
                    )),
                    ..default()
                },
                BackgroundColor(ground),
                Feel::tinting_to(ground, inks.accent.with_alpha(0.16)),
            ))
            .add_children(&[face, words])
            .id();
        if let Some(handle) = &tab.face {
            crate::social::card::link(commands, row, handle, false);
        }
        if tab.unread > 0 {
            let pill = head::count_pill(commands, fonts, tab.unread, tab.urgent, inks);
            commands.entity(row).add_child(pill);
        }
        // The cross is `Delete` on the row: one stop a conversation, not two.
        if let Some(cross) = head::cross(commands, fonts, lang, &tab.view, inks) {
            commands.entity(row).add_child(cross);
        }
        if let Some(walks) = stops::row(at) {
            commands.entity(row).insert(walks);
        }
        kids.push(row);
    }
    kids
}

/// The tables the list shows for what is searched.
pub(super) fn listed(machine: &Social, query: &str, lang: Lang) -> Vec<OlderTable> {
    let needle = query.trim().to_lowercase();
    let mut tables = machine.older_tables();
    tables.retain(|t| {
        needle.is_empty()
            || people(t, lang).to_lowercase().contains(&needle)
            || about(t, lang).to_lowercase().contains(&needle)
    });
    tables
}
