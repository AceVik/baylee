//! The chair's sheet (`docs/llm-seat.md` §"A language model at your
//! table"): a form of four selects (adapter, model, effort, deck) over a
//! draft, with the adapter's access beside it and what this machine has at
//! its foot.
//!
//! Nothing here starts or stops a bridge. Every select changes the sheet's
//! draft (`tableseats::ChairDraft`); only *Seat* makes it the chair's plan.
//! An adapter is set up where it is chosen: one added from the list of
//! ready-made ones is written to the settings file at once, an agent CLI
//! found on this machine with its program, an API with the key box of its
//! address right in the sheet. The way to Settings is not needed for any
//! of it.

mod access;
mod found;
mod rows;

use super::form::{self, Tone};
#[allow(clippy::wildcard_imports)] // the room's UI vocabulary
use super::*;
use crate::tableseats::{ChairDraft, ChairPress, CliLook, DraftDeck, Listing, Preset};
use baylee_client_core::llmseat::keys::{KeyEntry, KeyState};
use baylee_client_core::llmseat::seating::{DECKS, protocol_label};
use baylee_client_core::llmseat::{CliTool, Profile, Provider};

/// Font Awesome's terminal: an agent CLI.
const TERMINAL: char = '\u{f120}';
/// Font Awesome's cloud: an API elsewhere.
const CLOUD: char = '\u{f0c2}';
/// Font Awesome's server: a server on this machine.
const SERVER: char = '\u{f233}';
/// Font Awesome's key.
const KEY: char = '\u{f084}';
/// Font Awesome's gauge: how hard a model thinks.
const GAUGE: char = '\u{f625}';
/// Font Awesome's bookmark: kept as the adapter's own.
const BOOKMARK: char = '\u{f02e}';

/// The label of the agent CLI `tool`, as its ready-made adapter is called.
fn tool_label(tool: CliTool) -> &'static str {
    Preset::ALL
        .into_iter()
        .find(|preset| preset.tool() == Some(tool))
        .map_or(tool.name(), Preset::label)
}

/// What kind of adapter `profile` is, for its glyph and the word after its
/// name: the agent CLI it plays through, else its wire protocol.
fn kind_of(profile: &Profile, local: bool) -> (char, &'static str) {
    match baylee_client_core::llmseat::chair::tool_of(profile) {
        Some(tool) => (TERMINAL, tool_label(tool)),
        None if local => (SERVER, protocol_label(profile.provider)),
        None => (CLOUD, protocol_label(profile.provider)),
    }
}

/// Whether `profile` plays through a server on this machine, by its
/// address alone (`models::listing_url`'s test, without the environment's
/// address: a caption, not a decision).
fn on_this_machine(profile: &Profile) -> bool {
    profile.provider != Provider::Cli
        && baylee_client_core::llmseat::models::Endpoint::new(
            profile.provider,
            profile.base_url.as_deref(),
        )
        .on_this_machine()
}

/// The end of a path, when the whole of it is longer than a line under a
/// control holds: its last folders and the program, behind an ellipsis.
fn path_end(path: &str) -> String {
    /// What a small line beside the captions' column holds of a path.
    const HOLDS: usize = 52;
    let count = path.chars().count();
    if count <= HOLDS {
        return path.to_string();
    }
    let tail: String = path.chars().skip(count - (HOLDS - 1)).collect();
    // From a separator on, so no folder's name stands cut in half.
    let from = tail
        .char_indices()
        .find(|(_, c)| matches!(c, '/' | '\\'))
        .map_or(0, |(at, _)| at);
    format!("\u{2026}{}", &tail[from..])
}

/// The open select of the sheet: its menu's anchor, rows and lit row.
struct Hung {
    anchor: Entity,
    rows: Vec<(String, Press)>,
    lit: Option<Press>,
}

/// What every row of the sheet is drawn from.
#[derive(Clone, Copy)]
struct Drawn<'a> {
    state: &'a LobbyState,
    kit: Kit<'a>,
    /// The room's place in the lobby's list.
    index: usize,
}

impl Drawn<'_> {
    /// A press in this room's chair sheet.
    fn press(self, press: ChairPress) -> Press {
        Press::Room(RoomPress::Chair(self.index, press))
    }

    /// Whether `menu` hangs open.
    fn is_open(self, menu: ShellMenu) -> bool {
        self.state.menu == Some(menu)
    }
}

/// The press that opens `menu`.
fn opens(menu: ShellMenu) -> Press {
    Press::Shared(SharedPress::OpenMenu(menu))
}

/// The chair's sheet over the room: the draft of [`crate::tableseats`], as
/// a form, read top to bottom. `index` is the room's place in the lobby's
/// list.
pub(super) fn sheet(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    m: Metrics,
    kit: Kit,
    scroll: &Scrolled,
    index: usize,
) {
    let lang = state.lobby.lang();
    let llm = &state.llm;
    let Some(draft) = llm.draft() else {
        return;
    };
    let chair = draft.chair;
    let Some(game) = state.lobby.games().get(index) else {
        return;
    };
    let ctx = Drawn { state, kit, index };
    let planned = llm.planned(chair);
    let mut hung: Option<Hung> = None;
    let mut body = Vec::new();

    // With no adapter at all, what to do first.
    if llm.profiles().is_empty() {
        let words = llm.file_refused().map_or_else(
            || Phrase::ChairEmpty.text(lang).to_string(),
            |why| Phrase::ChairFileRefused.fill(lang, &[why]),
        );
        let tone = if llm.file_refused().is_some() {
            Tone::Bad
        } else {
            Tone::Plain
        };
        body.push(form::status(commands, kit, tone, &words));
    }
    body.push(rows::adapter(commands, ctx, &mut hung));
    // The program found, the key kept, the server answering.
    let access = access::access(commands, state, m, kit, index);
    body.push(form::row(
        commands,
        kit,
        Phrase::ChairAccess.text(lang),
        &access,
    ));
    body.push(rows::model(commands, ctx, &mut hung));
    body.push(rows::effort(commands, ctx, draft, &mut hung));
    body.push(rows::deck(commands, ctx, draft, game, &mut hung));
    body.push(found::found(commands, state, kit, index));

    // What the last press came to, or what the chair's bridge says.
    let (tone, note) = llm.draft_said().map_or_else(
        || {
            (
                Tone::Plain,
                planned.and_then(|_| llm.said(chair)).unwrap_or_default(),
            )
        },
        |said| (Tone::Bad, said.to_string()),
    );
    body.push(form::status(
        commands,
        kit,
        if note.is_empty() { Tone::Plain } else { tone },
        &note,
    ));
    let footer = rows::foot(commands, ctx, draft);

    let title = Phrase::RoomChairTitle.fill(lang, &[&(chair + 1).to_string()]);
    let about = if planned.is_some() {
        Phrase::ChairAboutSeated.text(lang)
    } else {
        Phrase::ChairAbout.text(lang)
    };
    let surface = surfaces::sheet_box_headed(
        commands,
        kit,
        surfaces::SheetWidth::Medium,
        surfaces::SheetHeader::new(&title)
            .icon(crate::hud::glyph::AI_MODEL)
            .subtitle(about)
            .close(Press::Room(RoomPress::CloseChair)),
        &body,
        &footer,
        (
            Scrollable(List::ChairSheet),
            ScrollPosition(Vec2::new(0.0, scroll.get(List::ChairSheet))),
        ),
    );
    let scrim = surfaces::sheet(commands, surface);
    commands
        .entity(scrim)
        .insert(Press::Room(RoomPress::CloseChair));
    commands
        .entity(surface)
        .insert(Press::Shared(SharedPress::PickerNothing));
    commands.entity(root).add_child(scrim);

    // The open select's menu, over the sheet.
    if let Some(Hung { anchor, rows, lit }) = hung {
        let items: Vec<_> = rows
            .iter()
            .map(|(text, press)| super::menus::item(text, *press))
            .collect();
        super::menus::draw_select(commands, root, kit, anchor, items, scroll);
        if let Some(lit) = lit {
            super::menus::selected(commands, lit);
        }
    }
}

/// Does what a press in the chair's sheet asks. Seat and Remove close it;
/// the key box is the seat desk's; the rest changes the draft alone.
pub(super) fn press(state: &mut LobbyState, mailbox: &Mailbox, index: usize, press: ChairPress) {
    let Some(chair) = state.llm.draft().map(|draft| draft.chair) else {
        return;
    };
    let room = state.lobby.games().get(index).filter(|g| g.yours).map(|g| {
        let phase = if g.state == "waiting" {
            crate::tableseats::Phase::Waiting
        } else {
            crate::tableseats::Phase::Playing
        };
        let house = g
            .seats
            .iter()
            .any(|s| s.seat == chair && s.kind == SeatKind::Ai);
        (g.id.clone(), phase, house)
    });
    match press {
        ChairPress::Seat => {
            let Some((game, phase, house)) = room else {
                return;
            };
            let Some(seated) = state.llm.seat_draft(phase, "steady") else {
                return;
            };
            state.close_chair();
            // The house's chair is the gateway's: open it, and the bridge
            // takes it once the room lists it open.
            if seated.open_it && house {
                let request = state
                    .lobby
                    .set_seat(&game, chair, Some(SeatKind::Human), None);
                dispatch(state, mailbox, request);
            }
            if let Some(deck) = seated.account_deck {
                let request = deck_request(state, index, chair, deck);
                dispatch(state, mailbox, request);
            }
        }
        ChairPress::Remove => {
            if let Some((_, phase, _)) = room {
                state
                    .llm
                    .press(chair, crate::tableseats::LlmPress::Remove, phase, "steady");
            }
            state.close_chair();
        }
        ChairPress::KeyFocus | ChairPress::KeyKeep | ChairPress::KeyForget => {
            let Some(entry) = state.llm.draft_key_entry() else {
                return;
            };
            match press {
                ChairPress::KeyFocus => state.seat.focus_key(&entry),
                ChairPress::KeyKeep => state.seat.submit_key(),
                _ => state.seat.forget_key(&entry),
            }
        }
        other => state.llm.draft_press(other),
    }
}

#[cfg(test)]
mod tests {
    use super::path_end;

    /// A path a line holds is said whole; a longer one keeps its end, from
    /// a separator on, so the program's name is never what is cut.
    #[test]
    fn a_long_path_keeps_its_end_from_a_separator_on() {
        let short = "/usr/local/bin/claude";
        assert_eq!(path_end(short), short);

        let long = "/Users/somebody/Library/Application Support/tools/node/versions/22/bin/claude";
        let said = path_end(long);
        assert!(said.starts_with("\u{2026}/"), "{said}");
        assert!(said.ends_with("/bin/claude"), "{said}");
        assert!(said.chars().count() <= 52, "{said}");
        assert!(
            long.ends_with(&said["\u{2026}".len()..]),
            "only cut: {said}"
        );
    }

    /// Letters of more than one byte are counted as letters, on Windows'
    /// separators too: no cut falls inside one.
    #[test]
    fn a_path_of_wide_letters_is_cut_between_letters() {
        let long =
            r"C:\Users\Jörg Müßig\AppData\Roaming\npm\größere\Werkzeuge\für\Modelle\claude.cmd";
        let said = path_end(long);
        assert!(said.starts_with("\u{2026}\\"), "{said}");
        assert!(said.ends_with(r"\claude.cmd"), "{said}");
        assert!(said.chars().count() <= 52, "{said}");
    }

    /// One name longer than the line, with no separator in reach, is cut
    /// from its front rather than dropped.
    #[test]
    fn a_name_longer_than_the_line_is_cut_from_its_front() {
        let long = "a".repeat(80);
        let said = path_end(&long);
        assert_eq!(said.chars().count(), 52);
        assert!(said.starts_with('\u{2026}'));
    }
}
