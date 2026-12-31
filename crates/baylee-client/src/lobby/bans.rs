//! The page of ban lists over the lobby (`docs/client/search.md` §"The ban
//! lists' page"): the formats, what changed in one and its cards by what is
//! said of them. `client-core`'s `lobby::bans` says the words; this asks and
//! draws.
//!
//! It is opened from the deck check and from a table's choice of list, and
//! takes their place while it stands: closing it brings them back.

use super::parts;
use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{Stop, TabOrder};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{Frame as KitFrame, tokens};
use baylee_cardtext::BansBody;
use baylee_client_core::bans::Row;
use baylee_client_core::lobby::gateway_info::web_address;
use std::sync::Arc;

/// Its Tab order (`docs/keyboard-map.md`).
pub(crate) const ORDER: TabOrder = TabOrder {
    name: "ban-lists",
    stops: &["close", "formats", "search", "source", "again", "done"],
    modal: true,
};

/// A press on it, or on what opens it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BansPress {
    /// Open it: at the deck's format in the builder, at the table's list in
    /// a room.
    Open,
    /// Show the format at this place.
    Format(usize),
    /// Open the list's own page in the browser.
    Source,
    /// Ask for the lists again.
    Again,
    Close,
}

/// The sheet the page stands in for while it is open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Under {
    Check,
    TableLists,
}

impl BansPress {
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let state = cx.state;
        match self {
            Self::Open => {
                let (format, under) = if state.lobby.screen() == &Screen::Build {
                    let format = state.lobby.builder().format().to_owned();
                    (format, state.build.check_sheet.then_some(Under::Check))
                } else {
                    let under = state.lists_sheet.then_some(Under::TableLists);
                    (table_format(state).unwrap_or_default(), under)
                };
                state.build.check_sheet = false;
                state.lists_sheet = false;
                state.bans_under = under;
                state.lobby.open_bans(&format);
                cx.scrolled.set(List::Bans, 0.0);
                ask(state, cx.mailbox);
            }
            Self::Format(at) => {
                state.lobby.choose_bans(at);
                cx.scrolled.set(List::Bans, 0.0);
            }
            Self::Source => {
                if let Some(page) = state.lobby.ban_page() {
                    super::source::open_address(&page.url, state);
                }
            }
            Self::Again => ask(state, cx.mailbox),
            Self::Close => close(state),
        }
    }
}

/// The format of the table's official list, else the one it plays.
fn table_format(state: &LobbyState) -> Option<String> {
    let here = state.lobby.awaiting()?;
    let games = state.lobby.games();
    let rules = &games.iter().find(|game| game.id == here.game_id)?.rules;
    let list = rules.list.as_ref().filter(|list| list.builtin);
    list.and_then(|list| list.name.clone())
        .or_else(|| rules.format.clone())
        .or_else(|| rules.all().formats.first().map(|one| one.format.clone()))
}

/// Closes the page and brings back the sheet it stood in for.
pub(super) fn close(state: &mut LobbyState) {
    state.lobby.close_bans();
    match state.bans_under.take() {
        Some(Under::Check) => state.build.check_sheet = true,
        Some(Under::TableLists) => state.lists_sheet = true,
        None => {}
    }
}

/// Asks for the lists. They are the same for everybody, so the question
/// carries no session.
pub(super) fn ask(state: &LobbyState, mailbox: &Mailbox) {
    if state.offline.is_some() || state.gateway.is_empty() {
        return;
    }
    let url = format!("{}/bans", state.gateway.trim_end_matches('/'));
    let request = ehttp::Request::get(url).with_timeout(Some(super::http::PROBE_TIMEOUT));
    let box_ = Arc::clone(&mailbox.0);
    let epoch = state.gateway_epoch;
    crate::transport::fetch(request, move |answer| {
        let reply = Reply::Event(LobbyEvent::Bans(read(&answer)));
        if let Ok(mut box_) = box_.lock() {
            box_.push(Reply::Remote(epoch, Box::new(reply)));
        }
    });
}

/// What an answer holds; nothing from a gateway without the route, or
/// without a word on any format.
fn read(answer: &Result<ehttp::Response, String>) -> Option<Arc<BansBody>> {
    let response = answer.as_ref().ok().filter(|response| response.ok)?;
    let body: BansBody = serde_json::from_str(response.text()?).ok()?;
    (!body.formats.is_empty()).then(|| Arc::new(body))
}

/// What the page is drawn from. The builder is redrawn over and over, and a
/// sheet drawn anew each time takes no click (`shell::ui`).
pub(super) fn drawn_from(state: &LobbyState) -> String {
    let lobby = &state.lobby;
    format!(
        "{:?}|{:?}|{}|{:?}|{}|{:?}|{}",
        lobby.bans_version(),
        lobby.ban_formats().iter().position(|(_, on)| *on),
        lobby.bans_missed(),
        lobby.buffer(Field::BanSearch),
        lobby.typing_here(),
        lobby.lang(),
        lobby.builder().pool_revision(),
    )
}

/// The page, over whatever screen it was opened from.
pub(super) fn sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    metrics: Metrics,
    scrolled: &Scrolled,
) {
    if !state.lobby.bans_open() {
        return;
    }
    let lang = state.lobby.lang();
    let formats = state.lobby.ban_formats();
    let mut body = Vec::new();
    if let Some(page) = state.lobby.ban_page() {
        body.push(format_chips(commands, kit, &formats));
        body.push(search(commands, kit, metrics, &state.lobby));
        body.push(source(commands, kit, &page.source, &page.url));
        body.push(parts::caption(commands, kit, Phrase::BansRecent.text(lang)));
        for change in &page.changes {
            let line = row(commands, kit, change, true);
            body.push(line);
        }
        if page.sections.is_empty() {
            let words = if state.lobby.field(Field::BanSearch).trim().is_empty() {
                Phrase::ListEmpty
            } else {
                Phrase::BansNoMatch
            };
            body.push(muted(commands, kit, words.text(lang)));
        }
        for section in &page.sections {
            let title = format!("{} · {}", section.title, section.cards.len());
            body.push(parts::caption(commands, kit, &title));
            let cards = cards(commands, kit, &section.cards);
            body.push(cards);
        }
    } else if state.lobby.bans_missed() {
        body.push(muted(commands, kit, Phrase::BansMissing.text(lang)));
        body.push(controls::button(
            commands,
            kit,
            Phrase::LibraryRetry.text(lang),
            Weight::Secondary,
            Live::Yes,
            None,
            (press(BansPress::Again), Stop::new(ORDER.name, "again")),
        ));
    } else {
        body.push(muted(commands, kit, Phrase::BansLoading.text(lang)));
    }
    let done = controls::button(
        commands,
        kit,
        Phrase::ShellClose.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        (press(BansPress::Close), Stop::new(ORDER.name, "done")),
    );
    let surface = surfaces::sheet_box_headed_listed(
        commands,
        kit,
        SheetWidth::Medium,
        SheetHeader::new(Phrase::BansTitle.text(lang))
            .icon('\u{f05e}')
            .close((press(BansPress::Close), Stop::new(ORDER.name, "close"))),
        &body,
        &[done],
        (
            Scrollable(List::Bans),
            ScrollPosition(Vec2::new(0.0, scrolled.get(List::Bans))),
        ),
    );
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    let scrim = surfaces::sheet(commands, surface);
    commands.entity(scrim).insert(press(BansPress::Close));
    commands.entity(root).add_child(scrim);
}

const fn press(press: BansPress) -> Press {
    Press::Shared(SharedPress::Bans(press))
}

/// The link that opens the page, for the sheets it is reached from.
pub(crate) fn link(commands: &mut Commands, kit: Kit, stop: impl Bundle) -> Entity {
    let words = Phrase::BansTitle.text(kit.language);
    crate::buildui::link(commands, kit, words, (press(BansPress::Open), stop))
}

fn muted(commands: &mut Commands, kit: Kit, text: &str) -> Entity {
    parts::line(commands, kit, text, kit.m.small, tokens::MUTED)
}

fn format_chips(commands: &mut Commands, kit: Kit, formats: &[(&str, bool)]) -> Entity {
    let chips: Vec<Entity> = formats
        .iter()
        .enumerate()
        .map(|(at, (name, on))| {
            controls::chip(
                commands,
                kit,
                name,
                *on,
                None,
                false,
                (
                    press(BansPress::Format(at)),
                    Stop::item(ORDER.name, "formats", u8::try_from(at).unwrap_or(u8::MAX)),
                ),
            )
        })
        .collect();
    let strip = parts::row(commands, kit, true);
    commands.entity(strip).add_children(&chips);
    strip
}

fn search(commands: &mut Commands, kit: Kit, metrics: Metrics, lobby: &Lobby) -> Entity {
    text_field_with(
        commands,
        kit.fonts,
        metrics,
        "",
        &FieldLook {
            buffer: lobby.buffer(Field::BanSearch),
            focused: lobby.focus() == Field::BanSearch && lobby.typing_here(),
            mask: None,
            press: Press::Shared(SharedPress::Focus(Field::BanSearch)),
            lead: Some(crate::hud::glyph::MAGNIFIER),
            hint: Some(Phrase::SearchCards.text(kit.language)),
            tail: None,
        },
        Some(FieldStops {
            field: Stop::new(ORDER.name, "search"),
            typed: Some(Field::BanSearch),
            eye: None,
        }),
    )
}

/// Where the list is from, and its page. The gateway names the address, so
/// the link reads as the place it leads to.
fn source(commands: &mut Commands, kit: Kit, said: &str, url: &str) -> Entity {
    let line = parts::row(commands, kit, true);
    let words = muted(commands, kit, said);
    commands.entity(line).add_child(words);
    if let Some(host) = host(url) {
        let link = crate::buildui::link(
            commands,
            kit,
            &host,
            (press(BansPress::Source), Stop::new(ORDER.name, "source")),
        );
        commands.entity(line).add_child(link);
    }
    line
}

/// The host of an address that may be opened.
fn host(url: &str) -> Option<String> {
    let url = web_address(url)?;
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    (!host.is_empty() && !host.contains('@')).then(|| host.to_owned())
}

/// A section's cards: two beside each other where there is room.
fn cards(commands: &mut Commands, kit: Kit, cards: &[Row]) -> Entity {
    let rows: Vec<Entity> = cards
        .iter()
        .map(|card| {
            let line = row(commands, kit, card, false);
            let share = match kit.m.frame {
                KitFrame::Phone | KitFrame::Compact => 100.0,
                KitFrame::Narrow | KitFrame::Wide | KitFrame::Vast => 48.0,
            };
            commands
                .entity(line)
                .entry::<Node>()
                .and_modify(move |mut node| node.width = percent(share));
            line
        })
        .collect();
    let block = parts::row(commands, kit, true);
    commands
        .entity(block)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.width = percent(100);
            node.align_items = AlignItems::FlexStart;
        });
    commands.entity(block).add_children(&rows);
    block
}

/// A card or a change, with what stands behind it below it, or beside it on
/// a line of its own (`beside`). It shows its card to a pointer over it.
fn row(commands: &mut Commands, kit: Kit, row: &Row, beside: bool) -> Entity {
    let line = commands
        .spawn((
            Node {
                flex_direction: if beside {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                flex_wrap: FlexWrap::Wrap,
                column_gap: kit.m.px(8.0),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ))
        .id();
    if let Some(index) = row.index {
        commands.entity(line).insert(hover_of_index(index));
    }
    let name = parts::line(commands, kit, &row.text, kit.m.text, tokens::INK);
    commands.entity(line).add_child(name);
    if !row.note.is_empty() {
        let note = muted(commands, kit, &row.note);
        commands.entity(line).add_child(note);
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_address_that_may_be_opened_is_a_link() {
        assert_eq!(
            host("https://example.com/rules?x=1").as_deref(),
            Some("example.com")
        );
        for refused in [
            "http://example.com/rules",
            "https://example.com@elsewhere.test/",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "",
        ] {
            assert_eq!(host(refused), None, "{refused}");
        }
    }

    #[test]
    fn an_older_gateway_and_a_broken_answer_have_no_lists() {
        let answer = |status: u16, body: &str| {
            Ok(ehttp::Response {
                url: String::new(),
                ok: status == 200,
                status,
                status_text: String::new(),
                headers: ehttp::Headers::new(&[]),
                bytes: body.as_bytes().to_vec(),
            })
        };
        let body = BansBody {
            formats: vec![baylee_cardtext::FormatBans::default()],
            ..BansBody::default()
        };
        let good = serde_json::to_string(&body).expect("a body");
        assert!(read(&answer(200, &good)).is_some());
        assert!(read(&answer(200, "<html>")).is_none());
        assert!(read(&answer(200, "{}")).is_none());
        assert!(read(&answer(404, &good)).is_none());
        assert!(read(&Err("refused".to_owned())).is_none());
    }
}
