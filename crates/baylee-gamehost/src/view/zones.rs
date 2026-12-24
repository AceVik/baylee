use super::SeatContext;
use super::object::{ViewBoard, public_object};
use baylee_ai::pending_player;
use baylee_core::ids::{ObjectId, PlayerId, SeatSet};
use baylee_engine::choice::Pending;
use baylee_engine::object::GameObject;
use baylee_engine::state::GameState;
use baylee_engine::zone::{Zone, ZoneLocation};
use baylee_view::{PlayerView, PublicObject};

/// A controller may inspect what the controlled player can inspect (CR 724.4).
pub(super) fn entitled_viewer(obj: &GameObject, seat: PlayerId, controlled: SeatSet) -> PlayerId {
    if obj.private_inventory() {
        return if controlled.contains(obj.owner) {
            obj.owner
        } else {
            seat
        };
    }
    if obj.zone == Zone::Exile
        && obj
            .status
            .contains(baylee_engine::object::Status::FACE_DOWN)
    {
        return if obj.may_look_at_exile(seat) {
            seat
        } else {
            controlled
                .iter()
                .find(|&player| obj.may_look_at_exile(player))
                .unwrap_or(seat)
        };
    }
    let holder = if obj.zone.is_hidden_by_default() {
        obj.owner
    } else {
        obj.controller
    };
    if controlled.contains(holder) {
        holder
    } else {
        seat
    }
}

/// Collects a public zone into view objects.
pub(super) fn zone(
    board: &ViewBoard<'_>,
    loc: ZoneLocation,
    seat: PlayerId,
    controlled: SeatSet,
) -> Vec<PublicObject> {
    let state = board.state;
    let list = state.zones.list(loc);
    // Sized first: a `filter_map` promises no length, and growing into one
    // moves every `PublicObject` already built, each several hundred bytes.
    let mut objects = Vec::with_capacity(list.len());
    objects.extend(list.iter().filter_map(|&id| {
        let object = state.object(id)?;
        if object
            .riders
            .iter()
            .any(|r| matches!(r, baylee_engine::object::Rider::MergedInto(_)))
        {
            return None;
        }
        let viewer = entitled_viewer(object, seat, controlled);
        public_object(board, id, viewer)
    }));
    objects
}

/// Collects one zone per seat, indexed by seat order.
pub(super) fn per_seat_zone(
    board: &ViewBoard<'_>,
    loc: fn(PlayerId) -> ZoneLocation,
    seat: PlayerId,
    controlled: SeatSet,
) -> Vec<Vec<PublicObject>> {
    board
        .state
        .players
        .iter()
        .map(|p| zone(board, loc(p.id), seat, controlled))
        .collect()
}

/// The floating mana of one seat, for the view.
///
/// Restricted mana is summed *per colour* rather than into one number. The
/// engine holds one `RestrictedMana` per production, so two taps of the same
/// Cavern naming white are two entries; the view is what a player reads, and
/// "two restricted white" is the reading — how it got there is not.
pub(super) fn mana_pool(state: &GameState, player: PlayerId) -> baylee_view::ManaPoolView {
    use baylee_core::mana::ManaColor;
    let pool = &state.players[player.get() as usize].mana_pool;
    let mut restricted = [0u64; 6];
    for mana in pool.restricted() {
        let slot = &mut restricted[mana.color.index()];
        *slot += u64::from(mana.amount);
    }
    let mut until_end_of_turn = [0u32; 6];
    let mut until_end_of_combat = [0u32; 6];
    for mana in pool.ridden().iter().chain(pool.restricted()) {
        if mana
            .flags
            .contains(baylee_core::mana::ManaFlags::UNTIL_END_OF_COMBAT)
        {
            let slot = &mut until_end_of_combat[mana.color.index()];
            *slot = slot.saturating_add(u32::from(mana.amount));
        } else if mana.flags.contains(baylee_core::mana::ManaFlags::NO_EMPTY) {
            let slot = &mut until_end_of_turn[mana.color.index()];
            *slot = slot.saturating_add(u32::from(mana.amount));
        }
    }
    baylee_view::ManaPoolView {
        spending: baylee_engine::casting::mana_spending(state, player),
        white: pool.available(ManaColor::White),
        blue: pool.available(ManaColor::Blue),
        black: pool.available(ManaColor::Black),
        red: pool.available(ManaColor::Red),
        green: pool.available(ManaColor::Green),
        colorless: pool.available(ManaColor::Colorless),
        restricted,
        snow: ManaColor::ALL.map(|c| pool.snow_available(c)),
        until_end_of_turn,
        until_end_of_combat,
        colorless_first: state.colorless_pays_generic_first,
    }
}

/// The objects a pending choice puts in front of the seat it is asking.
///
/// Only the choices that can name a *hidden* object are listed. Combat is
/// not: [`Pending::ChooseAttackers`] and [`Pending::ChooseBlockers`] name
/// creatures, and every creature in a declaration is on the battlefield, which
/// the view already carries in full. Neither is [`Pending::YesNo`]'s miracle
/// card — a miracle is revealed from the hand it was drawn into, and that is
/// the asking seat's own hand. A pile choice ([`Pending::ChoosePile`]) names
/// every card of every pile that lies face up: those were revealed, and the
/// pile taken is chosen by what is in it. A face-down pile names no object
/// ([`ObjectId::face_down_in_pile`]), so there is nothing here to show. A
/// commander question
/// ([`YesNoPrompt::CommanderReplace`](baylee_engine::choice::YesNoPrompt))
/// is asked of the commander's owner alone, and from rules revision 1 can
/// name it on top of their library, about to be drawn (CR 903.9b): the
/// owner is shown the card the question is about.
fn offered(pending: &Pending, rules_revision: u16) -> Vec<ObjectId> {
    match pending {
        Pending::ChooseCards { options, .. }
        | Pending::ChooseTargets { options, .. }
        | Pending::LegendChoice { options, .. } => options.clone(),
        Pending::Arrange { cards, .. } => cards.clone(),
        Pending::ChoosePile { piles, .. } => piles.concat(),
        Pending::YesNo {
            prompt: baylee_engine::choice::YesNoPrompt::ClashBottom { card },
            ..
        } => vec![*card],
        // COMPAT(rules_revision 1): below it the commander question named
        // no card the view did not already carry, and a view of a record
        // from before the revision must stay byte for byte what it was.
        Pending::YesNo {
            prompt: baylee_engine::choice::YesNoPrompt::CommanderReplace { card, .. },
            ..
        } if rules_revision >= 1 => vec![*card],
        _ => Vec::new(),
    }
}

/// Whether `seat`'s view already carries this object somewhere.
///
/// The zones a view sends in full are the public ones plus the seat's own
/// hand; a library, a sideboard and somebody else's hand are counts. An
/// object in one of those is an object the client has no other way to draw,
/// which is exactly what [`PlayerView::looking_at`] is for.
pub(super) fn shown_elsewhere(obj: &GameObject, seat: PlayerId) -> bool {
    if obj.private_inventory() {
        return obj.owner == seat;
    }
    match obj.zone {
        Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Command => true,
        Zone::Hand => match obj.zone_owner {
            Some(owner) => owner.get() == seat.get(),
            None => false,
        },
        Zone::Library | Zone::OutsideGame => false,
    }
}

/// Whether `card` lies outside the game and is `seat`'s.
pub(super) fn own_outside(card: &GameObject, seat: PlayerId) -> bool {
    card.zone == Zone::OutsideGame && card.owner == seat
}

/// Shows `seat` the card it is casting from outside the game. It is on no
/// stack before its price is paid and in no zone of the view, so without this
/// neither its name nor its price could be read while the seat chooses X or
/// pays for it. `view` already names the cast ([`PlayerView::casting`]).
pub(crate) fn show_the_cast(state: &GameState, seat: PlayerId, view: &mut PlayerView) {
    let Some(card) = view.casting else {
        return;
    };
    let mine = state.object(card).is_some_and(|it| own_outside(it, seat));
    if mine && view.looking_at.is_empty() {
        view.looking_at
            .extend(public_object(&ViewBoard::new(state), card, seat));
    }
}

/// The cards from outside the game that the seat holding priority may play, now
/// or once their mana is made. A permission offers them (The Holodeck), and no
/// zone of the view has them.
fn playable_outside<'a>(
    board: &'a ViewBoard<'_>,
    legal: &'a baylee_engine::choice::LegalActions,
) -> impl Iterator<Item = ObjectId> + 'a {
    let mut cards = [&legal.castable, &legal.payable, &legal.lands]
        .into_iter()
        .flatten()
        .copied()
        .filter(|&id| {
            let card = board.state.object(id);
            card.is_some_and(|card| card.zone == Zone::OutsideGame)
        })
        .collect::<Vec<_>>();
    cards.sort_unstable();
    cards.dedup();
    cards.into_iter()
}

/// The hidden cards this seat is being shown, if any.
///
/// The entitlement rule is one sentence and it is the whole safety argument:
/// **a choice or private inspection is visible only to its entitled seats.** A search
/// is only offered to the searcher, a scry only to the scrying player, and
/// the engine also retains inspected cards that cannot be selected. Neither
/// route is a public reveal; this function checks
/// that the question is addressed to `seat`.
///
/// It is deliberately not a memory. The list is rebuilt from the outstanding
/// choice on every view, so a card stops being visible the instant the choice
/// is answered, and there is no place for one to linger.
pub(super) fn looking_at(
    board: &ViewBoard<'_>,
    seat: PlayerId,
    pending: Option<&Pending>,
    ctx: &SeatContext,
) -> Vec<PublicObject> {
    let state = board.state;
    let Some(pending) = pending else {
        return Vec::new();
    };
    if pending_player(pending) != Some(seat) && ctx.awaiting != Some(seat) {
        return Vec::new();
    }
    if let Pending::Priority { player, legal } = pending
        && ctx.inspected_cards.is_empty()
    {
        // Only their owner looks outside the game, never who controls them
        // (CR 724.4).
        if *player != seat {
            return Vec::new();
        }
        return playable_outside(board, legal)
            .filter_map(|id| public_object(board, id, seat))
            .collect();
    }
    let shown = if ctx.inspected_cards.is_empty() {
        offered(pending, state.rules_revision)
    } else {
        ctx.inspected_cards.to_vec()
    };
    shown
        .into_iter()
        .filter(|id| {
            state.object(*id).is_some_and(|obj| {
                !shown_elsewhere(obj, seat)
                    || matches!(
                        pending,
                        Pending::ChooseCards {
                            prompt: baylee_engine::choice::ChoicePrompt::CastFaceDown { .. }
                                | baylee_engine::choice::ChoicePrompt::CommandCard,
                            ..
                        }
                    )
            })
        })
        .filter_map(|id| {
            public_object(
                board,
                id,
                entitled_viewer(state.object(id)?, seat, ctx.controlled_players),
            )
        })
        .collect()
}
