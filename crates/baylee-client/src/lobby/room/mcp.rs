//! Controls for the host of a local MCP chair. Only the public instance
//! address enters the clipboard. Approval is tied to the displayed request.
pub(super) mod online;
use super::super::{Press as LobbyPress, menus, parts};
use super::{
    Kit, Lang, Live, LobbyRequest, LobbyState, Mailbox, MenuItem, Phrase, RoomPress, SeatKind,
    Weight, controls, dispatch, tokens,
};
use baylee_client_mcp::seat::Pairing;
use bevy::prelude::{Commands, DetectChangesMut, Entity, Local, Res, ResMut};
pub(in crate::lobby) use online::Online;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Press {
    Pair { seat: u8, reports: bool },
    Copy(u8),
    Approve(u8, Uuid),
    Revoke(u8),
}

fn action(press: Press) -> LobbyPress {
    LobbyPress::Room(RoomPress::Mcp(press))
}

pub(super) fn status(pair: &Pairing) -> Phrase {
    if pair.ready {
        Phrase::Ready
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
        pair_items(items, lang, seat);
    } else {
        items.push(menus::danger(
            Phrase::RoomMcpRevoke.text(lang),
            LobbyPress::Room(RoomPress::SeatKind(index, u32::from(seat), SeatKind::Ai)),
        ));
    }
}

fn pair_items(items: &mut Vec<MenuItem<'static, LobbyPress>>, lang: Lang, seat: u8) {
    for (phrase, reports) in [
        (Phrase::RoomMcpPair, false),
        (Phrase::RoomMcpPairReports, true),
    ] {
        items.push(menus::item(
            phrase.text(lang),
            action(Press::Pair { seat, reports }),
        ));
    }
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
    let row = parts::row(commands, kit, true);
    let scope = if pair.reports {
        Phrase::RoomMcpReportScope
    } else {
        Phrase::RoomMcpPlayScope
    };
    let status = parts::line(commands, kit, scope.text(lang), kit.m.small, tokens::MUTED);
    let copy = controls::button(
        commands,
        kit,
        Phrase::RoomMcpCopy.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        action(Press::Copy(seat)),
    );
    walk(commands, copy);
    commands.entity(row).add_children(&[status, copy]);
    commands.entity(card).add_child(row);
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
        commands.entity(card).add_child(approve);
    } else if !pair.approved {
        let setup = Phrase::RoomMcpSetup.fill(lang, &[&pair.id]);
        let note = parts::line(commands, kit, &setup, kit.m.small, tokens::INK);
        commands.entity(card).add_child(note);
    }
}

pub(super) fn handle(press: Press, state: &mut LobbyState, mailbox: &Mailbox) {
    let Some(offline) = state.offline.as_mut() else {
        online::handle(press, state);
        return;
    };
    match press {
        Press::Pair { seat, reports } => {
            if offline.pair_mcp(seat, reports).is_err() {
                state.lobby.tell(Phrase::RoomMcpPairFailed, &[]);
                return;
            }
        }
        Press::Copy(seat) => {
            if let Some(pair) = offline.mcp().and_then(|t| t.pairing(seat)) {
                state.clipboard_out = Some(format!("baylee-client --mcp-seat {}", pair.id));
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

/// Refresh the room on a pairing transition, including expiry of readiness
/// during a quiet wait. No disk, credential access or rules work happens here.
pub(in crate::lobby) fn sync(
    mut state: ResMut<LobbyState>,
    mailbox: Res<Mailbox>,
    mut previous: Local<Vec<(u8, Option<Uuid>, Option<Phrase>)>>,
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
    let Some(offline) = state.bypass_change_detection().offline.as_mut() else {
        return;
    };
    if offline.mcp().is_none() && offline.mcp_opening().is_none() && previous.is_empty() {
        return;
    }
    let finished = offline.poll_mcp_pairing();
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
    if finished.is_none() && *previous == current {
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
        Phrase::RoomMcpReportsTitle.text(lang),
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
            for (phrase, reports) in [
                (Phrase::RoomMcpPair, false),
                (Phrase::RoomMcpPairReports, true),
            ] {
                let button = controls::button(
                    commands,
                    kit,
                    phrase.text(lang),
                    Weight::Secondary,
                    Live::Yes,
                    None,
                    action(Press::Pair { seat, reports }),
                );
                commands.entity(row).add_child(button);
            }
        }
    }
}
