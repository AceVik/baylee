//! Bind named choices and chair numbers to the controls currently available.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_protocol::seating::{Occupant, Seating};
use std::fmt::Write as _;

fn house(state: &LobbyState, choice: Option<&str>) -> Option<&'static str> {
    let lang = state.lobby.lang();
    let selected = choice.unwrap_or("steady");
    let (id, _) = baylee_core::preset::AIProfile::NAMED
        .iter()
        .find(|(id, _)| {
            id.eq_ignore_ascii_case(selected)
                || crate::lobby::ai_name(lang, id).to_lowercase() == selected.to_lowercase()
        })?;
    Some(id)
}

fn seat_move(
    state: &LobbyState,
    game: &GameSummary,
    from: u8,
    to: u8,
    action: SeatAction,
) -> Option<Button> {
    if state.lobby.room_dirty() && action != SeatAction::Cancel {
        return None;
    }
    let mut layout = game.places.clone()?;
    let chairs: Vec<_> = game
        .seats
        .iter()
        .map(|seat| {
            if places::bound(state, seat) {
                Occupant::Bound
            } else if seat.open() {
                Occupant::Open
            } else if seat.kind == SeatKind::Ai {
                Occupant::House
            } else {
                Occupant::Player
            }
        })
        .collect();
    let cmd = SeatCommand {
        revision: layout.revision,
        from,
        to,
        action,
    };
    let actor = u8::try_from(game.my_seat()?).ok()?;
    layout.apply(
        Seating {
            actor,
            host: game.yours,
            chairs: &chairs,
        },
        cmd,
        &mut game.setup.seats.clone(),
    )?;
    Some(Button::Places(places::Action::Submit(cmd)))
}

pub(super) fn movement(
    state: &LobbyState,
    game: &GameSummary,
    from: u8,
    to: u8,
    op: Exchange,
) -> Option<Resolved> {
    use Exchange as E;
    let (action, label) = match op {
        E::Request => (SeatAction::Choose, Phrase::PlaceSwap),
        E::Assign => (SeatAction::Place, Phrase::PlaceMove),
        E::SwapSetup => (SeatAction::SwapSetup, Phrase::PlaceSwapSetup),
        E::Accept => (SeatAction::Accept, Phrase::PlaceAccept),
        E::Cancel => (SeatAction::Cancel, Phrase::PlaceDecline),
        E::Follow => (SeatAction::Follow, Phrase::PlaceFollow),
        E::Keep => (SeatAction::Keep, Phrase::PlaceKeep),
        E::CopyFrom => (SeatAction::CopyFrom, Phrase::PlaceCopy),
        E::CopyTo => (SeatAction::CopyTo, Phrase::PlaceCopy),
        E::CopySetup => return None,
    };
    let button = seat_move(state, game, from, to, action)?;
    let (left, right) = if op == E::CopyTo {
        (to, from)
    } else {
        (from, to)
    };
    Some(Resolved::new(
        format!(
            "P{} → P{}  ·  {}",
            left + 1,
            right + 1,
            label.text(state.lobby.lang())
        ),
        button,
    ))
}

fn model_button(
    state: &LobbyState,
    index: usize,
    seat: &GameSeat,
    op: SeatControl,
    choice: Option<&str>,
    button: impl Fn(Phrase, Button) -> Option<Resolved>,
) -> Option<Resolved> {
    use SeatControl as C;
    let lobby = &state.lobby;
    let online = !lobby.offline();
    let free = seat.open() && !places::bound(state, seat);
    match op {
        C::Model
            if online
                && (free || state.llm.planned(seat.seat).is_some())
                && matches!(state.llm.offer(), crate::tableseats::Offer::Ready) =>
        {
            let Some(name) = choice else {
                return button(
                    Phrase::RoomLanguageModel,
                    Button::OpenChair(index, seat.seat),
                );
            };
            let at = unique(
                state
                    .llm
                    .profiles()
                    .iter()
                    .map(|(key, _)| (*key).to_owned()),
                name,
            )?;
            let mut proposal = button(
                Phrase::RoomLanguageModel,
                Button::OpenAdapter(index, seat.seat, at),
            )?;
            let _ = write!(proposal.title, " · {name}");
            Some(proposal)
        }
        C::Hosted if free && online && lobby.offers_hosted() => {
            let Some(name) = choice else {
                return button(Phrase::HostedEntry, Button::HostedOpen(index, seat.seat));
            };
            let p = unique(
                lobby.hosted_profiles().iter().map(|p| p.label.clone()),
                name,
            )?;
            let profile = &lobby.hosted_profiles()[p];
            let rows = lobby.hosted_offer(crate::lobby::parts::local_offset());
            let at = rows
                .iter()
                .position(|row| row.available && row.id == profile.id)?;
            let mut proposal = button(
                Phrase::HostedEntry,
                Button::HostedOrder(index, seat.seat, at),
            )?;
            let _ = write!(proposal.title, " · {}", rows[at].words);
            Some(proposal.bind(&profile.id))
        }
        C::CancelHosted if online && seat.hosted.is_some() => button(
            Phrase::HostedTakeBack,
            Button::HostedCancel(index, seat.seat),
        ),
        _ => None,
    }
}

pub(super) fn seat_button(
    state: &LobbyState,
    game: &GameSummary,
    index: usize,
    seat: &GameSeat,
    op: SeatControl,
    choice: Option<&str>,
) -> Option<Resolved> {
    use SeatControl as C;
    let lobby = &state.lobby;
    let lang = lobby.lang();
    let place = u8::try_from(seat.seat).ok().filter(|n| *n < 8)?;
    let online = !lobby.offline();
    let free = seat.open() && !places::bound(state, seat);
    let button = |label: Phrase, button| {
        Some(Resolved::new(
            format!("P{}  ·  {}", place + 1, label.text(lang)),
            button,
        ))
    };
    match op {
        C::Lock => button(
            Phrase::PlaceLock,
            seat_move(state, game, place, place, SeatAction::Lock)?,
        ),
        C::Unlock => button(
            Phrase::PlaceUnlock,
            seat_move(state, game, place, place, SeatAction::Unlock)?,
        ),
        C::TransferHost
            if online
                && seat.taken
                && !seat.you
                && seat.kind == SeatKind::Human
                && !places::bound(state, seat) =>
        {
            let mut proposal = button(Phrase::RoomMakeHost, Button::HandOver(index, seat.seat))?;
            if let Some(player) = &seat.player {
                let _ = write!(proposal.title, " · {player}");
            }
            Some(proposal)
        }
        C::Open if online && seat.kind == SeatKind::Ai => button(
            Phrase::RoomMakeOpen,
            Button::SeatKind(index, seat.seat, SeatKind::Human),
        ),
        C::House if (free && online) || seat.kind == SeatKind::Ai => {
            let id = house(state, choice)?;
            let mut proposal = button(Phrase::RoomAi, Button::SeatAiOpen(index, seat.seat, id))?;
            let _ = write!(proposal.title, " · {}", crate::lobby::ai_name(lang, id));
            Some(proposal)
        }
        C::Position => button(Phrase::StartOpen, Button::RoomSetup(place)),
        C::Deck if can_pick_deck(game, seat, !online) => {
            let Some(name) = choice else {
                return button(Phrase::RoomPickDeck, Button::RoomDeckPicker(seat.seat));
            };
            let at = unique(lobby.decks().iter().map(|d| d.name.clone()), name)?;
            let deck = &lobby.decks()[at];
            if !deck.blocked.is_empty() {
                return None;
            }
            let mut proposal =
                button(Phrase::RoomDeckWord, Button::RoomDeck(index, seat.seat, at))?;
            let _ = write!(proposal.title, " · {}", deck.name);
            Some(proposal.bind(&deck.id))
        }
        C::Model | C::Hosted | C::CancelHosted => {
            model_button(state, index, seat, op, choice, button)
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        C::Pair | C::CopyPair | C::CopyConfig | C::Approve | C::Revoke => {
            companion(state, game, seat, place, op)
        }
        _ => None,
    }
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn companion(
    state: &LobbyState,
    game: &GameSummary,
    seat: &GameSeat,
    place: u8,
    op: SeatControl,
) -> Option<Resolved> {
    use SeatControl as C;
    use mcp::Press as M;
    let lang = state.lobby.lang();
    let pair = if let Some(local) = &state.offline {
        if place == 0 || seat.you {
            return None;
        }
        local.mcp().and_then(|t| t.pairing(place))
    } else {
        mcp::online::card(state, game, place).and_then(|(_, pair)| pair)
    };
    let (label, button) = match op {
        C::Pair
            if pair.is_none()
                && (mcp::online::can_offer(state, game, seat)
                    && mcp::online::card(state, game, place).is_none()
                    || crate::lobby::lan::alone(state) && seat.kind == SeatKind::Ai) =>
        {
            (Phrase::RoomMcpPair.text(lang).into(), M::Pair(place))
        }
        C::CopyPair if pair.as_ref().is_some_and(|p| p.api.is_none()) => {
            (Phrase::RoomMcpCopy.text(lang).into(), M::Copy(place))
        }
        C::CopyConfig if pair.as_ref().is_some_and(|p| p.api.is_none()) => {
            (Phrase::RoomMcpJson.text(lang).into(), M::CopyConfig(place))
        }
        C::Approve => {
            let id = pair.as_ref()?.pending_request?;
            (
                Phrase::RoomMcpApprove.fill(lang, &[&id.to_string()]),
                M::Approve(place, id),
            )
        }
        C::Revoke if pair.is_some() => (
            Phrase::RoomMcpOnlineStop.text(lang).into(),
            M::Revoke(place),
        ),
        _ => return None,
    };
    Some(
        Resolved::new(format!("P{}  ·  {label}", place + 1), Button::Mcp(button))
            .bind(pair.as_ref().map_or("", |p| p.id.as_str())),
    )
}
