//! Cycling given to cards in a hand (`Modifier::GrantActivatedDefinition` with an
//! ability that works there, CR 702.29a).

use super::*;
use baylee_cards_dsl::prelude::{activated, static_ability, triggered};
use baylee_cards_dsl::{Cost, CostPart, Filter, Modifier, PlayerRel, Trigger};
use baylee_core::mana::ManaCost;

const GIVER: u32 = 9961;
const PEBBLE: u32 = 9962;
const BEAR: u32 = 9963;

static CYCLING: AbilityDef = activated!(
    Cost {
        mana: ManaCost::ZERO,
        parts: &[CostPart::DiscardSelf],
    },
    &[Effect::draw(1)],
    zone = ActivationZone::Hand
);
static GIVER_AB: &[AbilityDef] = &[
    static_ability!(
        Filter::And(&[Filter::ARTIFACT, Filter::OwnedByYou]),
        Modifier::GrantActivatedDefinition(&CYCLING)
    ),
    triggered!(
        Trigger::Cycled {
            by: PlayerRel::You,
            filter: &Filter::Any,
        },
        &[Effect::gain_life(1)]
    ),
];

fn cards() -> Vec<&'static CardDef> {
    vec![
        card(
            GIVER,
            face("Giver", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            GIVER_AB,
        ),
        card(
            PEBBLE,
            face("Pebble", "{9}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            BEAR,
            creature_face("Bear", "{9}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ]
}

/// The cards the sentence names can be cycled, and neither another card, nor
/// one on the battlefield, nor one in the hand of a player it is not said of
/// has the ability.
#[test]
fn the_named_cards_in_the_hand_can_be_cycled() {
    // COMPAT(rules_revision 6): below it "when you cycle" missed it.
    for (revision, heard) in [(5, 0), (6, 1)] {
        cycle_a_pebble(revision, heard);
    }
}

fn cycle_a_pebble(revision: u16, heard: i32) {
    let mut engine = bench_at(
        revision,
        9_961,
        cards(),
        [
            Seat::with(&[GIVER, PEBBLE]).holding(&[PEBBLE, BEAR]),
            Seat::with(&[]).holding(&[PEBBLE]),
        ],
    );
    to_main(&mut engine, me());
    let (_, legal) = offer(&engine);
    let pebble = the(&engine, ZoneLocation::Hand(me()), PEBBLE);
    let offered: Vec<_> = legal.abilities.iter().map(|(card, _)| *card).collect();
    assert_eq!(offered, [pebble]);
    let slot = legal.abilities[0].1;
    let start = life(&engine, me());
    let hand = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    activate(&mut engine, me(), pebble, slot);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start + heard, "revision {revision}");
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(me())).len(),
        hand
    );
    assert_eq!(
        objects(&engine, ZoneLocation::Graveyard(me()), PEBBLE),
        [pebble]
    );
}

/// Without the permanent that gives it the ability is gone.
#[test]
fn the_ability_goes_with_its_giver() {
    let mut engine = bench(
        9_962,
        cards(),
        [Seat::with(&[GIVER]).holding(&[PEBBLE]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    assert_eq!(offer(&engine).1.abilities.len(), 1);
    let giver = the(&engine, ZoneLocation::Battlefield, GIVER);
    move_to_graveyard(&mut engine, me(), giver);
    engine.refresh_offer();
    assert!(offer(&engine).1.abilities.is_empty());
}
