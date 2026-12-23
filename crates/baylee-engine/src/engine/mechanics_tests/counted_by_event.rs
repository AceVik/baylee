//! "Exile cards equal to its mana value from the top of your library", "scry
//! X, where X is its mana value": the number is the event's.

use super::*;
use baylee_cards_dsl::{
    Amount, ExilePermission, Filter, PlayWindow, PlayerRel, TargetReq, TargetSpec, Trigger,
    triggered,
};

const DRIVER: u32 = 99_770;
const BEAR: u32 = 99_771;
const DIGGER: u32 = 99_772;
const SEER: u32 = 99_773;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);

static DRIVE: &[AbilityDef] = &[free(
    &[Effect::Destroy {
        target: CREATURE,
        no_regen: false,
    }],
    Some(TargetReq::exactly(CREATURE, 1)),
)];
static DIGS: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::CREATURE),
    &[Effect::ExileTopWithPermission {
        who: PlayerRel::You,
        count: Amount::EventManaValue,
        permission: ExilePermission::play(PlayWindow::UntilYourNextEndStep),
    }]
)];
static SEES: &[AbilityDef] = &[triggered!(
    Trigger::Dies(&Filter::CREATURE),
    &[Effect::Surveil {
        amount: Amount::EventManaValue,
    }]
)];

/// A creature of mana value 3 has died while `watcher` looked on.
fn mourned(revision: u16, seed: u64, watcher: u32) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let cards = vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{3}", 2, 2), &[]),
        plain(DIGGER, face("Digger", "{0}", TypeSet::ARTIFACT), DIGS),
        plain(SEER, face("Seer", "{0}", TypeSet::ARTIFACT), SEES),
    ];
    let seats = [Seat::with(&[DRIVER, BEAR, watcher]), Seat::default()];
    let mut engine = bench_at(revision, seed, cards, seats);
    to_main(&mut engine, me());
    let [driver, bear] = [DRIVER, BEAR].map(|card| the(&engine, ZoneLocation::Battlefield, card));
    activate(&mut engine, me(), driver, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("the bear is a target");
    engine
}

#[test]
fn as_many_cards_are_exiled_as_its_mana_value_says() {
    for (revision, exiled) in [(baylee_core::preset::RULES_REVISION, 3), (5, 0)] {
        let mut engine = mourned(revision, 818, DIGGER);
        settle(&mut engine, me());
        let zones = &engine.state().zones;
        assert_eq!(
            zones.list(ZoneLocation::Exile(me())).len(),
            exiled,
            "revision {revision}"
        );
    }
}

#[test]
fn as_many_cards_are_looked_at_as_its_mana_value_says() {
    for (revision, looked) in [(baylee_core::preset::RULES_REVISION, 3), (5, 0)] {
        let mut engine = mourned(revision, 819, SEER);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::Arrange { .. }) || e.state().zones.stack_is_empty()
        });
        let seen = match engine.pending() {
            Pending::Arrange { cards, .. } => cards.len(),
            _ => 0,
        };
        assert_eq!(seen, looked, "revision {revision}");
    }
}
