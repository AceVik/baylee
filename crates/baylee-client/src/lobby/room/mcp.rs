//! Controls for the host of a local MCP chair. Only the public instance
//! address enters the clipboard. Approval is tied to the displayed request.
mod guide;
mod launch;
pub(in crate::lobby) mod online;
use super::super::{Press as LobbyPress, menus, parts};
use super::{
    Kit, Lang, Live, LobbyRequest, LobbyState, Mailbox, MenuItem, Phrase, RoomPress, SeatKind,
    Weight, controls, dispatch, tokens,
};
use baylee_client_mcp::seat::Pairing;
use bevy::prelude::{Commands, DetectChanges, DetectChangesMut, Entity, Local, Res, ResMut};
pub(in crate::lobby) use guide::Sheet;
pub(super) use guide::draw;
use launch::Format;
pub(in crate::lobby) use online::Online;
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Press {
    Pair(u8),
    Setup(u8),
    Choose(Format),
    Close,
    CopySelected,
    CopyPrompt(u8),
    Copy(u8),
    CopyConfig(u8),
    Approve(u8, Uuid),
    Revoke(u8),
}

fn action(press: Press) -> LobbyPress {
    LobbyPress::Room(RoomPress::Mcp(press))
}

pub(super) fn status(pair: &Pairing) -> Phrase {
    if let Some(api) = pair.api
        && api != baylee_client_mcp::seat::ApiStatus::Active
    {
        return api_label(api);
    }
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

fn api_label(status: baylee_client_mcp::seat::ApiStatus) -> Phrase {
    use baylee_client_mcp::seat::ApiStatus;
    match status {
        ApiStatus::Active => Phrase::Ready,
        ApiStatus::Deck => Phrase::DeckPickerNotLegalHere,
        ApiStatus::Authentication => Phrase::ApiAuthError,
        ApiStatus::Configuration => Phrase::ApiSeatInvalid,
        ApiStatus::Quota => Phrase::ApiQuotaError,
        ApiStatus::Network => Phrase::ApiNetworkError,
        ApiStatus::InvalidReply => Phrase::ApiAnswerError,
    }
}

pub(super) fn menu(
    items: &mut Vec<MenuItem<'static, LobbyPress>>,
    lang: Lang,
    seat: u8,
    kind: SeatKind,
    index: usize,
    api: bool,
) {
    if kind == SeatKind::Ai {
        items.push(pair_item(lang, seat));
        items.push(api_item(lang, seat));
    } else {
        if !api {
            items.push(menus::item(
                Phrase::McpSetupTitle.text(lang),
                action(Press::Setup(seat)),
            ));
        }
        items.push(menus::danger(
            if api {
                Phrase::RoomMcpRevokeLive
            } else {
                Phrase::RoomMcpRevoke
            }
            .text(lang),
            LobbyPress::Room(RoomPress::SeatKind(index, u32::from(seat), SeatKind::Ai)),
        ));
    }
}

fn api_item(lang: Lang, seat: u8) -> MenuItem<'static, LobbyPress> {
    menus::item(
        Phrase::ApiSeatSetup.text(lang),
        super::api::action(super::api::Press::Open(seat)),
    )
}

pub(super) fn start_api(
    state: &mut LobbyState,
    seat: u8,
    config: crate::seat_api::Config,
    key: zeroize::Zeroizing<String>,
    document: Option<String>,
) -> bool {
    let mut agent = crate::seat_api::agent(config, key);
    if let Some(deck) = document {
        agent = agent.with_deck(deck);
    }
    if let Some(offline) = state.offline.as_mut() {
        return offline.pair_agent(seat, Some(agent)).is_ok();
    }
    let Some(game) = online::current_game(state) else {
        return false;
    };
    online::reserve(state, game.id.clone(), seat, Some(agent))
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
    if let Some(api) = pair.api {
        let label = parts::line(
            commands,
            kit,
            api_label(api).text(lang),
            kit.m.small,
            tokens::INK,
        );
        commands.entity(guide).add_child(label);
        return;
    }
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
    let prompt = controls::button(
        commands,
        kit,
        Phrase::McpSetupCopyPrompt.text(lang),
        Weight::Secondary,
        Live::Yes,
        None,
        action(Press::CopyPrompt(seat)),
    );
    walk(commands, prompt);
    commands.entity(row).add_child(prompt);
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
        let setup = launch::render(Format::Stdio, seat, &pair.id)
            .unwrap_or_else(|| Phrase::McpSetupNoPath.text(lang).into());
        let note = parts::line(commands, kit, &setup, kit.m.small, tokens::INK);
        commands.entity(guide).add_child(note);
    }
}

pub(super) fn handle(
    press: Press,
    state: &mut LobbyState,
    mailbox: &Mailbox,
    scroll: &mut super::Scrolled,
) {
    if guide::handle(press, state, scroll) {
        return;
    }
    let Some(offline) = state.offline.as_mut() else {
        online::handle(press, state);
        if let Press::Pair(seat) = press
            && online::current_game(state)
                .is_some_and(|game| online::card(state, game, seat).is_some())
        {
            guide::open(state, seat, scroll);
        }
        return;
    };
    match press {
        Press::Pair(seat) => {
            if offline.pair_mcp(seat).is_err() {
                state.lobby.tell(Phrase::RoomMcpPairFailed, &[]);
                return;
            }
            guide::open(state, seat, scroll);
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
        _ => return,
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
    if let Some(update) = online::sync(state.bypass_change_detection()) {
        state.set_changed();
        if state.offline.is_none() && !state.connected && state.lobby.table().is_some() {
            let query = state.lobby.query();
            dispatch(&mut state, &mailbox, Some(LobbyRequest::ListGames(query)));
        }
        if let Err((seat, reason)) = update {
            if state
                .room_mcp_sheet
                .as_ref()
                .is_some_and(|s| s.seat == seat)
            {
                state.room_mcp_sheet = None;
            }
            state.lobby.tell_refusal(reason, &[]);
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
        let name = if table.pairing(seat).is_some_and(|p| p.api.is_some()) {
            format!("API · P{}", seat + 1)
        } else {
            Phrase::RoomMcpSeat.fill(lang, &[&(seat + 1).to_string()])
        };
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
            if pair.api.is_none() {
                controls(commands, root, kit, lang, seat, &pair, &mut |_, _| {});
            }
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
