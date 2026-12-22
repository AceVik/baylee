//! "Whenever you cast your first enchantment spell each turn": the filter
//! `FirstMatchingSpellThisTurn` read off a trigger, wherever the trigger
//! stands. The game only records the turn's spells when one of its cards
//! asks for them, so a place the card reader does not look at leaves the
//! record empty and every spell looks like the first.

use super::*;
use baylee_cards_dsl::{
    DelayedDuration, DelayedTriggerWhen, Filter, Modifier, Trigger, TriggerRemember,
    modal_triggered, mode, spell, static_ability, triggered,
};

/// The sentence printed on an enchantment.
const PRINTED: u32 = 9690;
/// The same trigger, choosing one of two modes.
const MODAL: u32 = 9691;
/// "Creatures you control have" the same trigger.
const GRANTER: u32 = 9692;
/// A sorcery: "Whenever you cast your first enchantment spell this turn".
const DELAYED: u32 = 9693;
/// A {0} enchantment.
const VEIL: u32 = 9694;
/// A {0} creature.
const CUB: u32 = 9695;

static MY_ENCHANTMENT_SPELL: Filter = Filter::And(&[Filter::ENCHANTMENT, Filter::ControlledByYou]);
static FIRST_ENCHANTMENT: Filter = Filter::And(&[
    Filter::ENCHANTMENT,
    Filter::ControlledByYou,
    Filter::FirstMatchingSpellThisTurn(&MY_ENCHANTMENT_SPELL),
]);
static PRINTED_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&FIRST_ENCHANTMENT),
    &[Effect::gain_life(1)]
)];
static MODAL_ABILITIES: &[AbilityDef] = &[modal_triggered!(
    Trigger::SpellCast(&FIRST_ENCHANTMENT),
    &[
        mode!(&[Effect::gain_life(1)]),
        mode!(&[Effect::gain_life(50)])
    ]
)];
static GRANTER_ABILITIES: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::GrantTriggered {
        trigger: Trigger::SpellCast(&FIRST_ENCHANTMENT),
        effects: &[Effect::gain_life(1)],
        target: None,
    }
)];
static DELAYED_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::RegisterDelayedTrigger {
    when: DelayedTriggerWhen::OnTrigger {
        trigger: &Trigger::SpellCast(&FIRST_ENCHANTMENT),
        watch: TriggerRemember::None,
        duration: DelayedDuration::ThisTurn,
    },
    condition: None,
    targets: None,
    remember: TriggerRemember::None,
    effects: &[Effect::gain_life(1)],
}])];

/// A game whose only card that asks for the first spell is `asker`.
fn board(asker: u32, mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let plain = |face, abilities| card(asker, face, KeywordSet::EMPTY, abilities);
    let asker = match asker {
        PRINTED => plain(
            face("Printed", "{0}", TypeSet::ENCHANTMENT),
            PRINTED_ABILITIES,
        ),
        MODAL => plain(face("Modal", "{2}", TypeSet::ENCHANTMENT), MODAL_ABILITIES),
        GRANTER => plain(creature_face("Granter", "{2}", 1, 1), GRANTER_ABILITIES),
        _ => plain(face("Delayed", "{0}", TypeSet::SORCERY), DELAYED_ABILITIES),
    };
    let mut engine = bench_now(
        3490,
        vec![
            asker,
            card(
                VEIL,
                face("Veil", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                CUB,
                creature_face("Cub", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(mine).holding(hand),
            Seat::default().holding(theirs),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Casts one `index` from `seat`'s hand and lets everything resolve; a modal
/// trigger takes its first mode. Returns my life gained by it.
fn cast(engine: &mut Bench, seat: PlayerId, index: u32) -> i32 {
    let before = life(engine, me());
    let spell = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if let Pending::ChooseCastMode { player, .. } = engine.pending().clone() {
        engine.apply(player, PlayerAction::ChooseMode(0)).unwrap();
    }
    settle(engine, seat);
    life(engine, me()) - before
}

#[test]
fn the_first_matching_spell_of_a_turn_is_heard_wherever_the_trigger_stands() {
    for (asker, mine, hand) in [
        (PRINTED, &[PRINTED][..], &[CUB, VEIL, VEIL][..]),
        (MODAL, &[MODAL][..], &[CUB, VEIL, VEIL][..]),
        (GRANTER, &[GRANTER][..], &[VEIL, VEIL][..]),
        (DELAYED, &[][..], &[DELAYED, CUB, VEIL, VEIL][..]),
    ] {
        let mut engine = board(asker, mine, hand, &[]);
        let gained: Vec<i32> = hand
            .iter()
            .map(|&index| cast(&mut engine, me(), index))
            .collect();
        let expected: Vec<i32> = match asker {
            GRANTER => vec![1, 0],
            DELAYED => vec![0, 0, 1, 0],
            _ => vec![0, 1, 0],
        };
        assert_eq!(gained, expected, "card {asker} casting {hand:?}");
    }
}

#[test]
fn a_new_turn_has_its_own_first_spell_and_another_players_is_not_mine() {
    let mut engine = board(
        PRINTED,
        &[PRINTED],
        &[VEIL, VEIL, VEIL, VEIL],
        &[VEIL, VEIL],
    );
    assert_eq!(cast(&mut engine, me(), VEIL), 1);
    assert_eq!(cast(&mut engine, me(), VEIL), 0);
    to_main(&mut engine, them());
    assert_eq!(cast(&mut engine, them(), VEIL), 0, "not my spell");
    to_main(&mut engine, me());
    assert_eq!(cast(&mut engine, me(), VEIL), 1, "a new turn");
    assert_eq!(cast(&mut engine, me(), VEIL), 0);
}

/// The first spell is the first one cast this turn, whether or not the
/// permanent was there to hear it, and its own spell counts.
#[test]
fn a_matching_spell_cast_before_the_permanent_arrived_was_the_first() {
    for hand in [&[VEIL, PRINTED, VEIL][..], &[PRINTED, VEIL][..]] {
        let mut engine = board(PRINTED, &[], hand, &[]);
        for &index in hand {
            assert_eq!(cast(&mut engine, me(), index), 0, "{hand:?}");
        }
    }
}
