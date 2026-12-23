//! A table of more than two seats, played: what a duel cannot tell apart —
//! "each other player" from "each opponent", "that player's opponents" from
//! your own, who attacks whom.

use super::legends_kit as kit;
use super::*;

pub const P2: PlayerId = PlayerId::new(2);
pub const P3: PlayerId = PlayerId::new(3);

/// A table at player 0's first main phase and at the current rules revision:
/// each seat's battlefield and hand, a Forest library behind everybody.
#[track_caller]
pub fn table(seed: u64, seats: &[(&[CardIndex], &[CardIndex])]) -> Engine<RegistryLookup> {
    sides(seed, seats, &[])
}

/// [`table`] with the seats on sides; those that share a number are teammates.
#[track_caller]
pub fn sides(
    seed: u64,
    seats: &[(&[CardIndex], &[CardIndex])],
    sides: &[u8],
) -> Engine<RegistryLookup> {
    let mut duel =
        Duel::table(seed, forest(), seats.len()).house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        });
    for (seat, (board, hand)) in seats.iter().enumerate() {
        duel = duel.battlefield(seat, board).hand(seat, hand);
    }
    for (seat, side) in sides.iter().enumerate() {
        duel = duel.team(seat, *side);
    }
    let mut e = duel.start();
    keep_mulligans(&mut e);
    main_of(&mut e, kit::P0);
    e
}

/// Passes to the next first main phase of `seat` in which they hold priority
/// over an empty stack; one that is already there stays.
#[track_caller]
pub fn main_of(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    pass_until(e, |e| {
        e.state().turn.active == seat
            && e.state().turn.phase == Phase::FirstMain
            && stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == seat)
    });
}

/// Passes until `seat` holds priority.
#[track_caller]
pub fn priority_of(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
}

/// Declares these attackers, each at its defender, at the next question.
#[track_caller]
pub fn attack(e: &mut Engine<RegistryLookup>, attackers: &[(ObjectId, Defender)]) {
    let able = kit::attackers_offered(e);
    for (creature, _) in attackers {
        assert!(able.contains(creature), "{creature:?} is not offered");
    }
    let Pending::ChooseAttackers { player, .. } = e.pending().clone() else {
        unreachable!("attackers_offered stops there")
    };
    e.apply(
        player,
        PlayerAction::DeclareAttackers {
            attackers: attackers.to_vec(),
        },
    )
    .expect("the attack came out of the offer");
}

/// Answers the pending yes/no question, which has to be `seat`'s.
#[track_caller]
pub fn answer(e: &mut Engine<RegistryLookup>, seat: PlayerId, yes: bool) {
    let Pending::YesNo { player, .. } = e.pending() else {
        panic!("a yes/no question was expected, got {:?}", e.pending());
    };
    assert_eq!(*player, seat, "whose question it is");
    e.apply(seat, PlayerAction::YesNo(yes)).unwrap();
}

/// Every seat's life total.
pub fn lives(e: &Engine<RegistryLookup>) -> Vec<i32> {
    e.state().players.iter().map(|p| p.life).collect()
}

/// The number of cards in every seat's hand.
pub fn hands(e: &Engine<RegistryLookup>) -> Vec<usize> {
    let seats = e.state().players.iter().map(|p| p.id);
    seats.map(|seat| kit::cards_in_hand(e, seat)).collect()
}

/// The tokens `seat` controls.
pub fn tokens(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    e.state()
        .battlefield_seen()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|object| object.controller == seat && !object.is_card())
        })
        .collect()
}

/// Player 0 enchants player 1 with `curse`, and player 2 attacks player 1
/// with a Grizzly Bears in their own turn. The stack holds what triggered.
#[track_caller]
pub fn cursed_and_attacked(
    curse: CardIndex,
    mana: &[(ManaColor, u32)],
    boards: [&[CardIndex]; 3],
    p2_hand: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId) {
    use baylee_core::generated::index;
    let mut theirs = vec![index::GRIZZLY_BEARS];
    theirs.extend_from_slice(boards[2]);
    let mut e = table(
        SEED,
        &[(boards[0], &[curse]), (boards[1], &[]), (&theirs, p2_hand)],
    );
    kit::float(&mut e, kit::P0, mana);
    kit::cast_at(&mut e, kit::P0, curse, &[], &[kit::P1]);
    main_of(&mut e, P2);
    let bears = kit::obj(&e, P2, index::GRIZZLY_BEARS);
    attack(&mut e, &[(bears, Defender::Player(kit::P1))]);
    (e, bears)
}

/// Announces the way of casting the wizard asks about: "you may pay the extra
/// cost" is one of the ways.
#[track_caller]
pub fn cast_way(e: &mut Engine<RegistryLookup>, kind: baylee_engine::choice::CastModeKind) {
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("a way of casting was to be chosen, got {:?}", e.pending());
    };
    let way = options
        .iter()
        .position(|option| option.kind == kind)
        .unwrap_or_else(|| panic!("no {kind:?} in {options:?}"));
    e.apply(player, PlayerAction::ChooseMode(way))
        .expect("the way was offered");
}

/// Answers `seat`'s question for a kind of counter; returns what was offered.
#[track_caller]
pub fn counter_kind(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    kind: baylee_cards_dsl::CounterKind,
) -> Vec<baylee_cards_dsl::CounterKind> {
    let Pending::ChooseCounterKind { player, choices } = e.pending().clone() else {
        panic!("a kind of counter was to be chosen, got {:?}", e.pending());
    };
    assert_eq!(player, seat, "whose question it is");
    e.apply(seat, PlayerAction::ChooseCounterKind(kind))
        .expect("the kind was offered");
    choices
}

/// Casts this very card, from wherever it may be cast.
#[track_caller]
pub fn cast_card(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: ObjectId) {
    e.apply(seat, PlayerAction::CastSpell { card })
        .expect("the card may be cast");
}

/// Whether this very card is on the castable list of `seat`.
pub fn may_cast(e: &Engine<RegistryLookup>, seat: PlayerId, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player, legal } if *player == seat && legal.castable.contains(&card))
}
