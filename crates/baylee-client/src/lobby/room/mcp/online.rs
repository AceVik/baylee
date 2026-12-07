use super::{
    Kit, Lang, Live, LobbyState, MenuItem, Pairing, Phrase, Press, Weight, action, controls, menus,
    pair_item, parts, status, tokens,
};
use crate::lobby::Press as LobbyPress;
use baylee_client_core::lobby::{GameSeat, GameSummary};
use baylee_client_mcp::seat::{OnlinePhase, OnlineSeat};
use bevy::prelude::{Commands, Entity};
use std::collections::BTreeMap;

#[derive(Default)]
pub(in crate::lobby) struct Online {
    room: Option<Room>,
}

struct Room {
    gateway: String,
    session: u64,
    id: String,
    seats: BTreeMap<u8, Chair>,
}

struct Chair {
    network: OnlineSeat,
    shown: Option<(OnlinePhase, Option<Pairing>)>,
}

impl Online {
    fn chair(&self, game: &str, seat: u8) -> Option<&OnlineSeat> {
        let room = self.room.as_ref().filter(|room| room.id == game)?;
        room.seats.get(&seat).map(|chair| &chair.network)
    }

    pub(in crate::lobby::room) fn waiting(&self, game: &str) -> bool {
        self.room.as_ref().is_some_and(|room| {
            room.id == game
                && room
                    .seats
                    .values()
                    .any(|chair| match chair.network.phase() {
                        OnlinePhase::Ready => {
                            !chair.network.pairing().is_some_and(|pair| pair.ready)
                        }
                        OnlinePhase::Preparing | OnlinePhase::Pairing | OnlinePhase::Retiring => {
                            true
                        }
                        _ => false,
                    })
        })
    }
}

pub(in crate::lobby::room) fn can_offer(
    state: &LobbyState,
    game: &GameSummary,
    chair: &GameSeat,
) -> bool {
    state.offline.is_none()
        && game.yours
        && game.state == "waiting"
        && !state.lobby.guest()
        && state.lobby.token().is_some()
        && (1..8).contains(&chair.seat)
        && !chair.taken
        && state.llm.planned(chair.seat).is_none()
        && !chair
            .hosted
            .as_ref()
            .is_some_and(|hosted| hosted.standing())
}

pub(in crate::lobby::room) fn menu(
    items: &mut Vec<MenuItem<'static, LobbyPress>>,
    state: &LobbyState,
    game: &GameSummary,
    chair: &GameSeat,
    seat: u8,
    lang: Lang,
) -> bool {
    if let Some(online) = state.online_mcp.chair(&game.id, seat) {
        if online.phase() != OnlinePhase::Retiring {
            items.push(menus::danger(
                Phrase::RoomMcpOnlineStop.text(lang),
                action(Press::Revoke(seat)),
            ));
        }
        return true;
    }
    if can_offer(state, game, chair) {
        items.push(pair_item(lang, seat));
    }
    false
}

pub(in crate::lobby::room) fn card(
    state: &LobbyState,
    game: &GameSummary,
    seat: u8,
) -> Option<(Phrase, Option<Pairing>)> {
    let online = state.online_mcp.chair(&game.id, seat)?;
    let pairing = online.pairing();
    let label = match (online.phase(), pairing.as_ref()) {
        (OnlinePhase::Preparing, _) => Phrase::RoomMcpOpening,
        (OnlinePhase::Retiring, _) => Phrase::RoomMcpOnlineRetiring,
        (OnlinePhase::Pairing, Some(pair)) if pair.ready => Phrase::RoomMcpOnlineReady,
        (_, Some(pair)) => status(pair),
        _ => Phrase::RoomMcpNotReady,
    };
    Some((label, pairing))
}

pub(super) fn handle(press: Press, state: &mut LobbyState) {
    let Some(game) = state.lobby.table().map(|table| table.game_id.clone()) else {
        return;
    };
    match press {
        Press::Pair(seat) => reserve(state, game, seat),
        Press::Copy(seat) => {
            if let Some(pairing) = state
                .online_mcp
                .chair(&game, seat)
                .and_then(OnlineSeat::pairing)
            {
                state.clipboard_out = Some(format!("baylee-client --mcp-seat {}", pairing.id));
            }
        }
        Press::Approve(seat, request) => {
            if !state
                .online_mcp
                .chair(&game, seat)
                .is_some_and(|online| online.approve(request))
            {
                state.lobby.tell(Phrase::RoomMcpRequestExpired, &[]);
            }
        }
        Press::Revoke(seat) => {
            if let Some(online) = state.online_mcp.chair(&game, seat) {
                online.retire();
            }
        }
    }
}

fn reserve(state: &mut LobbyState, id: String, seat: u8) {
    let Some(chair) = state
        .lobby
        .games()
        .iter()
        .find(|room| room.id == id)
        .and_then(|room| {
            let chair = room
                .seats
                .iter()
                .find(|chair| chair.seat == u32::from(seat))?;
            can_offer(state, room, chair).then_some(chair)
        })
    else {
        return;
    };
    if chair.deck.is_empty() || chair.off_list {
        state.lobby.tell(Phrase::RoomMcpOnlineDeck, &[]);
        return;
    }
    if state.online_mcp.chair(&id, seat).is_some() {
        return;
    }
    let Some(host) = state.lobby.token().map(str::to_owned) else {
        return;
    };
    let Some(path) = crate::settings::store::path("mcp-reports") else {
        state.lobby.tell(Phrase::RoomMcpPairFailed, &[]);
        return;
    };
    let Ok(network) = OnlineSeat::spawn(state.gateway.clone(), host, id.clone(), seat, path) else {
        state.lobby.tell(Phrase::RoomMcpOnlineFailed, &[]);
        return;
    };
    let session = state.lobby.session_serial();
    if state.online_mcp.room.as_ref().is_some_and(|room| {
        room.id != id || room.session != session || room.gateway != state.gateway
    }) {
        state.online_mcp.room = None;
    }
    let online = state.online_mcp.room.get_or_insert_with(|| Room {
        gateway: state.gateway.clone(),
        session,
        id,
        seats: BTreeMap::new(),
    });
    online.seats.insert(
        seat,
        Chair {
            network,
            shown: None,
        },
    );
}

pub(super) fn sync(state: &mut LobbyState) -> Option<bool> {
    let Some(room) = state.online_mcp.room.as_mut() else {
        return None;
    };
    if room.gateway != state.gateway
        || room.session != state.lobby.session_serial()
        || state
            .lobby
            .table()
            .is_none_or(|table| table.game_id != room.id)
    {
        state.online_mcp.room = None;
        return Some(false);
    }
    let mut dirty = false;
    let mut failed = false;
    let waiting = state.lobby.awaiting().is_some();
    room.seats.retain(|_, chair| {
        let phase = chair.network.phase();
        let status = (phase, chair.network.pairing());
        if chair.shown.as_ref() != Some(&status) {
            dirty = true;
            failed |= phase == OnlinePhase::Failed;
            chair.shown = Some(status);
        }
        phase != OnlinePhase::Failed && (phase != OnlinePhase::Retired || !waiting)
    });
    dirty.then_some(failed)
}

pub(super) fn live_controls(commands: &mut Commands, root: Entity, state: &LobbyState, kit: Kit) {
    let Some(room) = &state.online_mcp.room else {
        return;
    };
    if room.seats.is_empty() {
        return;
    }
    let lang = state.lobby.lang();
    let title = parts::line(
        commands,
        kit,
        Phrase::RoomMcpTitle.text(lang),
        kit.m.text,
        tokens::INK,
    );
    commands.entity(root).add_child(title);
    for (&seat, chair) in &room.seats {
        let row = parts::row(commands, kit, true);
        let name = Phrase::RoomMcpSeat.fill(lang, &[&(seat + 1).to_string()]);
        let label = parts::line(commands, kit, &name, kit.m.text, tokens::INK);
        commands.entity(root).add_child(row);
        commands.entity(row).add_child(label);
        match chair.network.phase() {
            OnlinePhase::Retiring | OnlinePhase::Retired | OnlinePhase::Ended => {
                let phase = match chair.network.phase() {
                    OnlinePhase::Retiring => Phrase::RoomMcpOnlineTakingOver,
                    OnlinePhase::Retired => Phrase::RoomHouseAi,
                    _ => continue,
                };
                let words =
                    parts::line(commands, kit, phase.text(lang), kit.m.small, tokens::MUTED);
                commands.entity(row).add_child(words);
            }
            _ => {
                let button = controls::button(
                    commands,
                    kit,
                    Phrase::RoomMcpRevokeLive.text(lang),
                    Weight::Danger,
                    Live::Yes,
                    None,
                    action(Press::Revoke(seat)),
                );
                commands.entity(row).add_child(button);
            }
        }
    }
}
