//! What an administrator who follows a game unseen is shown beside the public
//! table (`docs/protocol/watching.md` §"What the administrator sees").
//!
//! It is read off the state and handed to nobody but
//! [`Session::administrator_envelope`](crate::session::Session::administrator_envelope).
//! It asks no viewer's rights, so it must never become a part of
//! [`player_view`](super::player_view) or
//! [`spectator_view`](super::spectator_view).

use super::{SPECTATOR, is_commander, may_know_card, split_whole};
use baylee_core::ids::ObjectId;
use baylee_engine::object::{Characteristics, GameObject, Status};
use baylee_engine::state::GameState;
use baylee_engine::zone::ZoneLocation;
use baylee_view::{AdministratorView, AskedSeat, CardIdentity, HiddenCard, HiddenSeat};

/// Everything the public table leaves out.
#[must_use]
pub(crate) fn administrator_view(
    state: &GameState,
    seq: u64,
    asked: Vec<AskedSeat>,
) -> AdministratorView {
    let pile = |at: ZoneLocation| -> Vec<HiddenCard> {
        state
            .zones
            .list(at)
            .iter()
            .filter_map(|&id| hidden_card(state, id))
            .collect()
    };
    let seats: Vec<HiddenSeat> = state
        .players
        .iter()
        .map(|player| HiddenSeat {
            player: player.id,
            role: state.own_role(player.id),
            hand: pile(ZoneLocation::Hand(player.id)),
            library: {
                // The engine draws from the end of its list.
                let mut library = pile(ZoneLocation::Library(player.id));
                library.reverse();
                library
            },
            sideboard: pile(ZoneLocation::OutsideGame(player.id)),
        })
        .collect();
    let exiles = state
        .players
        .iter()
        .map(|player| ZoneLocation::Exile(player.id));
    let face_down = [ZoneLocation::Battlefield, ZoneLocation::Stack]
        .into_iter()
        .chain(exiles)
        .flat_map(|at| state.zones.list(at).iter())
        .filter(|&&id| {
            state
                .object(id)
                .is_some_and(|obj| !may_know_card(obj, SPECTATOR) && !obj.is_merged_component())
        })
        .filter_map(|&id| hidden_card(state, id))
        .collect();
    AdministratorView {
        seq,
        seats,
        face_down,
        asked,
    }
}

/// What `obj` is on its other side, where it lies face down, and what it is
/// anywhere else. The blank it is played as stands in its place meanwhile
/// (CR 708.2, 406.3a).
fn true_side(obj: &GameObject) -> &Characteristics {
    match &obj.original_base {
        Some(card) if obj.status.contains(Status::FACE_DOWN) => card,
        _ => obj.characteristics(),
    }
}

fn hidden_card(state: &GameState, id: ObjectId) -> Option<HiddenCard> {
    let obj = state.object(id)?;
    let side = true_side(obj);
    Some(HiddenCard {
        id,
        card: obj.card.map(|card| CardIdentity {
            index: card.index,
            print: card.print,
            face: obj.face_index,
        }),
        token: obj.active_token().map(baylee_cards::tokens::token_id),
        name: split_whole(state, obj, side.name)
            .map_or_else(|| state.names.shared(side.name).into(), Into::into),
        mana_value: side.mana_value(),
        colors: side.colors,
        types: side.types,
        commander: is_commander(state, id),
    })
}
