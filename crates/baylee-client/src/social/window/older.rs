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
    let button = head::text_button(
        commands,
        fonts,
        "",
        ChatPress::Older(OlderPress::Delete(what)),
        inks,
    );
    if one {
        commands.entity(button).insert(super::super::hint_bundle(
            ChatPhrase::DeleteTableChat.text(lang).to_owned(),
        ));
    }
    confirm(commands, button, fonts, lang, inks, one, armed);
    button
}

/// Arming a delete changes the label in the same button. In particular
/// keyboard focus stays on that button until the second press or Escape.
pub(super) fn confirm(
    c: &mut Commands,
    button: Entity,
    fonts: &UiFonts,
    lang: Lang,
    inks: &Inks,
    one: bool,
    armed: bool,
) {
    let (label, font, colour) = if armed {
        (
            ChatPhrase::DeleteForGood.text(lang).to_string(),
            tf(fonts, z(11.5)),
            palette::DANGER,
        )
    } else if one {
        (glyph::TRASH.to_string(), icon_tf(fonts, z(11.)), inks.soft)
    } else {
        (
            ChatPhrase::DeleteTableChats.text(lang).to_string(),
            tf(fonts, z(11.5)),
            inks.ink,
        )
    };
    c.queue(move |world: &mut World| {
        if let Some(&e) = world
            .get::<Children>(button)
            .and_then(|children| children.first())
        {
            world
                .entity_mut(e)
                .insert((Text::new(label), font, TextColor(colour)));
        }
    });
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
                width: fpx(HEAD_BTN[0]),
                height: fpx(HEAD_BTN[0]),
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
fn details(machine: &Social, tables: &[OlderTable], lang: Lang) -> Vec<String> {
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
    [Some(kept), here].into_iter().flatten().collect()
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
#[derive(Clone, Hash, PartialEq, Eq)]
pub(super) enum PageKey {
    Detail(usize),
    Table(String),
    View(ChatView),
}

struct Item<'a> {
    key: PageKey,
    tab: Option<&'a head::Tab>,
    title: String,
    sub: String,
    at: usize,
    armed: bool,
    count: (u32, bool),
}

pub(super) struct Painted {
    title: (Entity, String),
    sub: (Entity, String),
    at: usize,
    delete: Option<Entity>,
    armed: bool,
    count: (u32, bool),
    badge: Option<Entity>,
}

#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub(super) fn sync(
    commands: &mut Commands,
    parent: Entity,
    rows: &mut keyed::List<PageKey, Painted>,
    fonts: &UiFonts,
    lang: Lang,
    m: &Social,
    ui: &ChatUi,
    tables: &[OlderTable],
    talks: &[Talk],
    inks: &Inks,
) {
    let mut items = Vec::new();
    if ui.older == Some(Older::List) {
        for (at, title) in details(m, tables, lang).into_iter().enumerate() {
            items.push(Item {
                key: PageKey::Detail(at),
                tab: None,
                title,
                sub: String::new(),
                at,
                armed: false,
                count: (0, false),
            });
        }
        for (at, t) in tables.iter().enumerate() {
            items.push(Item {
                key: PageKey::Table(t.game.clone()),
                tab: None,
                title: people(t, lang),
                sub: about(t, lang),
                at,
                armed: ui.older_armed.as_ref() == Some(&Some(t.game.clone())),
                count: (0, false),
            });
        }
    } else {
        for (at, Talk { tab, last }) in talks.iter().enumerate() {
            items.push(Item {
                key: PageKey::View(tab.view.clone()),
                tab: Some(tab),
                title: tab.name.clone(),
                sub: last.clone().unwrap_or_default(),
                at,
                armed: false,
                count: (tab.unread, tab.urgent),
            });
        }
    }
    keyed::sync(
        commands,
        parent,
        rows,
        items.into_iter().map(|item| (item.key.clone(), item)),
        |c, item| {
            let action = match &item.key {
                PageKey::View(view) => Some(ChatPress::Tab(view.clone())),
                PageKey::Table(game) => Some(ChatPress::Older(OlderPress::Open(game.clone()))),
                PageKey::Detail(_) => None,
            };
            let row = c
                .spawn(Node {
                    align_items: AlignItems::Center,
                    flex_shrink: 0.,
                    column_gap: zpx(8.),
                    padding: UiRect::axes(zpx(8.), zpx(5.)),
                    margin: UiRect::bottom(zpx(2.)),
                    border_radius: BorderRadius::all(zpx(8.)),
                    ..default()
                })
                .id();
            let main = action.is_some();
            if let Some(press) = action {
                let bg =
                    inks.accent
                        .with_alpha(if item.tab.is_some_and(|tab| tab.view == ui.view) {
                            0.12
                        } else {
                            0.05
                        });
                c.entity(row).insert((
                    UiButton,
                    press,
                    BackgroundColor(bg),
                    Feel::tinting_to(bg, inks.accent.with_alpha(0.16)),
                ));
                if let Some(stop) = stops::row(item.at) {
                    c.entity(row).insert(stop);
                }
            }
            if let Some(tab) = item.tab {
                let face = rail::face(c, fonts, tab, inks, 32.);
                if let Some(name) = &tab.face {
                    rows::person_link(c, row, name, false, true);
                }
                c.entity(row).add_child(face);
            }
            let title = c
                .spawn((
                    Text::new(&item.title),
                    if main {
                        tf_bold(fonts, z(inks.pt))
                    } else {
                        tf_italic(fonts, z(inks.pt - 1.))
                    },
                    TextColor(if main { inks.ink } else { inks.soft }),
                    Pickable::IGNORE,
                ))
                .id();
            let sub = c
                .spawn((
                    Text::new(&item.sub),
                    tf(fonts, z(inks.pt - 1.5)),
                    TextColor(inks.soft),
                    TextLayout::no_wrap(),
                    Pickable::IGNORE,
                ))
                .id();
            display(c, sub, !item.sub.is_empty());
            let words = c
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        min_width: px(0),
                        flex_grow: 1.,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .add_children(&[title, sub])
                .id();
            c.entity(row).add_child(words);
            let mut delete = None;
            let mut badge = None;
            if let PageKey::Table(game) = &item.key {
                let bin = delete_button(c, fonts, lang, ui, Some(game.clone()), inks);
                c.entity(row).add_child(bin);
                delete = Some(bin);
            }
            if let Some(tab) = item.tab {
                let pill = head::count_pill(c, fonts, tab.unread, tab.urgent, inks);
                display(c, pill, tab.unread > 0);
                c.entity(row).add_child(pill);
                badge = Some(pill);
                if let Some(x) = head::cross(c, fonts, lang, &tab.view, inks) {
                    c.entity(row).add_child(x);
                }
            }
            (
                row,
                Painted {
                    title: (title, item.title.clone()),
                    sub: (sub, item.sub.clone()),
                    at: item.at,
                    delete,
                    armed: item.armed,
                    count: item.count,
                    badge,
                },
            )
        },
        |c, row, old, item| {
            if old.at != item.at
                && let Some(stop) = stops::row(item.at)
            {
                c.entity(row).insert(stop);
                old.at = item.at;
            }
            if old.title.1 != item.title {
                c.entity(old.title.0).insert(Text::new(&item.title));
                old.title.1.clone_from(&item.title);
            }
            if old.sub.1 != item.sub {
                c.entity(old.sub.0).insert(Text::new(&item.sub));
                display(c, old.sub.0, !item.sub.is_empty());
                old.sub.1.clone_from(&item.sub);
            }
            if old.armed != item.armed
                && let Some(bin) = old.delete
            {
                confirm(c, bin, fonts, lang, inks, true, item.armed);
                old.armed = item.armed;
            }
            if old.count != item.count
                && let Some(badge) = old.badge
            {
                old.count = item.count;
                let (n, urgent) = item.count;
                display(c, badge, n > 0);
                c.entity(badge).insert(BackgroundColor(if urgent {
                    rows::WHISPER_INK
                } else {
                    inks.accent
                }));
                c.queue(move |world: &mut World| {
                    if let Some(&label) = world.get::<Children>(badge).and_then(|kids| kids.first())
                    {
                        world.entity_mut(label).insert(Text::new(if n > 99 {
                            String::from("99+")
                        } else {
                            n.to_string()
                        }));
                    }
                });
            }
        },
        |c, row, _| {
            c.entity(row).try_despawn();
        },
    );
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
