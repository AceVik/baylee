//! Small helpers for the card tests of the lane "zones2": a table of any size,
//! an offer taken or declined, a card in exile.
//!
//! Nothing here knows a card. Every test that uses it states the oracle
//! sentence it plays and asserts what the sentence says.

use super::legends_kit::{P0, P1, attackers_offered, float, in_own_main};
use super::*;
use baylee_core::mana::ManaPool;

/// A table at player 0's first main phase under the current rules, a board and
/// a hand for each seat and a Forest library behind each.
#[track_caller]
pub fn table_now(seed: u64, seats: &[(&[CardIndex], &[CardIndex])]) -> Engine<RegistryLookup> {
    table_at(baylee_core::preset::RULES_REVISION, seed, seats)
}

/// [`table_now`] under the rules of `rules_revision`.
#[track_caller]
pub fn table_at(
    rules_revision: u16,
    seed: u64,
    seats: &[(&[CardIndex], &[CardIndex])],
) -> Engine<RegistryLookup> {
    let mut table =
        Duel::table(seed, forest(), seats.len()).house_rules(baylee_core::preset::HouseRules {
            rules_revision,
            ..baylee_core::preset::HouseRules::default()
        });
    for (seat, (board, hand)) in seats.iter().enumerate() {
        table = table.battlefield(seat, board).hand(seat, hand);
    }
    let mut e = table.start();
    keep_mulligans(&mut e);
    pass_until(&mut e, |e| in_own_main(e, P0));
    e
}

/// Casts `card` off ten mana of every colour, which stays in the pool.
#[track_caller]
pub fn cast_rich(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> ObjectId {
    let id = in_hand(e, seat, card).expect("the card is in hand");
    float(e, seat, &ManaColor::ALL.map(|color| (color, 10)));
    cast_with_floating(e, seat, card);
    id
}

/// Passes until `done`, acknowledging each look at cards nobody picks from.
#[track_caller]
pub fn onward(e: &mut Engine<RegistryLookup>, done: impl Fn(&Engine<RegistryLookup>) -> bool) {
    let look =
        |e: &Engine<RegistryLookup>| matches!(e.pending(), Pending::ChooseCards { max: 0, .. });
    loop {
        pass_until(e, |e| done(e) || look(e));
        let Pending::ChooseCards { player, max: 0, .. } = *e.pending() else {
            return;
        };
        let objects = Vec::new();
        e.apply(player, PlayerAction::ChooseObjects { objects })
            .expect("nothing is picked");
    }
}

/// Passes to the next offer, a yes/no question or a choice of cards, and takes
/// it, with the first card there is, or declines it. Returns who was asked and
/// which cards were offered.
#[track_caller]
pub fn answer_offer(e: &mut Engine<RegistryLookup>, take: bool) -> (PlayerId, Vec<ObjectId>) {
    onward(e, |e| match e.pending() {
        Pending::YesNo { .. } => true,
        Pending::ChooseCards { max, .. } => *max > 0,
        _ => false,
    });
    let (player, options, action) = match e.pending().clone() {
        Pending::YesNo { player, .. } => (player, Vec::new(), PlayerAction::YesNo(take)),
        Pending::ChooseCards {
            player, options, ..
        } => {
            let objects = options.iter().take(usize::from(take)).copied().collect();
            (player, options, PlayerAction::ChooseObjects { objects })
        }
        _ => unreachable!(),
    };
    e.apply(player, action).expect("the answer was offered");
    (player, options)
}

/// Whether the player who holds priority is offered `card`, as a land or as a
/// spell.
pub fn playable(e: &Engine<RegistryLookup>, seat: PlayerId, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player, legal }
        if *player == seat && (legal.lands.contains(&card) || legal.castable.contains(&card)))
}

/// Attacks with creatures nobody blocks, up to the first question their
/// damage raises or the second main phase.
#[track_caller]
pub fn hit(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    charge(e, attackers);
    onward(e, |e| {
        e.state().turn.phase == Phase::SecondMain
            || matches!(e.pending(), Pending::YesNo { .. })
            || matches!(e.pending(), Pending::ChooseCards { max, .. } if *max > 0)
    });
}

/// Attacks player 1 and stops there, with what the attack triggers still to
/// come.
#[track_caller]
pub fn charge(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = attackers_offered(e);
    assert!(attackers.iter().all(|id| able.contains(id)));
    let attackers = attackers
        .iter()
        .map(|id| (*id, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .expect("the attackers came out of the offer");
}

/// Passes to the second main phase, asked nothing on the way.
#[track_caller]
pub fn second_main(e: &mut Engine<RegistryLookup>) {
    onward(e, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
}

/// Whether the card lies in exile face down.
pub fn hidden(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let object = e.state().object(id).expect("object exists");
    object.zone == Zone::Exile && object.status.contains(Status::FACE_DOWN)
}

/// The cards of a library from the bottom up.
pub fn library(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    e.state().zones.list(ZoneLocation::Library(seat)).clone()
}

/// Empties `seat`'s mana pool, then floats exactly `mana` in it.
#[track_caller]
pub fn only_mana(e: &mut Engine<RegistryLookup>, seat: PlayerId, mana: &[(ManaColor, u32)]) {
    let state = e.dev_state_mut(seat).expect("the harness may set up");
    state.players[usize::from(seat.get())].mana_pool = ManaPool::default();
    float(e, seat, mana);
}
