//! The tables sat at before, on the Table tab: a list by table (when, who
//! else sat there, which format), one table's chat to read, and the way to
//! delete one or all of them from this device.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use baylee_client_core::social::OlderTable;

/// What the Table tab shows instead of the current table.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Older {
    /// The list.
    List,
    /// The chat of this table, by its game.
    Table(String),
}

/// A press on the list or the bar over it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OlderPress {
    /// Shows the list.
    List,
    /// Back to the current table.
    Back,
    /// Reads one table's chat.
    Open(String),
    /// Deletes one table's chat, or every one: the first press asks.
    Delete(Option<String>),
}

/// The older tables' view, when the Table tab shows it: what was opened,
/// and the list by itself while the player sits at no table.
pub(crate) fn older_view(machine: &Social, ui: &ChatUi) -> Option<Older> {
    if ui.tab != ChatTab::Table {
        return None;
    }
    let seated = machine.table().is_some_and(|t| t.table_conv().is_some());
    ui.older
        .clone()
        .or_else(|| (!seated).then_some(Older::List))
}

/// Carries out a press.
pub(super) fn press(host: &mut SocialHost, ui: &mut ChatUi, press: OlderPress) {
    let armed = ui.older_armed.take();
    match press {
        OlderPress::List => ui.older = Some(Older::List),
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
    ui.follow = !matches!(ui.older, Some(Older::List));
}

/// When a table was, as the player's own clock has it: `22. December · 20:14`.
fn when(at: u64, lang: Lang) -> String {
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

/// Who else sat there, without their tags.
fn people(table: &OlderTable, lang: Lang) -> String {
    if table.people.is_empty() {
        return ChatPhrase::TableWithNobody.text(lang).to_owned();
    }
    let names: Vec<&str> = table
        .people
        .iter()
        .map(|handle| handle.split('#').next().unwrap_or(handle))
        .collect();
    names.join(", ")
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
    let seated = machine.table().is_some_and(|t| t.table_conv().is_some());
    let (back, title, delete) = match view {
        Older::List => (
            seated.then_some((OlderPress::Back, ChatPhrase::BackToTable)),
            ChatPhrase::OlderTables.text(lang).to_owned(),
            None,
        ),
        Older::Table(game) => (
            Some((OlderPress::List, ChatPhrase::OlderTables)),
            machine
                .older_tables()
                .iter()
                .find(|t| &t.game == game)
                .map_or_else(String::new, |t| {
                    format!("{} · {}", people(t, lang), about(t, lang))
                }),
            Some(Some(game.clone())),
        ),
    };
    let delete =
        delete.or_else(|| (*view == Older::List && machine.has_older_tables()).then_some(None));
    let mut kids = Vec::new();
    if let Some((press, tip)) = back {
        kids.push(icon_button(
            commands,
            fonts,
            glyph::ARROW_LEFT,
            ChatPress::Older(press),
            tip.text(lang),
            inks.ink,
        ));
    }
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
        kids.push(delete_button(commands, fonts, lang, ui, what, inks));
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
                width: zpx(HEAD_BTN),
                height: zpx(HEAD_BTN),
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
    for table in tables {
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
        kids.push(
            commands
                .spawn((
                    UiButton,
                    ChatPress::Older(OlderPress::Open(table.game.clone())),
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: zpx(8.0),
                        flex_shrink: 0.0,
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
                .id(),
        );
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
