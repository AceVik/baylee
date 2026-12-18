//! The host can leave this sheet while the companion connects. Keep only a
//! seat reference here. Re-read the public pairing on every draw and copy.
//! Approval still goes to the transport with the exact request on the button.
mod view;
pub(in crate::lobby::room) use view::draw;

use super::{Format, LobbyState, Pairing, Phrase, Press, launch, online, status};
use crate::lobby::{GameSummary, List, Scrolled, room};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Snippet {
    Command,
    Prompt,
}

pub(in crate::lobby) struct Sheet {
    pub(in crate::lobby) game: String,
    pub(in crate::lobby) seat: u8,
    session: u64,
    format: Format,
    pending: Option<Snippet>,
    receipt: Option<(Snippet, bool)>,
}

impl Sheet {
    pub(in crate::lobby) fn clipboard_result(&mut self, written: bool) {
        if let Some(kind) = self.pending.take() {
            self.receipt = Some((kind, written));
        }
    }

    fn accepts(&self, press: Press) -> bool {
        match press {
            Press::Choose(_) | Press::CopySelected | Press::Close => true,
            Press::Approve(at, _) | Press::CopyPrompt(at) => at == self.seat,
            _ => false,
        }
    }
}

pub(super) fn open(state: &mut LobbyState, seat: u8, scroll: &mut Scrolled) {
    let Some(game) = online::current_game(state) else {
        return;
    };
    if !game
        .seats
        .iter()
        .any(|chair| chair.seat == u32::from(seat) && !chair.you)
    {
        return;
    }
    let game = game.id.clone();
    room::presets::close(state);
    room::panes::close(state);
    state.menu = None;
    state.room_mcp_sheet = Some(Sheet {
        game,
        seat,
        session: state.lobby.session_serial(),
        format: Format::default(),
        pending: None,
        receipt: None,
    });
    scroll.set(List::ChairSheet, 0.);
}

fn current(state: &LobbyState, game: &GameSummary, seat: u8) -> (Phrase, Option<Pairing>) {
    if let Some(local) = &state.offline {
        if local.mcp_opening() == Some(seat) {
            return (Phrase::RoomMcpOpening, None);
        }
        let pair = local.mcp().and_then(|table| table.pairing(seat));
        return (
            pair.as_ref().map_or(Phrase::RoomMcpPairFailed, status),
            pair,
        );
    }
    online::card(state, game, seat).unwrap_or((Phrase::RoomMcpOnlineFailed, None))
}

fn prompt(lang: super::Lang, seat: u8) -> String {
    Phrase::McpSetupPrompt.fill(lang, &[&format!("baylee-p{}", u16::from(seat) + 1)])
}

/// Copy actions also work from live settings or the table assistant, where
/// the direct stdio command and JSON retain their original semantics.
fn copy(state: &mut LobbyState, seat: u8, format: Format, kind: Snippet) {
    let pair = if let Some(offline) = &state.offline {
        offline.mcp().and_then(|table| table.pairing(seat))
    } else {
        online::current_game(state).and_then(|game| online::card(state, game, seat)?.1)
    };
    let Some(pair) = pair else {
        state.lobby.tell(Phrase::RoomMcpRequestExpired, &[]);
        return;
    };
    let text = match kind {
        Snippet::Command => launch::render(format, seat, &pair.id),
        Snippet::Prompt => Some(prompt(state.lobby.lang(), seat)),
    };
    if let Some(text) = text {
        state.clipboard_out = Some(text);
        if let Some(sheet) = &mut state.room_mcp_sheet {
            sheet.pending = Some(kind);
        }
    } else {
        state.lobby.tell(Phrase::McpSetupNoPath, &[]);
    }
}

/// Returns true for presentation actions or a stale click. The remaining
/// three actions are handled by the existing local or gateway transport.
pub(super) fn handle(press: Press, state: &mut LobbyState, scroll: &mut Scrolled) -> bool {
    if let Some(sheet) = &state.room_mcp_sheet {
        if state.lobby.session_serial() != sheet.session
            || online::current_game(state).is_none_or(|game| game.id != sheet.game)
        {
            state.room_mcp_sheet = None;
            return true;
        }
        if !sheet.accepts(press) {
            return true;
        }
    }
    match press {
        Press::Setup(seat) => open(state, seat, scroll),
        Press::Close => state.room_mcp_sheet = None,
        Press::Choose(format) => {
            if let Some(sheet) = &mut state.room_mcp_sheet {
                sheet.format = format;
                sheet.receipt = None;
            }
        }
        Press::CopySelected => {
            if let Some(sheet) = &state.room_mcp_sheet {
                copy(state, sheet.seat, sheet.format, Snippet::Command);
            }
        }
        Press::CopyPrompt(seat) => copy(state, seat, Format::Stdio, Snippet::Prompt),
        Press::Copy(seat) => copy(state, seat, Format::Stdio, Snippet::Command),
        Press::CopyConfig(seat) => copy(state, seat, Format::Json, Snippet::Command),
        Press::Pair(_) | Press::Revoke(_) | Press::Approve(_, _) => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prompt_waits_for_a_verified_named_deck_before_ready() {
        for lang in crate::lobby::Lang::ALL {
            let brief = prompt(lang, 2);
            assert!(brief.contains("baylee-p3"));
            let (_, setup) = brief.split_once("setup_only=true").unwrap();
            // Some languages put the command after its arguments.
            let (fields, finish) = setup.rsplit_once("seat_setup").unwrap();
            let (before_set, _) = fields.split_once("seat_deck_set").unwrap();
            for field in ["seat_profile", "seat_setup", "deck_locked=true"] {
                assert!(before_set.contains(field), "{lang:?}: missing {field}");
            }
            for field in ["name", "document"] {
                assert!(fields.contains(field), "{lang:?}: missing {field}");
            }
            assert!(finish.contains("seat_ready"));
            assert!(finish.contains("seat_next") && finish.contains("seat_submit"));
        }
    }

    #[test]
    fn only_the_shown_seat_can_be_approved_and_copy_needs_a_receipt() {
        let mut sheet = Sheet {
            seat: 1,
            game: "example".into(),
            session: 1,
            format: Format::Codex,
            pending: Some(Snippet::Command),
            receipt: None,
        };
        let request = uuid::Uuid::now_v7();
        assert!(sheet.accepts(Press::Approve(1, request)));
        assert!(!sheet.accepts(Press::Approve(2, request)));
        assert!(!sheet.accepts(Press::Revoke(1)));
        assert!(!sheet.accepts(Press::CopyPrompt(0)));
        sheet.clipboard_result(false);
        sheet.clipboard_result(true);
        assert!(sheet.receipt == Some((Snippet::Command, false)));
        assert!(prompt(crate::lobby::Lang::De, 1).contains("baylee-p2"));
    }
}
