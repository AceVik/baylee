//! "If it's the first time that creature has become tapped this turn"
//! (`Trigger::BecomesTappedFirstTimeEachTurn`).

use super::*;
use baylee_cards_dsl::Modifier;
use baylee_cards_dsl::prelude::static_ability;

const HAND: u32 = 99_770;

const MY_CREATURE: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::You)]);
const TAP_ALL: AbilityDef = free(
    &[Effect::TapAll {
        filter: &Filter::CREATURE,
    }],
    None,
);
const UNTAP_ALL: AbilityDef = free(
    &[Effect::UntapAll {
        filter: &Filter::CREATURE,
    }],
    None,
);
const BLINK: AbilityDef = free(
    &[Effect::Blink {
        target: TargetSpec::Object(&MY_CREATURE),
        owner_control: true,
    }],
    Some(TargetReq::one(TargetSpec::Object(&MY_CREATURE))),
);
static WATCHER: &[AbilityDef] = &[
    TAP_ALL,
    UNTAP_ALL,
    BLINK,
    triggered!(
        Trigger::BecomesTappedFirstTimeEachTurn(&MY_CREATURE),
        &[Effect::gain_life(1)]
    ),
];
/// The same as an ability of each creature.
static GRANTER: &[AbilityDef] = &[
    TAP_ALL,
    UNTAP_ALL,
    BLINK,
    static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::GrantTriggered {
            trigger: Trigger::BecomesTappedFirstTimeEachTurn(&Filter::This),
            effects: &[Effect::gain_life(1)],
            target: None,
        }
    ),
];

fn table(abilities: &'static [AbilityDef]) -> (Bench, ObjectId) {
    let hand = card(
        HAND,
        creature_face("Hand", "{1}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench(
        7500,
        vec![permanent("{0}", abilities), hand],
        [Seat::with(&[SPELL, HAND, HAND]), Seat::with(&[HAND])],
    );
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    (engine, source)
}

/// Two creatures tapped at once are two first times; tapped again they are
/// none; one that left and came back is another creature (CR 400.7); and a
/// new turn begins anew, whoever's it is.
#[test]
fn each_creature_has_one_first_time_a_turn() {
    for abilities in [WATCHER, GRANTER] {
        let (mut engine, source) = table(abilities);
        let act = |engine: &mut Bench, index| {
            activate(engine, me(), source, index);
            settle(engine, me());
            life(engine, me())
        };
        assert_eq!(act(&mut engine, 0), 22, "both for the first time");
        assert_eq!(act(&mut engine, 0), 22, "tapped permanents stay tapped");
        assert_eq!(act(&mut engine, 1), 22);
        assert_eq!(act(&mut engine, 0), 22, "the second time this turn");
        let hand = objects(&engine, ZoneLocation::Battlefield, HAND)
            .into_iter()
            .find(|id| {
                engine
                    .state()
                    .object(*id)
                    .is_some_and(|o| o.controller == me())
            })
            .expect("a creature of mine");
        activate(&mut engine, me(), source, 2);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![hand],
                    players: vec![],
                },
            )
            .expect("a creature of mine");
        settle(&mut engine, me());
        assert_eq!(act(&mut engine, 0), 23, "one other creature");
        to_main(&mut engine, them());
        engine
            .apply(them(), PlayerAction::PassPriority)
            .expect("they pass");
        assert_eq!(act(&mut engine, 1), 23);
        assert_eq!(act(&mut engine, 0), 25, "another turn");
    }
}
