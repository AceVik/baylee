//! Controls for the host of a local MCP chair. Only the public instance
//! address enters the clipboard. Approval is tied to the displayed request.
pub(super) mod online;
use super::super::{Press as LobbyPress, menus, parts};
use super::{
    Kit, Lang, Live, LobbyRequest, LobbyState, Mailbox, MenuItem, Phrase, RoomPress, SeatKind,
    Weight, controls, dispatch, tokens,
};
use baylee_client_mcp::seat::Pairing;
use bevy::prelude::{Commands, DetectChanges, DetectChangesMut, Entity, Local, Res, ResMut};
pub(in crate::lobby) use online::Online;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Press {
    Pair(u8),
    Copy(u8),
    CopyConfig(u8),
    Approve(u8, Uuid),
    Revoke(u8),
}

/// Use separate argv entries: paths containing spaces and public pairing
/// addresses never pass through a shell or get interpreted as JSON syntax.
fn configuration(bin: &str, seat: u8, id: &str) -> String {
    let name = format!("baylee-p{}", u16::from(seat) + 1);
    serde_json::json!({"mcpServers":{(name):{"command":bin,"args":["--mcp-seat",id]}}}).to_string()
}

fn clipboard(press: Press, seat: u8, id: &str) -> String {
    if matches!(press, Press::CopyConfig(_)) {
        let exe = std::env::current_exe().ok();
        let bin = exe
            .as_deref()
            .and_then(std::path::Path::to_str)
            .unwrap_or("baylee-client");
        configuration(bin, seat, id)
    } else {
        format!("baylee-client --mcp-seat {id}")
    }
}

fn action(press: Press) -> LobbyPress {
    LobbyPress::Room(RoomPress::Mcp(press))
}

#[test]
fn copy_config_contains_only_the_companion_and_public_address() {
    let bin = "C:\\Games\\Baylee Dev\\client.exe";
    let id = "quoted\"address";
    let value: serde_json::Value = serde_json::from_str(&configuration(bin, 2, id)).unwrap();
    assert_eq!(
        value,
        serde_json::json!({"mcpServers":{"baylee-p3":{
            "command":bin,"args":["--mcp-seat",id]
        }}})
    );
}

pub(super) fn status(pair: &Pairing) -> Phrase {
    if pair.ready {
        Phrase::Ready
    } else if pair.approved && pair.connected {
        Phrase::RoomMcpNotReady
    } else if pair.approved {
        Phrase::RoomMcpDisconnected
    } else if pair.pending_request.is_some() {
        Phrase::RoomMcpAwaitApproval
    } else {
        Phrase::RoomMcpNotReady
    }
}

pub(super) fn menu(
    items: &mut Vec<MenuItem<'static, LobbyPress>>,
    lang: Lang,
    seat: u8,
    kind: SeatKind,
    index: usize,
) {
    if kind == SeatKind::Ai {
        items.push(pair_item(lang, seat));
    } else {
        items.push(menus::danger(
            Phrase::RoomMcpRevoke.text(lang),
            LobbyPress::Room(RoomPress::SeatKind(index, u32::from(seat), SeatKind::Ai)),
        ));
    }
}

fn pair_item(lang: Lang, seat: u8) -> MenuItem<'static, LobbyPress> {
    menus::item(Phrase::RoomMcpPair.text(lang), action(Press::Pair(seat)))
}

pub(super) fn controls(
    commands: &mut Commands,
    card: Entity,
    kit: Kit,
    lang: Lang,
    seat: u8,
    pair: &Pairing,
    walk: &mut impl FnMut(&mut Commands, Entity),
) {
    let guide = super::panel(commands, card, kit, tokens::ACCENT);
    let row = parts::row(commands, kit, true);
    let status = parts::badge_with(
        commands,
        kit,
        '\u{f0c1}',
        status(pair).text(lang),
        tokens::ACCENT,
    );
    commands.entity(row).add_child(status);
    let copy = controls::button_with_icon(
        commands,
        kit,
        '\u{f0c5}',
        Phrase::RoomMcpCopy.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        action(Press::Copy(seat)),
    );
    walk(commands, copy);
    commands.entity(row).add_child(copy);
    let json = controls::button_with_icon(
        commands,
        kit,
        '\u{f121}',
        Phrase::RoomMcpJson.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        action(Press::CopyConfig(seat)),
    );
    walk(commands, json);
    commands.entity(row).add_child(json);
    commands.entity(guide).add_child(row);
    if let Some(request) = pair.pending_request {
        let label = Phrase::RoomMcpApprove.fill(lang, &[&request.to_string()]);
        let approve = controls::button(
            commands,
            kit,
            &label,
            Weight::Primary,
            Live::Yes,
            None,
            action(Press::Approve(seat, request)),
        );
        walk(commands, approve);
        commands.entity(guide).add_child(approve);
    } else if !pair.approved {
        let setup = Phrase::RoomMcpSetup.fill(lang, &[&pair.id]);
        let note = parts::line(commands, kit, &setup, kit.m.small, tokens::INK);
        commands.entity(guide).add_child(note);
    }
}

pub(super) fn handle(press: Press, state: &mut LobbyState, mailbox: &Mailbox) {
    let Some(offline) = state.offline.as_mut() else {
        online::handle(press, state);
        return;
    };
    match press {
        Press::Pair(seat) => {
            if offline.pair_mcp(seat).is_err() {
                state.lobby.tell(Phrase::RoomMcpPairFailed, &[]);
                return;
            }
        }
        Press::Copy(seat) | Press::CopyConfig(seat) => {
            if let Some(pair) = offline.mcp().and_then(|t| t.pairing(seat)) {
                state.clipboard_out = Some(clipboard(press, seat, &pair.id));
            }
            return;
        }
        Press::Approve(seat, request) => {
            if !offline.mcp().is_some_and(|t| t.approve(seat, request)) {
                state.lobby.tell(Phrase::RoomMcpRequestExpired, &[]);
            }
        }
        Press::Revoke(seat) => {
            if let Some(table) = offline.mcp() {
                table.revoke(seat);
            }
        }
    }
    if state.connected {
        return;
    }
    let query = state.lobby.query();
    dispatch(state, mailbox, Some(LobbyRequest::ListGames(query)));
}

type SeatStatuses = Vec<(u8, Option<Uuid>, Option<Phrase>)>;

/// Refresh the room on a pairing transition, including expiry of readiness
/// during a quiet wait. No disk, credential access or rules work happens here.
pub(in crate::lobby) fn sync(
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut previous: Local<SeatStatuses>,
) {
    if let Some(failed) = online::sync(state.bypass_change_detection()) {
        state.set_changed();
        if failed {
            state.lobby.tell(Phrase::RoomMcpOnlineFailed, &[]);
        }
        if state.offline.is_none() && !state.connected && state.lobby.table().is_some() {
            let query = state.lobby.query();
            dispatch(&mut state, &mailbox, Some(LobbyRequest::ListGames(query)));
        }
    }
    let redraw = state.is_changed();
    let Some(offline) = state.bypass_change_detection().offline.as_mut() else {
        return;
    };
    if offline.mcp().is_none() && offline.mcp_opening().is_none() && previous.is_empty() {
        return;
    }
    let finished = offline.poll_mcp_pairing();
    let edited = offline.poll_mcp_setup(redraw || finished.is_some());
    let current: Vec<_> = offline
        .mcp_seats()
        .map(|seat| {
            let pair = offline.mcp().and_then(|table| table.pairing(seat));
            (
                seat,
                pair.as_ref().and_then(|p| p.pending_request),
                pair.as_ref().map(status),
            )
        })
        .collect();
    if finished.is_none() && !edited && *previous == current {
        return;
    }
    *previous = current;
    state.set_changed();
    if finished == Some(false) {
        state.lobby.tell(Phrase::RoomMcpPairFailed, &[]);
    }
    if !state.connected
        && state
            .offline
            .as_ref()
            .is_some_and(|o| o.mcp().is_some() || finished.is_some())
    {
        let query = state.lobby.query();
        dispatch(&mut state, &mailbox, Some(LobbyRequest::ListGames(query)));
    }
}

/// While the local game is open the host can revoke a chair or pair its
/// replacement from the table's settings without leaving the duel.
pub(crate) fn live_controls(commands: &mut Commands, root: Entity, state: &LobbyState, kit: Kit) {
    let Some(offline) = state.offline.as_ref() else {
        online::live_controls(commands, root, state, kit);
        return;
    };
    let Some(table) = offline.mcp() else { return };
    let lang = state.lobby.lang();
    let mut seats = offline.mcp_seats().peekable();
    if seats.peek().is_none() {
        return;
    }
    let title = parts::line(
        commands,
        kit,
        Phrase::RoomMcpTitle.text(lang),
        kit.m.text,
        tokens::INK,
    );
    commands.entity(root).add_child(title);
    for seat in seats {
        let row = parts::row(commands, kit, true);
        commands.entity(root).add_child(row);
        let name = Phrase::RoomMcpSeat.fill(lang, &[&(seat + 1).to_string()]);
        let label = parts::line(commands, kit, &name, kit.m.text, tokens::INK);
        commands.entity(row).add_child(label);
        if let Some(pair) = table.pairing(seat) {
            let status = parts::line(
                commands,
                kit,
                status(&pair).text(lang),
                kit.m.small,
                tokens::MUTED,
            );
            let revoke = controls::button(
                commands,
                kit,
                Phrase::RoomMcpRevokeLive.text(lang),
                Weight::Danger,
                Live::Yes,
                None,
                action(Press::Revoke(seat)),
            );
            commands.entity(row).add_children(&[status, revoke]);
            controls(commands, root, kit, lang, seat, &pair, &mut |_, _| {});
        } else if offline.mcp_opening() == Some(seat) {
            let status = parts::line(
                commands,
                kit,
                Phrase::RoomMcpOpening.text(lang),
                kit.m.small,
                tokens::MUTED,
            );
            commands.entity(row).add_child(status);
        } else {
            let button = controls::button(
                commands,
                kit,
                Phrase::RoomMcpPair.text(lang),
                Weight::Secondary,
                Live::Yes,
                None,
                action(Press::Pair(seat)),
            );
            commands.entity(row).add_child(button);
        }
    }
}
