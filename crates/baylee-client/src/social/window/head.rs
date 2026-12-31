//! The rail's channels and the head's controls.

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

/// Navigation and drawing share the order. A notice about a contact's
/// keys does not move that contact to the front of the rail.
pub(in crate::social) fn rail_order(
    machine: &Social,
    shown: &ChatView,
    in_game: bool,
) -> Vec<ChatView> {
    use baylee_client_core::social::LineKind;
    use std::cmp::Reverse;
    let mut views = machine.views(shown, in_game);
    views.sort_by_cached_key(|view| match view {
        ChatView::Fixed(tab) => (
            match tab {
                ChatTab::All => 0,
                ChatTab::Global => 1,
                ChatTab::Table => 2,
                ChatTab::Team => 3,
                _ => 4,
            },
            Reverse(0),
        ),
        ChatView::With(id) => {
            let at = machine
                .conversation(id)
                .and_then(|c| {
                    c.lines
                        .iter()
                        .rev()
                        .find(|line| {
                            matches!(
                                line.kind,
                                LineKind::Message { .. } | LineKind::Unopened { .. }
                            )
                        })
                        .or_else(|| c.lines.last())
                })
                .map_or(0, |line| line.at);
            (5, Reverse(at))
        }
    });
    views
}

/// The tabs that stand, with their names and counts.
pub(super) fn tabs(machine: &Social, shown: &ChatView, in_game: bool, lang: Lang) -> Vec<Tab> {
    rail_order(machine, shown, in_game)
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

const CROSS: f32 = 18.0;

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

pub(super) fn tool(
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
                width: zpx(if super::super::zoom::a_sheet() {
                    40.
                } else {
                    HEAD_BTN
                }),
                height: zpx(if super::super::zoom::a_sheet() {
                    40.
                } else {
                    HEAD_BTN
                }),
                align_self: AlignSelf::Center,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,

                flex_shrink: 0.0,
                border_radius: BorderRadius::all(Val::Px(crate::shellkit::tokens::RADIUS_CONTROL)),
                ..default()
            },
            BackgroundColor(bg),
            Feel::new(bg),
            super::super::hint_bundle(tip),
            children![(
                Text::new(glyph.to_string()),
                icon_tf(fonts, z(13.)),
                TextColor(if marked { inks.accent } else { inks.soft }),
                Pickable::IGNORE,
            )],
        ))
        .id()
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

/// How many are in a group, and how many of them are here.
pub(super) fn group_count(
    machine: &Social,
    id: &str,
    mut here: impl FnMut(&str, baylee_protocol::social::Shown) -> bool,
) -> (usize, usize) {
    let Some(group) = machine.contacts().group(id) else {
        return (0, 0);
    };
    let here = group.members.iter().filter(|m| {
        m.person.tag == machine.me().tag
            || machine
                .contacts()
                .friend(&m.person.tag)
                .is_some_and(|f| here(&m.person.tag, f.presence.status))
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
