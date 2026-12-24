use super::{
    Kit, Lang, Live, LobbyState, MenuItem, Pairing, Phrase, Press, Weight, action, controls, menus,
    pair_item, parts, status, tokens,
};
use crate::lobby::Press as LobbyPress;
use baylee_client_core::lobby::{GameSeat, GameSummary, McpOfferAction};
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
    /// Whether the host's own program has, or is promised, this chair.
    pub(in crate::lobby::room) fn seats(&self, game: &str, seat: u8) -> bool {
        self.chair(game, seat).is_some()
    }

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

pub(in crate::lobby) fn current_game(state: &LobbyState) -> Option<&GameSummary> {
    let ticket = state.lobby.awaiting()?;
    state
        .lobby
        .games()
        .iter()
        .find(|g| g.id == ticket.game_id && g.state == "waiting" && (g.yours || g.mine().is_some()))
}

fn available(state: &LobbyState, game: &GameSummary, chair: &GameSeat) -> bool {
    state.offline.is_none()
        && game.state == "waiting"
        && !game.host_guest
        && !state.lobby.guest()
        && state.lobby.token().is_some()
        && chair.seat < 8
        && !chair.taken
        && state.llm.planned(chair.seat).is_none()
        && !chair
            .hosted
            .as_ref()
            .is_some_and(baylee_client_core::lobby::hosted::HostedChair::standing)
}

pub(in crate::lobby::room) fn can_offer(
    state: &LobbyState,
    game: &GameSummary,
    chair: &GameSeat,
) -> bool {
    available(state, game, chair) && game.can_claim_agent(chair, false)
}

pub(in crate::lobby::room) fn can_offer_api(
    state: &LobbyState,
    game: &GameSummary,
    chair: &GameSeat,
) -> bool {
    available(state, game, chair) && game.can_claim_agent(chair, true)
}

pub(in crate::lobby::room) fn proposal(
    state: &LobbyState,
    game: &GameSummary,
    chair: &GameSeat,
) -> bool {
    available(state, game, chair)
        && game.may_reply(
            chair,
            chair
                .mcp_offer
                .map_or(McpOfferAction::OfferMcp, |offer| McpOfferAction::Dismiss {
                    id: offer.id,
                }),
        )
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
            if online.pairing().is_some_and(|pair| pair.api.is_none()) {
                items.push(menus::item(
                    Phrase::McpSetupTitle.text(lang),
                    action(Press::Setup(seat)),
                ));
            }
            items.push(menus::danger(
                if online.pairing().is_some_and(|p| p.api.is_some()) {
                    Phrase::RoomMcpRevokeLive
                } else {
                    Phrase::RoomMcpOnlineStop
                }
                .text(lang),
                action(Press::Revoke(seat)),
            ));
        }
        return true;
    }
    if can_offer(state, game, chair) {
        items.push(pair_item(lang, seat));
    }
    if can_offer_api(state, game, chair) {
        items.push(super::api_item(lang, seat));
    }
    if proposal(state, game, chair) {
        let reply = |command| LobbyPress::Room(super::RoomPress::McpOffer(seat, command));
        if let Some(offer) = chair.mcp_offer {
            let id = offer.id;
            if game.may_reply(chair, McpOfferAction::Approve { id }) {
                items.push(menus::item(
                    Phrase::PlaceAccept.text(lang),
                    reply(McpOfferAction::Approve { id }),
                ));
            }
            let label = if game.yours {
                Phrase::PlaceDecline
            } else {
                Phrase::PlaceCancel
            };
            items.push(menus::danger(
                label.text(lang),
                reply(McpOfferAction::Dismiss { id }),
            ));
        } else {
            items.push(menus::item(
                Phrase::AgentOfferMcp.text(lang),
                reply(McpOfferAction::OfferMcp),
            ));
            items.push(menus::item(
                Phrase::AgentOfferApi.text(lang),
                reply(McpOfferAction::OfferApi),
            ));
        }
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
        Press::Pair(seat) => {
            reserve(state, game, seat, None);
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
        _ => {}
    }
}

pub(super) fn reserve(
    state: &mut LobbyState,
    id: String,
    seat: u8,
    api: Option<baylee_client_mcp::seat::ApiAgent>,
) -> bool {
    let Some(room) = current_game(state).filter(|room| room.id == id) else {
        return false;
    };
    let Some(chair) = room
        .seats
        .iter()
        .find(|chair| chair.seat == u32::from(seat))
    else {
        return false;
    };
    if !available(state, room, chair) || !room.can_claim_agent(chair, api.is_some()) {
        return false;
    }
    let offer = chair.mcp_offer.map(|o| o.id);
    if state.online_mcp.chair(&id, seat).is_some() {
        return false;
    }
    let Some(host) = state.lobby.token().map(str::to_owned) else {
        return false;
    };
    let Some(path) = crate::settings::store::path("mcp-reports") else {
        state.lobby.tell(Phrase::RoomMcpPairFailed, &[]);
        return false;
    };
    let Ok(network) = OnlineSeat::spawn_with_agent(
        state.gateway.clone(),
        host,
        id.clone(),
        seat,
        path,
        api,
        offer,
    ) else {
        state.lobby.tell(Phrase::RoomMcpOnlineFailed, &[]);
        return false;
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
    true
}

pub(super) fn sync(state: &mut LobbyState) -> Option<Result<(), (u8, Phrase)>> {
    use baylee_client_mcp::seat::ReservationFailure as Failure;
    let room = state.online_mcp.room.as_mut()?;
    if room.gateway != state.gateway
        || room.session != state.lobby.session_serial()
        || state
            .lobby
            .table()
            .is_none_or(|table| table.game_id != room.id)
    {
        state.online_mcp.room = None;
        return Some(Ok(()));
    }
    let mut dirty = false;
    let mut update = Ok(());
    let waiting = state.lobby.awaiting().is_some();
    room.seats.retain(|&seat, chair| {
        let phase = chair.network.phase();
        let status = (phase, chair.network.pairing());
        if chair.shown.as_ref() != Some(&status) {
            dirty = true;
            if phase == OnlinePhase::Failed {
                let reason = match chair.network.refusal() {
                    Some(Failure::Disabled) => Phrase::AgentDisabled,
                    Some(Failure::Limited) => Phrase::AgentLimited,
                    Some(Failure::Changed) => Phrase::PlaceChanged,
                    Some(Failure::Denied) => Phrase::AgentDenied,
                    Some(Failure::Session) => Phrase::AdventureUnauthorized,
                    None if chair
                        .shown
                        .as_ref()
                        .is_none_or(|(phase, _)| *phase == OnlinePhase::Preparing) =>
                    {
                        Phrase::RoomMcpPairFailed
                    }
                    Some(Failure::Gateway) | None => Phrase::RoomMcpOnlineFailed,
                };
                update = Err((seat, reason));
            }
            chair.shown = Some(status);
        }
        phase != OnlinePhase::Failed && (phase != OnlinePhase::Retired || !waiting)
    });
    dirty.then_some(update)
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
        let name = if let Some(api) = chair.network.pairing().and_then(|p| p.api) {
            format!("API · P{} · {}", seat + 1, super::api_label(api).text(lang))
        } else {
            Phrase::RoomMcpSeat.fill(lang, &[&(seat + 1).to_string()])
        };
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
