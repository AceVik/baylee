//! "Whenever you tap a permanent for {C}, add an additional {C}" and "for
//! mana of the chosen color" (`Trigger::TappedForManaOf`, CR 106.12a).

use super::*;
use baylee_cards_dsl::{Filter, PlayerRel, TappedMana, Trigger, mana_ability, triggered};
use baylee_core::mana::ManaColor;

const OBELISK: u32 = 99_900;
const RING: u32 = 99_901;
const SPRING: u32 = 99_902;
const BANNER: u32 = 99_903;

static OBELISKS: &[AbilityDef] = &[triggered!(
    Trigger::TappedForManaOf {
        by: PlayerRel::You,
        filter: &Filter::Any,
        mana: TappedMana::Of(ManaColor::Colorless),
    },
    &[Effect::mana(ManaColor::Colorless, 1)]
)];
static BANNERS: &[AbilityDef] = &[triggered!(
    Trigger::TappedForManaOf {
        by: PlayerRel::EachPlayer,
        filter: &Filter::Any,
        mana: TappedMana::Chosen,
    },
    &[Effect::mana(ManaColor::White, 1)]
)];
static RINGS: &[AbilityDef] = &[mana_ability!(&[Effect::mana(ManaColor::Colorless, 2)])];
static SPRINGS: &[AbilityDef] = &[mana_ability!(&[
    Effect::mana(ManaColor::Red, 1),
    Effect::mana(ManaColor::Colorless, 1),
])];

fn board(seed: u64, mine: &[u32], theirs: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let artifact = |name| face(name, "{0}", TypeSet::ARTIFACT);
    let cards = vec![
        card(OBELISK, artifact("Obelisk"), none, OBELISKS),
        card(RING, artifact("Ring"), none, RINGS),
        card(SPRING, artifact("Spring"), none, SPRINGS),
        card(BANNER, artifact("Banner"), none, BANNERS),
    ];
    let mut engine = bench(seed, cards, [Seat::with(mine), Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

/// Taps the permanent and says what is in my pool: white, red, colourless.
fn tap(engine: &mut Bench, index: u32) -> [u32; 3] {
    let source = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), source, 0);
    let pool = &engine.state().players[0].mana_pool;
    [ManaColor::White, ManaColor::Red, ManaColor::Colorless].map(|color| pool.available(color))
}

/// Once for each activation that made some, however much and whatever else
/// it made; the mana the ability adds itself was no tap.
#[test]
fn colorless_mana_is_added_once_for_each_tap() {
    let mut engine = board(890, &[OBELISK, RING, SPRING], &[]);
    assert_eq!(tap(&mut engine, RING), [0, 0, 3]);
    assert_eq!(tap(&mut engine, SPRING), [0, 1, 5]);
    assert!(engine.state().zones.stack_is_empty(), "CR 605.4a");
}

#[test]
fn somebody_elses_obelisk_does_not_help() {
    let mut engine = board(891, &[RING], &[OBELISK]);
    assert_eq!(tap(&mut engine, RING), [0, 0, 2]);
}

#[test]
fn only_mana_of_the_chosen_color() {
    let mut engine = board(892, &[BANNER, SPRING], &[]);
    assert_eq!(tap(&mut engine, SPRING), [0, 1, 1], "no color was chosen");

    let mut engine = board(893, &[BANNER, SPRING, RING], &[]);
    let banner = the(&engine, ZoneLocation::Battlefield, BANNER);
    engine
        .state
        .object_mut(banner)
        .expect("on the battlefield")
        .chosen_color = Some(ManaColor::Red);
    assert_eq!(tap(&mut engine, SPRING), [1, 1, 1]);
    assert_eq!(tap(&mut engine, RING), [1, 1, 3], "no red");
}
