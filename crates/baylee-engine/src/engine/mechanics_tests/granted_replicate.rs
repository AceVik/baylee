//! "Artifact spells you cast have replicate {2}{U}" (`Modifier::GrantReplicate`,
//! CR 702.56a), said by a permanent nobody printed.

use super::*;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{Filter, Modifier, ZoneRef};
use baylee_core::mana::ManaColor;

const DRONE: u32 = 9771;
const RELIC: u32 = 9772;
const BEAR: u32 = 9773;
const CHEAP_DRONE: u32 = 9774;

static ARTIFACT_SPELLS: Filter = Filter::And(&[
    Filter::HasType(TypeSet::ARTIFACT),
    Filter::ControlledByYou,
    Filter::WasCast,
    Filter::InZone(ZoneRef::Stack),
]);
static DRONE_AB: &[AbilityDef] = &[static_ability!(
    ARTIFACT_SPELLS,
    Modifier::GrantReplicate(ManaCost::parse("{2}{U}"))
)];
static CHEAP_DRONE_AB: &[AbilityDef] = &[static_ability!(
    ARTIFACT_SPELLS,
    Modifier::GrantReplicate(ManaCost::parse("{1}"))
)];

fn board(theirs: bool, helpers: &[u32]) -> Bench {
    let cards = vec![
        card(
            DRONE,
            creature_face("Drone", "{3}", 3, 4),
            KeywordSet::EMPTY,
            DRONE_AB,
        ),
        card(
            CHEAP_DRONE,
            creature_face("Cheap Drone", "{3}", 3, 4),
            KeywordSet::EMPTY,
            CHEAP_DRONE_AB,
        ),
        card(
            RELIC,
            face("Relic", "{1}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            BEAR,
            creature_face("Bear", "{1}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let hand = &[RELIC, BEAR];
    let seats = if theirs {
        [Seat::with(&[]).holding(hand), Seat::with(helpers)]
    } else {
        [Seat::with(helpers).holding(hand), Seat::default()]
    };
    let mut engine = bench(9_771, cards, seats);
    to_main(&mut engine, me());
    engine
}

/// Casts `index` with `blue` blue mana and answers any number asked with
/// `times`; whether one was asked.
fn cast(engine: &mut Bench, index: u32, blue: u32, times: u32) -> bool {
    add_pool(engine, me(), ManaColor::Blue, blue);
    let spell = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("castable");
    let mut asked = false;
    if let Pending::ChooseNumber { .. } = engine.pending() {
        asked = true;
        engine
            .apply(me(), PlayerAction::ChooseNumber(times))
            .expect("payable that often");
    }
    settle(engine, me());
    asked
}

#[test]
fn each_payment_makes_a_token_of_the_artifact() {
    for times in 0..=2 {
        let mut engine = board(false, &[DRONE]);
        assert!(cast(&mut engine, RELIC, 7, times));
        let relics = engine
            .state()
            .battlefield_seen()
            .filter(|id| {
                engine
                    .state()
                    .object(*id)
                    .is_some_and(|o| o.characteristics().types.contains(TypeSet::ARTIFACT))
            })
            .count();
        assert_eq!(relics, 1 + times as usize);
    }
}

#[test]
fn only_your_own_artifact_spells_have_it() {
    assert!(
        !cast(&mut board(false, &[DRONE]), BEAR, 7, 0),
        "no artifact"
    );
    assert!(!cast(&mut board(true, &[DRONE]), RELIC, 7, 0), "theirs");
    assert!(
        !cast(&mut board(false, &[DRONE]), RELIC, 3, 0),
        "not payable"
    );
}

/// Two of them grant two instances; one is asked about, the cheaper one.
#[test]
fn the_cheaper_of_two_is_offered() {
    let mut engine = board(false, &[DRONE, CHEAP_DRONE]);
    assert!(cast(&mut engine, RELIC, 3, 2));
}
